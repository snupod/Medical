//! SOAP bidan (perilaku `Pelayanan_Soap_Bidan_Controller`): cermin SOAP dokter untuk poli KIA,
//! dengan penyelesaian yang menulis status kunjungan selesai pada pendaftaran.

use laravel::model::create;
use laravel::pagination::Paginator;
use serde::Serialize;
use serde_json::{Value, json};

use crate::kernel::pelaku::Pelaku;
use crate::modules::akses::User;

use super::domain;
use super::models::{Pelayanan, SoapBidan, SoapBidanDiet, SoapBidanIcd, SoapBidanObat, SoapBidanTindakan};
use super::soap::{self, IsiSoap};
use super::{kait, kunjungan, riwayat, so_perawat, status};

/// Baris daftar SOAP bidan.
#[derive(Serialize)]
pub struct BarisBidan {
    pub id: i64,
    pub nomor_rm: String,
    pub nomor_register: String,
    pub tanggal_kujungan: String,
    pub pasien: Option<kunjungan::PasienRingkas>,
    pub bidan: Option<BidanRingkas>,
    pub tindakan_button: &'static str,
    pub status_daftar: i32,
    pub status_perawat: i32,
    pub status_bidan: i32,
    pub can_call: bool,
    pub perlu_rujuk: bool,
}

/// Ringkasan bidan pada baris daftar.
#[derive(Serialize)]
pub struct BidanRingkas {
    pub id: i64,
    pub nama: Option<String>,
}

/// Halaman daftar SOAP bidan: kunjungan hari ini pada poli KIA yang perawatnya sudah selesai
/// (2), difilter bidan yang login bila penggunanya bidan.
pub async fn halaman(saringan: &kunjungan::Saringan, pengguna: &User) -> laravel::Result<Paginator<BarisBidan>> {
    let poli_kia = kunjungan::id_poli_kia().await?;
    let medis_id = kunjungan::dokter_pengguna(pengguna).await?.map(|d| d.id.to_string());
    // Hanya kunjungan yang perawatnya sudah selesai (2) yang tampil, seperti lama `whereHas`.
    let nomor_himpunan = super::models::StatusKunjungan::query()
        .filter(super::models::StatusKunjungan::status_perawat.ge(domain::STATUS_PERAWAT_SELESAI))
        .get()
        .await?
        .iter()
        .map(|s| s.nomor_register.clone())
        .collect();
    let batasan = kunjungan::Batasan {
        poli_eksklusi: Vec::new(),
        poli_himpunan: poli_kia,
        medis_id,
        nomor_himpunan: Some(nomor_himpunan),
    };
    let halaman = kunjungan::halaman(saringan, &batasan).await?;
    let nomor: Vec<String> = halaman.items().iter().map(|k| k.nomor_register.clone()).collect();
    let status_baris = peta_status_bidan(&nomor).await?;
    // Tanda perlu rujuk menunggu tabel `icd10s` (milik master) yang belum termigrasi.
    let perlu_rujuk: Vec<String> = Vec::new();

    Ok(halaman.map(|k| baris_bidan(&k, &status_baris, &perlu_rujuk)))
}

/// Satu baris daftar SOAP bidan beserta status tahapnya.
fn baris_bidan(
    k: &kunjungan::BarisKunjungan,
    status_baris: &std::collections::BTreeMap<String, super::models::StatusKunjungan>,
    perlu_rujuk: &[String],
) -> BarisBidan {
    let status_daftar = status_baris
        .get(&k.nomor_register)
        .map_or(domain::STATUS_DAFTAR_BELUM, |s| s.status_daftar);
    let status_perawat = status_baris
        .get(&k.nomor_register)
        .map_or(domain::STATUS_PERAWAT_BELUM, |s| s.status_perawat);
    let status_bidan = status_baris
        .get(&k.nomor_register)
        .map_or(domain::STATUS_MEDIK_BELUM, |s| s.status_bidan);
    BarisBidan {
        id: k.id,
        nomor_rm: k.nomor_rm.clone(),
        nomor_register: k.nomor_register.clone(),
        tanggal_kujungan: k.tanggal_kujungan.clone(),
        pasien: k.pasien.clone(),
        bidan: Some(BidanRingkas {
            id: k.dokter_id.parse().unwrap_or_default(),
            nama: k.dokter_name.clone(),
        }),
        tindakan_button: domain::tombol_medik(status_daftar, status_perawat, status_bidan),
        status_daftar,
        status_perawat,
        status_bidan,
        can_call: status_daftar >= domain::STATUS_DAFTAR_HADIR
            && status_perawat >= domain::STATUS_PERAWAT_SELESAI
            && status_bidan == domain::STATUS_MEDIK_BELUM,
        perlu_rujuk: perlu_rujuk.contains(&k.nomor_register),
    }
}

/// Peta status untuk kunjungan yang perawatnya sudah selesai (2 ke atas); satu kueri.
async fn peta_status_bidan(
    nomor: &[String],
) -> laravel::Result<std::collections::BTreeMap<String, super::models::StatusKunjungan>> {
    use super::models::StatusKunjungan;

    Ok(StatusKunjungan::query()
        .filter(StatusKunjungan::nomor_register.is_in(nomor))
        .filter(StatusKunjungan::status_perawat.ge(domain::STATUS_PERAWAT_SELESAI))
        .get()
        .await?
        .into_iter()
        .map(|s| (s.nomor_register.clone(), s))
        .collect())
}

/// Isi halaman pemeriksaan bidan.
#[derive(Serialize)]
pub struct Pemeriksaan {
    pub pelayanan: so_perawat::DataPasien,
    pub soap_dokter: Option<SoapBidan>,
    pub so_perawat: Option<super::models::SoPerawat>,
    pub existing_diet_data: Vec<SoapBidanDiet>,
    pub saved_icd10: Vec<Value>,
    pub saved_icd9: Vec<Value>,
    pub tindakan_list_saved: Vec<Value>,
    pub obat_saved: Vec<SoapBidanObat>,
    /// Master dropdown diet, HTT, dan penggunaan obat (modul `master`), bentuk prop lama.
    pub jenis_diet: Value,
    pub makanan: Value,
    pub htt_pemeriksaan: Value,
    pub penggunaan_obat: Value,
    pub norawat: String,
}

/// Halaman pemeriksaan bidan untuk `no_rawat`; `None` berarti tahap daftar/perawat belum selesai.
/// Membuka halaman menandai bidan mulai memeriksa (status bidan 1, perawat final 3).
pub async fn pemeriksaan(no_rawat: &str) -> laravel::Result<Option<Pemeriksaan>> {
    let statusnya = status::ambil(no_rawat).await?;
    if statusnya.status_daftar < domain::STATUS_DAFTAR_HADIR
        || statusnya.status_perawat < domain::STATUS_PERAWAT_SELESAI
    {
        return Ok(None);
    }
    if statusnya.status_bidan == domain::STATUS_MEDIK_BELUM {
        status::tandai_bidan_berjalan(no_rawat).await?;
    }

    let kunjungan = kunjungan::kunjungan(no_rawat).await?;
    let Some(k) = kunjungan else {
        return Ok(None);
    };
    let soap_bidan = SoapBidan::query()
        .filter(SoapBidan::no_rawat.eq(no_rawat))
        .first()
        .await?;
    let icd = SoapBidanIcd::query()
        .filter(SoapBidanIcd::no_rawat.eq(no_rawat))
        .first()
        .await?;

    Ok(Some(Pemeriksaan {
        pelayanan: data_pasien(&k, soap_bidan.as_ref()).await?,
        soap_dokter: soap_bidan.clone(),
        so_perawat: soap::so_perawat(no_rawat).await?,
        existing_diet_data: SoapBidanDiet::query()
            .filter(SoapBidanDiet::no_rawat.eq(no_rawat))
            .get()
            .await?,
        saved_icd10: prefik_icd10(&icd),
        saved_icd9: prefik_icd9(&icd),
        tindakan_list_saved: tindakan_tersimpan(no_rawat).await?,
        obat_saved: SoapBidanObat::query()
            .filter(SoapBidanObat::no_rawat.eq(no_rawat))
            .get()
            .await?,
        jenis_diet: crate::modules::master::medis::daftar_jenis_diet().await?,
        makanan: crate::modules::master::medis::daftar_makanan().await?,
        htt_pemeriksaan: crate::modules::master::medis::daftar_htt_pemeriksaan().await?,
        penggunaan_obat: crate::modules::master::medis::daftar_penggunaan_obat().await?,
        norawat: no_rawat.to_owned(),
    }))
}

/// Data pasien halaman bidan, dengan tambalan baris SOAP.
async fn data_pasien(k: &Pelayanan, soap: Option<&SoapBidan>) -> laravel::Result<so_perawat::DataPasien> {
    use crate::modules::pasien::Pasien;

    let pasien = k.pasien_id.parse::<i64>().ok();
    let pasien = match pasien {
        Some(id) => Pasien::find(id).await?,
        None => None,
    };
    let lahir = pasien
        .as_ref()
        .and_then(|p| p.tanggal_lahir)
        .or(soap.and_then(|s| s.tanggal_lahir));
    let jenis = pasien
        .as_ref()
        .and_then(|p| p.jenis_kelamin.clone())
        .or_else(|| soap.and_then(|s| s.seks.clone()))
        .unwrap_or_default();

    Ok(so_perawat::DataPasien {
        nomor_rm: k.nomor_rm.clone(),
        nama: pasien.as_ref().map(|p| p.nama.clone()).unwrap_or_default(),
        nomor_register: k.nomor_register.clone(),
        jenis_kelamin: domain::kelamin_teks(&jenis).to_owned(),
        penjamin: soap.and_then(|s| s.penjamin.clone()).unwrap_or_default(),
        tanggal_lahir: lahir.map(|l| l.to_string()).unwrap_or_default(),
        umur: domain::umur_lengkap(lahir, laravel::now().date()),
        pst_prol: pasien.as_ref().and_then(|p| p.pst_prol.clone()),
        pst_prb: pasien.as_ref().and_then(|p| p.pst_prb.clone()),
    })
}

/// Prefik ICD-10 tersimpan untuk halaman (larik `{kode, nama, priority}`).
fn prefik_icd10(icd: &Option<SoapBidanIcd>) -> Vec<Value> {
    let Some(icd) = icd else { return Vec::new() };
    let Some(kode) = icd.kode_icd10.clone() else {
        return Vec::new();
    };
    vec![json!({ "kode": kode, "nama": icd.nama_icd10, "priority": icd.priority_icd10 })]
}

/// Prefik ICD-9 tersimpan untuk halaman (larik `{kode, nama}`).
fn prefik_icd9(icd: &Option<SoapBidanIcd>) -> Vec<Value> {
    let Some(icd) = icd else { return Vec::new() };
    let Some(kode) = icd.kode_icd9.clone() else {
        return Vec::new();
    };
    vec![json!({ "kode": kode, "nama": icd.nama_icd9 })]
}

/// Tindakan tersimpan untuk prefill halaman, bentuknya sama dengan yang dikirim halaman lama.
async fn tindakan_tersimpan(no_rawat: &str) -> laravel::Result<Vec<Value>> {
    let daftar = SoapBidanTindakan::query()
        .filter(SoapBidanTindakan::no_rawat.eq(no_rawat))
        .get()
        .await?;
    Ok(daftar
        .iter()
        .map(|t| {
            json!({
                "kode": t.kode_tindakan,
                "nama": t.jenis_tindakan,
                "kategori": t.kategori_tindakan,
                "pelaksana": t.jenis_pelaksana,
                "harga": t.harga,
            })
        })
        .collect())
}

/// Simpan SOAP bidan baru (atau isi ulang baris yang ada): baris utama, diet, ICD gabungan,
/// tindakan, resep, status bidan (berjalan + selesai 2), dan riwayat.
pub async fn simpan(pengguna: &User, input: soap::Masukan) -> laravel::Result<()> {
    let pelaku = Pelaku::from(pengguna);
    let isinya = soap::normalisasi(&input);
    let nomor = isinya.no_rawat.clone();
    tulis_baris_utama(&isinya, &pelaku).await?;
    simpan_diet(&isinya).await?;
    simpan_icd(&isinya).await?;
    simpan_tindakan(&isinya).await?;
    sinkron_obat(&isinya).await?;

    status::tandai_bidan_berjalan(&nomor).await?;
    status::tandai_bidan_selesai(&nomor).await?;
    catat_riwayat(&pelaku, &isinya, "soap_bidan_tambah").await?;

    Ok(())
}

/// Baris utama SOAP bidan: dibuat bila belum ada, diisi ulang bila sudah (lama
/// `updateOrCreate`).
async fn tulis_baris_utama(isinya: &IsiSoap, pelaku: &Pelaku) -> laravel::Result<()> {
    SoapBidan::update_or_create(
        SoapBidan::no_rawat.eq(&isinya.no_rawat),
        create!(SoapBidan {
            user_input: Some(pelaku.nama.clone()),
            nomor_rm: isinya.nomor_rm.clone(),
            nama: isinya.nama.clone(),
            no_rawat: isinya.no_rawat.clone(),
            seks: isinya.seks.clone(),
            penjamin: isinya.penjamin.clone(),
            tanggal_lahir: isinya.tanggal_lahir,
            umur: isinya.umur.clone(),
            table_data: isinya.table_data.clone(),
            sistol: isinya.sistol.clone(),
            distol: isinya.distol.clone(),
            tensi: isinya.tensi.clone(),
            suhu: isinya.suhu.clone(),
            nadi: isinya.nadi.clone(),
            rr: isinya.rr.clone(),
            tinggi: isinya.tinggi.clone(),
            berat: isinya.berat.clone(),
            spo2: isinya.spo2.clone(),
            lingkar_perut: isinya.lingkar_perut.clone(),
            nilai_bmi: isinya.nilai_bmi.clone(),
            status_bmi: isinya.status_bmi.clone(),
            jenis_alergi: isinya.jenis_alergi.clone(),
            alergi: isinya.alergi.clone(),
            eye: isinya.eye,
            verbal: isinya.verbal,
            motorik: isinya.motorik,
            htt: isinya.htt.clone(),
            anamnesa: isinya.anamnesa.clone(),
            assesmen: isinya.assesmen.clone(),
            expertise: isinya.expertise.clone(),
            evaluasi: isinya.evaluasi.clone(),
            plan: isinya.plan.clone(),
            files: None,
            status_apotek: isinya.status_apotek.clone(),
            ..
        }),
    )
    .await?;

    Ok(())
}

/// Perbarui SOAP bidan `no_rawat`; barisnya harus ada. Status bidan minimal berjalan lalu
/// selesai (2), riwayat `soap_bidan_edit`.
pub async fn perbarui(pengguna: &User, no_rawat: &str, input: soap::Masukan) -> laravel::Result<()> {
    let pelaku = Pelaku::from(pengguna);
    let mut isinya = soap::normalisasi(&input);
    isinya.no_rawat = no_rawat.to_owned();
    let ada = SoapBidan::query()
        .filter(SoapBidan::no_rawat.eq(no_rawat))
        .first()
        .await?;
    let Some(so) = ada else {
        return Err(laravel::Error::msg("Data SOAP Bidan tidak ditemukan"));
    };

    perbarui_baris(so, &isinya, &pelaku).await?;
    simpan_diet(&isinya).await?;
    simpan_icd(&isinya).await?;
    simpan_tindakan(&isinya).await?;
    sinkron_obat(&isinya).await?;

    status::tandai_bidan_berjalan(no_rawat).await?;
    status::tandai_bidan_selesai(no_rawat).await?;
    catat_riwayat(&pelaku, &isinya, "soap_bidan_edit").await?;

    Ok(())
}

/// Bidan menyelesaikan kunjungan: pelayanan bidan selesai penuh (4), status kunjungan pada
/// pendaftaran ditulis lewat titik kaitnya, lalu titik kait antrean BPJS.
pub async fn selesai(no_rawat: &str) -> laravel::Result<()> {
    kunjungan::kunjungan(no_rawat)
        .await?
        .ok_or_else(|| laravel::Error::msg("Data pelayanan tidak ditemukan"))?;

    status::tandai_bidan_selesai_penuh(no_rawat).await?;
    kait::tulis_status_pendaftaran_selesai(no_rawat).await;
    kait::umumkan_antrian(no_rawat, "selesai_bidan").await;
    Ok(())
}

/// Bidan mulai memeriksa: status bidan 1, perawat final (3), dan waktu panggil terisi.
pub async fn hadir(no_rawat: &str) -> laravel::Result<()> {
    status::set_bidan_hadir(no_rawat).await?;
    status::set_waktu_panggil_bidan(no_rawat).await?;
    Ok(())
}

/// Timpa seluruh kolom baris SOAP bidan yang ada.
async fn perbarui_baris(mut so: SoapBidan, isinya: &IsiSoap, pelaku: &Pelaku) -> laravel::Result<()> {
    so.update()
        .user_input(Some(pelaku.nama.clone()))
        .nomor_rm(isinya.nomor_rm.clone())
        .nama(isinya.nama.clone())
        .seks(isinya.seks.clone())
        .penjamin(isinya.penjamin.clone())
        .tanggal_lahir(isinya.tanggal_lahir)
        .umur(isinya.umur.clone())
        .table_data(isinya.table_data.clone())
        .sistol(isinya.sistol.clone())
        .distol(isinya.distol.clone())
        .tensi(isinya.tensi.clone())
        .suhu(isinya.suhu.clone())
        .nadi(isinya.nadi.clone())
        .rr(isinya.rr.clone())
        .tinggi(isinya.tinggi.clone())
        .berat(isinya.berat.clone())
        .spo2(isinya.spo2.clone())
        .lingkar_perut(isinya.lingkar_perut.clone())
        .nilai_bmi(isinya.nilai_bmi.clone())
        .status_bmi(isinya.status_bmi.clone())
        .jenis_alergi(isinya.jenis_alergi.clone())
        .alergi(isinya.alergi.clone())
        .eye(isinya.eye)
        .verbal(isinya.verbal)
        .motorik(isinya.motorik)
        .htt(isinya.htt.clone())
        .anamnesa(isinya.anamnesa.clone())
        .assesmen(isinya.assesmen.clone())
        .expertise(isinya.expertise.clone())
        .evaluasi(isinya.evaluasi.clone())
        .plan(isinya.plan.clone())
        .status_apotek(isinya.status_apotek.clone())
        .await?;

    Ok(())
}

/// Upsert diet per (jenis, makanan, pantangan) supaya tidak ganda saat diedit.
async fn simpan_diet(isinya: &IsiSoap) -> laravel::Result<()> {
    for diet in &isinya.diet {
        let jenis = diet.jenis_diet.clone().unwrap_or_default();
        let makanan = diet.jenis_diet_makanan.clone().unwrap_or_default();
        let pantangan = diet.jenis_diet_makanan_tidak.clone().unwrap_or_default();
        if jenis.is_empty() {
            continue;
        }
        SoapBidanDiet::update_or_create(
            SoapBidanDiet::no_rawat.eq(&isinya.no_rawat)
                & SoapBidanDiet::jenis_diet.eq(&jenis)
                & SoapBidanDiet::jenis_diet_makanan.eq(&makanan)
                & SoapBidanDiet::jenis_diet_makanan_tidak.eq(&pantangan),
            create!(SoapBidanDiet {
                nomor_rm: isinya.nomor_rm.clone(),
                nama: isinya.nama.clone(),
                no_rawat: isinya.no_rawat.clone(),
                seks: isinya.seks.clone(),
                penjamin: isinya.penjamin.clone(),
                tanggal_lahir: isinya.tanggal_lahir,
                jenis_diet: Some(jenis),
                jenis_diet_makanan: Some(makanan),
                jenis_diet_makanan_tidak: Some(pantangan),
                ..
            }),
        )
        .await?;
    }
    Ok(())
}

/// ICD satu baris gabungan ICD-10 dan ICD-9, upsert per kunjungan.
async fn simpan_icd(isinya: &IsiSoap) -> laravel::Result<()> {
    if isinya.icd10.is_none() && isinya.icd9.is_none() {
        return Ok(());
    }
    let (kode10, nama10, prioritas10) = isinya.icd10.clone().unwrap_or((None, None, None));
    let (kode9, nama9) = isinya.icd9.clone().unwrap_or((None, None));

    SoapBidanIcd::update_or_create(
        SoapBidanIcd::no_rawat.eq(&isinya.no_rawat),
        create!(SoapBidanIcd {
            nomor_rm: isinya.nomor_rm.clone(),
            nama: isinya.nama.clone(),
            no_rawat: isinya.no_rawat.clone(),
            seks: isinya.seks.clone(),
            penjamin: isinya.penjamin.clone(),
            tanggal_lahir: isinya.tanggal_lahir,
            nama_icd10: nama10,
            kode_icd10: kode10,
            priority_icd10: prioritas10,
            nama_icd9: nama9,
            kode_icd9: kode9,
            ..
        }),
    )
    .await?;

    Ok(())
}

/// Tindakan: hapus baris dummy lalu upsert setiap baris dengan jejak kepatuhan harga.
async fn simpan_tindakan(isinya: &IsiSoap) -> laravel::Result<()> {
    if isinya.tindakan.is_empty() {
        return Ok(());
    }
    SoapBidanTindakan::query()
        .filter(SoapBidanTindakan::no_rawat.eq(&isinya.no_rawat))
        .filter(SoapBidanTindakan::kode_tindakan.is_null())
        .delete()
        .await?;

    for tindakan in &isinya.tindakan {
        let ada = SoapBidanTindakan::query()
            .filter(SoapBidanTindakan::no_rawat.eq(&isinya.no_rawat))
            .filter(SoapBidanTindakan::kode_tindakan.eq(&tindakan.kode))
            .first()
            .await?;
        match ada {
            Some(baris) => tukar_baris_tindakan(baris, isinya, tindakan).await?,
            None => buat_baris_tindakan(isinya, tindakan).await?,
        }
    }
    Ok(())
}

/// Timpa satu baris tindakan bidan yang sudah ada dengan isi masukan.
async fn tukar_baris_tindakan(
    mut baris: SoapBidanTindakan,
    isinya: &IsiSoap,
    tindakan: &super::soap::BarisTindakan,
) -> laravel::Result<()> {
    let (sumber_tarif, nomor_sk, tanggal_sk) = soap::jejak_baris_soap();

    baris
        .update()
        .nomor_rm(isinya.nomor_rm.clone())
        .nama(isinya.nama.clone())
        .seks(isinya.seks.clone())
        .penjamin(isinya.penjamin.clone())
        .tanggal_lahir(isinya.tanggal_lahir)
        .jenis_tindakan(Some(tindakan.nama.clone()))
        .kategori_tindakan(Some(tindakan.kategori.clone()))
        .jenis_pelaksana(Some(tindakan.pelaksana.trim().to_owned()))
        .harga(Some(tindakan.harga.clone()))
        .sumber_tarif(sumber_tarif)
        .nomor_sk(nomor_sk)
        .tanggal_sk(tanggal_sk)
        .await?;

    Ok(())
}

/// Buat satu baris tindakan bidan baru dengan jejak kepatuhan harga.
async fn buat_baris_tindakan(isinya: &IsiSoap, tindakan: &super::soap::BarisTindakan) -> laravel::Result<()> {
    let (sumber_tarif, nomor_sk, tanggal_sk) = soap::jejak_baris_soap();

    create!(SoapBidanTindakan {
        nomor_rm: isinya.nomor_rm.clone(),
        nama: isinya.nama.clone(),
        no_rawat: isinya.no_rawat.clone(),
        seks: isinya.seks.clone(),
        penjamin: isinya.penjamin.clone(),
        tanggal_lahir: isinya.tanggal_lahir,
        kode_tindakan: Some(tindakan.kode.clone()),
        jenis_tindakan: Some(tindakan.nama.clone()),
        kategori_tindakan: Some(tindakan.kategori.clone()),
        jenis_pelaksana: Some(tindakan.pelaksana.trim().to_owned()),
        harga: Some(tindakan.harga.clone()),
        sumber_tarif: sumber_tarif,
        nomor_sk: nomor_sk,
        tanggal_sk: tanggal_sk,
    })
    .await?;

    Ok(())
}

/// Resep bidan: hapus seluruh baris `no_rawat` lalu isi ulang dari resep halaman.
async fn sinkron_obat(isinya: &IsiSoap) -> laravel::Result<()> {
    SoapBidanObat::query()
        .filter(SoapBidanObat::no_rawat.eq(&isinya.no_rawat))
        .delete()
        .await?;

    for obat in soap::obat_bernama(&isinya.obat) {
        create!(SoapBidanObat {
            nomor_rm: isinya.nomor_rm.clone(),
            nama: isinya.nama.clone(),
            no_rawat: isinya.no_rawat.clone(),
            seks: isinya.seks.clone(),
            penjamin: isinya.penjamin.clone(),
            tanggal_lahir: isinya.tanggal_lahir,
            penanda: obat.penanda.clone().unwrap_or_default(),
            racikan_id: obat.racikan_id,
            nama_racikan: obat.nama_racikan.clone(),
            nama_obat: obat.nama_obat.clone().unwrap_or_default(),
            jumlah_diberikan: obat.jumlah_diberikan.clone(),
            instruksi: obat.instruksi.clone().unwrap_or_default(),
            signa: obat.signa.clone().unwrap_or_default(),
            signa_deskriptif: obat.signa_deskriptif.clone(),
            signa_frekuensi_obat: obat.signa_frekuensi_obat.clone(),
            signa_frekuensi_hari: obat.signa_frekuensi_hari.clone(),
            signa_dosis: obat.signa_dosis.clone(),
            signa_durasi: obat.signa_durasi.clone(),
            signa_durasi_satuan: obat.signa_durasi_satuan.clone(),
            satuan_gudang: obat.satuan_gudang.clone().unwrap_or_default(),
            satuan_signa: obat.satuan_signa.clone(),
            penggunaan: obat.penggunaan.clone().unwrap_or_default(),
            dtd: obat.dtd.clone(),
            dtd_mode: obat.dtd_mode.clone(),
            dtd_satuan: obat.dtd_satuan.clone(),
        })
        .await?;
    }
    Ok(())
}

/// Catat riwayat `soap_bidan_*` dengan konteks asesmen dan rencana untuk linimasa CPPT.
async fn catat_riwayat(pelaku: &Pelaku, isinya: &IsiSoap, tipe: &str) -> laravel::Result<()> {
    let isi = json!({
        "tableData": isinya.table_data,
        "anamnesa": isinya.anamnesa,
        "assesmen": isinya.assesmen,
        "plan": isinya.plan,
        "assessment": {
            "diagnosis_icd10": isinya.icd10,
            "diagnosis_icd9": isinya.icd9,
            "tindakan": isinya.tindakan.iter().map(|t| json!({ "kode": t.kode, "nama": t.nama, "kategori": t.kategori, "pelaksana": t.pelaksana, "harga": t.harga })).collect::<Vec<_>>(),
            "resep_obat": isinya.obat,
        },
        "plan_detail": {
            "expertise": isinya.expertise,
            "evaluasi": isinya.evaluasi,
            "rencana": isinya.plan,
        },
    });

    riwayat::catat(
        pelaku,
        tipe,
        &isinya.nomor_rm,
        &isinya.nama,
        &isinya.no_rawat,
        isi,
        &[("klinik_name", kunjungan::nama_klinik().await)],
    )
    .await?;

    Ok(())
}
