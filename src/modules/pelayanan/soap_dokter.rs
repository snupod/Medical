//! SOAP dokter (perilaku `Pelayanan_Soap_Dokter_Controller`): daftar kunjungan pasien dokter,
//! pemeriksaan, simpan/perbarui dengan resep, tindakan, ICD, diet, dan odontogram, lalu
//! penyelesaian kunjungan.

use laravel::model::create;
use laravel::pagination::Paginator;
use serde::Serialize;
use serde_json::{Value, json};

use crate::kernel::pelaku::Pelaku;
use crate::modules::akses::User;

use super::domain;
use super::models::{
    Odontogram, Pelayanan, SoapDokter, SoapDokterDiet, SoapDokterIcd, SoapDokterObat, SoapDokterTindakan,
    StatusKunjungan,
};
use super::soap::{self, IsiSoap};
use super::{kunjungan, riwayat, status};

/// Baris daftar SOAP dokter.
#[derive(Serialize)]
pub struct BarisDokter {
    pub id: i64,
    pub nomor_rm: String,
    pub nomor_register: String,
    pub tanggal_kujungan: String,
    pub pasien: Option<kunjungan::PasienRingkas>,
    pub dokter_name: Option<String>,
    pub tindakan_button: &'static str,
    pub status_daftar: i32,
    pub status_perawat: i32,
    pub status_dokter: i32,
    pub can_call: bool,
    pub perlu_rujuk: bool,
}

/// Halaman daftar SOAP dokter: kunjungan hari ini di luar poli KIA yang perawatnya sudah selesai
/// (2), difilter dokter yang login bila penggunanya dokter.
pub async fn halaman(saringan: &kunjungan::Saringan, pengguna: &User) -> laravel::Result<Paginator<BarisDokter>> {
    let poli_kia = kunjungan::id_poli_kia().await?;
    let medis_id = kunjungan::dokter_pengguna(pengguna).await?.map(|d| d.id.to_string());
    // Hanya kunjungan yang perawatnya sudah selesai (2) yang tampil, seperti lama `whereHas`.
    let nomor_himpunan = StatusKunjungan::query()
        .filter(StatusKunjungan::status_perawat.ge(domain::STATUS_PERAWAT_SELESAI))
        .get()
        .await?
        .iter()
        .map(|s| s.nomor_register.clone())
        .collect();
    let batasan = kunjungan::Batasan {
        poli_eksklusi: poli_kia,
        poli_himpunan: Vec::new(),
        medis_id,
        nomor_himpunan: Some(nomor_himpunan),
    };
    let halaman = kunjungan::halaman(saringan, &batasan).await?;
    let nomor: Vec<String> = halaman.items().iter().map(|k| k.nomor_register.clone()).collect();
    let status_baris = peta_status_dokter(&nomor).await?;
    let perlu_rujuk = perlu_rujuk(&nomor).await?;

    Ok(halaman.map(|k| {
        let status_daftar = status_baris
            .get(&k.nomor_register)
            .map_or(domain::STATUS_DAFTAR_BELUM, |s| s.status_daftar);
        let status_perawat = status_baris
            .get(&k.nomor_register)
            .map_or(domain::STATUS_PERAWAT_BELUM, |s| s.status_perawat);
        let status_dokter = status_baris
            .get(&k.nomor_register)
            .map_or(domain::STATUS_MEDIK_BELUM, |s| s.status_dokter);
        BarisDokter {
            id: k.id,
            nomor_rm: k.nomor_rm.clone(),
            nomor_register: k.nomor_register.clone(),
            tanggal_kujungan: k.tanggal_kujungan.clone(),
            pasien: k.pasien.clone(),
            dokter_name: k.dokter_name.clone(),
            tindakan_button: domain::tombol_medik(status_daftar, status_perawat, status_dokter),
            status_daftar,
            status_perawat,
            status_dokter,
            can_call: status_daftar >= domain::STATUS_DAFTAR_HADIR
                && status_perawat >= domain::STATUS_PERAWAT_SELESAI
                && status_dokter == domain::STATUS_MEDIK_BELUM,
            perlu_rujuk: perlu_rujuk.contains(&k.nomor_register),
        }
    }))
}

/// Peta status untuk kunjungan yang perawatnya sudah selesai (2 ke atas); satu kueri.
async fn peta_status_dokter(nomor: &[String]) -> laravel::Result<std::collections::BTreeMap<String, StatusKunjungan>> {
    Ok(StatusKunjungan::query()
        .filter(StatusKunjungan::nomor_register.is_in(nomor))
        .filter(StatusKunjungan::status_perawat.ge(domain::STATUS_PERAWAT_SELESAI))
        .get()
        .await?
        .into_iter()
        .map(|s| (s.nomor_register.clone(), s))
        .collect())
}

/// Kunjungan yang pasiennya membawa ICD-10 bertanda perlu rujuk `YA`: dua kueri — diagnosa
/// halaman, lalu kode master yang berpenanda rujuk (perilaku join lama).
async fn perlu_rujuk(nomor: &[String]) -> laravel::Result<Vec<String>> {
    let diagnosa: Vec<SoapDokterIcd> = SoapDokterIcd::query()
        .filter(SoapDokterIcd::no_rawat.is_in(nomor))
        .filter(SoapDokterIcd::kode_icd10.is_not_null())
        .get()
        .await?;
    if diagnosa.is_empty() {
        return Ok(Vec::new());
    }
    let kode: Vec<String> = diagnosa.iter().filter_map(|d| d.kode_icd10.clone()).collect();
    let berpenanda: Vec<String> = crate::modules::master::Icd10::query()
        .filter(crate::modules::master::Icd10::perlu_rujuk.eq("YA") & crate::modules::master::Icd10::kode.is_in(&kode))
        .get()
        .await?
        .into_iter()
        .map(|i| i.kode)
        .collect();

    Ok(diagnosa
        .iter()
        .filter(|d| d.kode_icd10.as_ref().is_some_and(|k| berpenanda.contains(k)))
        .map(|d| d.no_rawat.clone())
        .collect())
}

/// Isi halaman pemeriksaan dokter.
#[derive(Serialize)]
pub struct Pemeriksaan {
    pub pelayanan: super::so_perawat::DataPasien,
    pub soap_dokter: Option<SoapDokter>,
    pub so_perawat: Option<super::models::SoPerawat>,
    pub existing_diet_data: Vec<SoapDokterDiet>,
    pub saved_icd10: Vec<Value>,
    pub saved_icd9: Vec<Value>,
    pub tindakan_list_saved: Vec<Value>,
    pub obat_saved: Vec<SoapDokterObat>,
    pub existing_odontogram_data: Vec<Odontogram>,
    /// Master dropdown: ICD-10, ICD-9-CM, GCS, alergi, tindakan, diet, HTT, dan penggunaan
    /// obat (modul `master`).
    pub icd10: Value,
    pub icd9: Value,
    pub gcs: Value,
    pub alergi_data: Value,
    pub tindakan: Value,
    pub jenis_diet: Value,
    pub makanan: Value,
    pub htt_pemeriksaan: Value,
    pub penggunaan_obat: Value,
    pub norawat: String,
}

/// Halaman pemeriksaan dokter untuk `no_rawat`; `None` berarti tahap daftar/perawat belum
/// selesai sehingga halaman menolak masuk. Membuka halaman menandai dokter mulai memeriksa
/// (status dokter 1, perawat final 3).
pub async fn pemeriksaan(no_rawat: &str) -> laravel::Result<Option<Pemeriksaan>> {
    let Some(k) = kunjungan_siap_pemeriksaan(no_rawat).await? else {
        return Ok(None);
    };
    let soap_dokter = SoapDokter::query()
        .filter(SoapDokter::no_rawat.eq(no_rawat))
        .first()
        .await?;
    let icd = SoapDokterIcd::query()
        .filter(SoapDokterIcd::no_rawat.eq(no_rawat))
        .first()
        .await?;
    let tersimpan = muat_tersimpan_pemeriksaan(no_rawat, &k, &soap_dokter).await?;
    let master = muat_master_pemeriksaan().await?;

    Ok(Some(Pemeriksaan {
        pelayanan: tersimpan.pelayanan,
        soap_dokter,
        so_perawat: tersimpan.so_perawat,
        existing_diet_data: tersimpan.existing_diet_data,
        saved_icd10: prefik_icd10(&icd),
        saved_icd9: prefik_icd9(&icd),
        tindakan_list_saved: tersimpan.tindakan_list_saved,
        obat_saved: tersimpan.obat_saved,
        existing_odontogram_data: tersimpan.existing_odontogram_data,
        icd10: master.icd10,
        icd9: master.icd9,
        gcs: master.gcs,
        alergi_data: master.alergi_data,
        tindakan: master.tindakan,
        jenis_diet: master.jenis_diet,
        makanan: master.makanan,
        htt_pemeriksaan: master.htt_pemeriksaan,
        penggunaan_obat: master.penggunaan_obat,
        norawat: no_rawat.to_owned(),
    }))
}

/// Kunjungan yang tahapnya siap diperiksa dokter; `None` berarti tahap daftar/perawat belum
/// selesai. Membuka halaman menandai dokter mulai memeriksa (status dokter 1, perawat final 3).
async fn kunjungan_siap_pemeriksaan(no_rawat: &str) -> laravel::Result<Option<Pelayanan>> {
    let statusnya = status::ambil(no_rawat).await?;
    if statusnya.status_daftar < domain::STATUS_DAFTAR_HADIR
        || statusnya.status_perawat < domain::STATUS_PERAWAT_SELESAI
    {
        return Ok(None);
    }
    if statusnya.status_dokter == domain::STATUS_MEDIK_BELUM {
        status::tandai_dokter_berjalan(no_rawat).await?;
    }

    kunjungan::kunjungan(no_rawat).await
}

/// Potongan halaman pemeriksaan yang sudah tersimpan untuk `no_rawat`.
struct TersimpanPemeriksaan {
    pelayanan: super::so_perawat::DataPasien,
    so_perawat: Option<super::models::SoPerawat>,
    existing_diet_data: Vec<SoapDokterDiet>,
    tindakan_list_saved: Vec<Value>,
    obat_saved: Vec<SoapDokterObat>,
    existing_odontogram_data: Vec<Odontogram>,
}

/// Muat data pasien, SO perawat, diet, tindakan, obat, dan odontogram tersimpan.
async fn muat_tersimpan_pemeriksaan(
    no_rawat: &str,
    k: &Pelayanan,
    soap_dokter: &Option<SoapDokter>,
) -> laravel::Result<TersimpanPemeriksaan> {
    Ok(TersimpanPemeriksaan {
        pelayanan: data_pasien(k, soap_dokter.as_ref()).await?,
        so_perawat: soap::so_perawat(no_rawat).await?,
        existing_diet_data: SoapDokterDiet::query()
            .filter(SoapDokterDiet::no_rawat.eq(no_rawat))
            .get()
            .await?,
        tindakan_list_saved: tindakan_tersimpan(no_rawat).await?,
        obat_saved: SoapDokterObat::query()
            .filter(SoapDokterObat::no_rawat.eq(no_rawat))
            .get()
            .await?,
        existing_odontogram_data: Odontogram::query()
            .filter(Odontogram::no_rawat.eq(no_rawat))
            .get()
            .await?,
    })
}

/// Master dropdown halaman pemeriksaan (ICD, GCS, alergi, tindakan, diet, HTT, obat).
struct MasterPemeriksaan {
    icd10: Value,
    icd9: Value,
    gcs: Value,
    alergi_data: Value,
    tindakan: Value,
    jenis_diet: Value,
    makanan: Value,
    htt_pemeriksaan: Value,
    penggunaan_obat: Value,
}

/// Muat master dropdown halaman pemeriksaan dari modul `master`.
async fn muat_master_pemeriksaan() -> laravel::Result<MasterPemeriksaan> {
    Ok(MasterPemeriksaan {
        icd10: crate::modules::master::medis::daftar_icd10().await?,
        icd9: crate::modules::master::medis::daftar_icd9cm().await?,
        gcs: crate::modules::master::medis::daftar_gcs().await?,
        alergi_data: crate::modules::master::medis::daftar_alergi().await?,
        tindakan: crate::modules::master::daftar_tindakan().await?,
        jenis_diet: crate::modules::master::medis::daftar_jenis_diet().await?,
        makanan: crate::modules::master::medis::daftar_makanan().await?,
        htt_pemeriksaan: crate::modules::master::medis::daftar_htt_pemeriksaan().await?,
        penggunaan_obat: crate::modules::master::medis::daftar_penggunaan_obat().await?,
    })
}

/// Data pasien halaman dokter, dengan tambalan baris SOAP.
async fn data_pasien(k: &Pelayanan, soap: Option<&SoapDokter>) -> laravel::Result<super::so_perawat::DataPasien> {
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
        .or_else(|| soap.map(|s| s.seks.clone()))
        .unwrap_or_default();

    Ok(super::so_perawat::DataPasien {
        nomor_rm: k.nomor_rm.clone(),
        nama: pasien.as_ref().map(|p| p.nama.clone()).unwrap_or_default(),
        nomor_register: k.nomor_register.clone(),
        jenis_kelamin: domain::kelamin_teks(&jenis).to_owned(),
        penjamin: soap.map(|s| s.penjamin.clone()).unwrap_or_default(),
        tanggal_lahir: lahir.map(|l| l.to_string()).unwrap_or_default(),
        umur: domain::umur_lengkap(lahir, laravel::now().date()),
        pst_prol: pasien.as_ref().and_then(|p| p.pst_prol.clone()),
        pst_prb: pasien.as_ref().and_then(|p| p.pst_prb.clone()),
    })
}

/// Prefik ICD-10 tersimpan untuk halaman (larik `{kode, nama, priority}`).
fn prefik_icd10(icd: &Option<SoapDokterIcd>) -> Vec<Value> {
    let Some(icd) = icd else { return Vec::new() };
    let Some(kode) = icd.kode_icd10.clone() else {
        return Vec::new();
    };
    vec![json!({ "kode": kode, "nama": icd.nama_icd10, "priority": icd.priority_icd10 })]
}

/// Prefik ICD-9 tersimpan untuk halaman (larik `{kode, nama}`).
fn prefik_icd9(icd: &Option<SoapDokterIcd>) -> Vec<Value> {
    let Some(icd) = icd else { return Vec::new() };
    let Some(kode) = icd.kode_icd9.clone() else {
        return Vec::new();
    };
    vec![json!({ "kode": kode, "nama": icd.nama_icd9 })]
}

/// Tindakan tersimpan untuk prefill halaman, bentuknya sama dengan yang dikirim halaman lama.
async fn tindakan_tersimpan(no_rawat: &str) -> laravel::Result<Vec<Value>> {
    let daftar = SoapDokterTindakan::query()
        .filter(SoapDokterTindakan::no_rawat.eq(no_rawat))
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

/// Simpan SOAP dokter baru (atau isi ulang baris yang ada): baris utama, diet, ICD gabungan,
/// tindakan, resep, status dokter (berjalan + selesai 2), riwayat, dan odontogram.
pub async fn simpan(pengguna: &User, input: soap::Masukan) -> laravel::Result<()> {
    let pelaku = Pelaku::from(pengguna);
    let isinya = soap::normalisasi(&input);
    let nomor = isinya.no_rawat.clone();
    tulis_baris_utama(&isinya, &pelaku).await?;
    simpan_diet(&isinya).await?;
    simpan_icd(&isinya).await?;
    simpan_tindakan(&isinya).await?;
    sinkron_obat(&isinya).await?;

    status::tandai_dokter_berjalan(&nomor).await?;
    status::tandai_perawat_final(&nomor).await?;
    status::tandai_dokter_selesai(&nomor).await?;
    simpan_odontogram(&pelaku, &isinya).await?;
    catat_riwayat(&pelaku, &isinya, "soap_dokter_tambah").await?;

    Ok(())
}

/// Baris utama SOAP dokter: dibuat bila belum ada, diisi ulang bila sudah (lama
/// `updateOrCreate`).
async fn tulis_baris_utama(isinya: &IsiSoap, pelaku: &Pelaku) -> laravel::Result<()> {
    SoapDokter::update_or_create(
        SoapDokter::no_rawat.eq(&isinya.no_rawat),
        create!(SoapDokter {
            user_input: Some(pelaku.nama.clone()),
            nomor_rm: isinya.nomor_rm.clone(),
            nama: isinya.nama.clone(),
            no_rawat: isinya.no_rawat.clone(),
            seks: isinya.seks.clone().unwrap_or_default(),
            penjamin: isinya.penjamin.clone().unwrap_or_default(),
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

/// Perbarui SOAP dokter `no_rawat`; barisnya harus ada. Status dokter minimal berjalan lalu
/// selesai (2), riwayat `soap_dokter_edit`.
pub async fn perbarui(pengguna: &User, no_rawat: &str, input: soap::Masukan) -> laravel::Result<()> {
    let pelaku = Pelaku::from(pengguna);
    let mut isinya = soap::normalisasi(&input);
    isinya.no_rawat = no_rawat.to_owned();
    let ada = SoapDokter::query()
        .filter(SoapDokter::no_rawat.eq(no_rawat))
        .first()
        .await?;
    let Some(so) = ada else {
        return Err(laravel::Error::msg("Data SOAP Dokter tidak ditemukan"));
    };

    perbarui_baris(so, &isinya, &pelaku).await?;
    simpan_diet(&isinya).await?;
    simpan_icd(&isinya).await?;
    simpan_tindakan(&isinya).await?;
    sinkron_obat(&isinya).await?;

    status::tandai_dokter_berjalan(no_rawat).await?;
    status::tandai_dokter_selesai(no_rawat).await?;
    simpan_odontogram(&pelaku, &isinya).await?;
    catat_riwayat(&pelaku, &isinya, "soap_dokter_edit").await?;

    Ok(())
}

/// Dokter menyelesaikan kunjungan: baris tindakan/obat dummy bila keduanya belum ada, lalu
/// pelayanan dokter selesai penuh (4) dan titik kait antrean BPJS.
pub async fn selesai(no_rawat: &str) -> laravel::Result<()> {
    let k = kunjungan::kunjungan(no_rawat)
        .await?
        .ok_or_else(|| laravel::Error::msg("Data pelayanan tidak ditemukan"))?;
    let punya_tindakan = SoapDokterTindakan::query()
        .filter(SoapDokterTindakan::no_rawat.eq(no_rawat))
        .exists()
        .await?;
    let punya_obat = SoapDokterObat::query()
        .filter(SoapDokterObat::no_rawat.eq(no_rawat))
        .exists()
        .await?;

    if !punya_tindakan {
        buat_tindakan_dummy(&k, no_rawat).await?;
    }
    if !punya_obat {
        buat_obat_dummy(&k, no_rawat).await?;
    }

    status::tandai_dokter_selesai_penuh(no_rawat).await?;
    super::kait::umumkan_antrian(no_rawat, "selesai_dokter").await;
    Ok(())
}

/// Baris tindakan dummy agar kunjungan tetap masuk kasir dengan status 0.
async fn buat_tindakan_dummy(k: &Pelayanan, no_rawat: &str) -> laravel::Result<()> {
    create!(SoapDokterTindakan {
        nomor_rm: k.nomor_rm.clone(),
        nama: String::new(),
        no_rawat: no_rawat.to_owned(),
        seks: String::new(),
        penjamin: String::new(),
        tanggal_lahir: None,
        kode_tindakan: None,
        jenis_tindakan: None,
        kategori_tindakan: None,
        jenis_pelaksana: None,
        harga: None,
        sumber_tarif: None,
        nomor_sk: None,
        tanggal_sk: None,
    })
    .await?;

    Ok(())
}

/// Baris obat dummy agar kunjungan tetap masuk apotek.
async fn buat_obat_dummy(k: &Pelayanan, no_rawat: &str) -> laravel::Result<()> {
    create!(SoapDokterObat {
        nomor_rm: k.nomor_rm.clone(),
        nama: String::new(),
        no_rawat: no_rawat.to_owned(),
        seks: String::new(),
        penjamin: String::new(),
        tanggal_lahir: None,
        penanda: String::new(),
        racikan_id: None,
        nama_racikan: None,
        nama_obat: String::new(),
        jumlah_diberikan: None,
        instruksi: String::new(),
        signa: String::new(),
        signa_deskriptif: None,
        signa_frekuensi_obat: None,
        signa_frekuensi_hari: Some("1".to_owned()),
        signa_dosis: None,
        signa_durasi: None,
        signa_durasi_satuan: None,
        satuan_gudang: String::new(),
        satuan_signa: None,
        penggunaan: String::new(),
        dtd: None,
        dtd_mode: None,
        dtd_satuan: None,
    })
    .await?;

    Ok(())
}

/// Timpa seluruh kolom baris SOAP dokter yang ada.
async fn perbarui_baris(mut so: SoapDokter, isinya: &IsiSoap, pelaku: &Pelaku) -> laravel::Result<()> {
    so.update()
        .user_input(Some(pelaku.nama.clone()))
        .nomor_rm(isinya.nomor_rm.clone())
        .nama(isinya.nama.clone())
        .seks(isinya.seks.clone().unwrap_or_default())
        .penjamin(isinya.penjamin.clone().unwrap_or_default())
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
        SoapDokterDiet::update_or_create(
            SoapDokterDiet::no_rawat.eq(&isinya.no_rawat)
                & SoapDokterDiet::jenis_diet.eq(&jenis)
                & SoapDokterDiet::jenis_diet_makanan.eq(&makanan)
                & SoapDokterDiet::jenis_diet_makanan_tidak.eq(&pantangan),
            create!(SoapDokterDiet {
                nomor_rm: isinya.nomor_rm.clone(),
                nama: isinya.nama.clone(),
                no_rawat: isinya.no_rawat.clone(),
                seks: isinya.seks.clone().unwrap_or_default(),
                penjamin: isinya.penjamin.clone().unwrap_or_default(),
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

    SoapDokterIcd::update_or_create(
        SoapDokterIcd::no_rawat.eq(&isinya.no_rawat),
        create!(SoapDokterIcd {
            nomor_rm: isinya.nomor_rm.clone(),
            nama: isinya.nama.clone(),
            no_rawat: isinya.no_rawat.clone(),
            seks: isinya.seks.clone().unwrap_or_default(),
            penjamin: isinya.penjamin.clone().unwrap_or_default(),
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

/// Tindakan: hapus baris dummy lalu upsert setiap baris dengan jejak kepatuhan harga dan status
/// kasir 0.
async fn simpan_tindakan(isinya: &IsiSoap) -> laravel::Result<()> {
    if isinya.tindakan.is_empty() {
        return Ok(());
    }
    SoapDokterTindakan::query()
        .filter(SoapDokterTindakan::no_rawat.eq(&isinya.no_rawat))
        .filter(SoapDokterTindakan::kode_tindakan.is_null())
        .delete()
        .await?;

    for tindakan in &isinya.tindakan {
        let ada = SoapDokterTindakan::query()
            .filter(SoapDokterTindakan::no_rawat.eq(&isinya.no_rawat))
            .filter(SoapDokterTindakan::kode_tindakan.eq(&tindakan.kode))
            .first()
            .await?;
        match ada {
            Some(baris) => tukar_baris_tindakan(baris, isinya, tindakan).await?,
            None => buat_baris_tindakan(isinya, tindakan).await?,
        }
    }
    Ok(())
}

/// Timpa satu baris tindakan yang sudah ada dengan isi masukan.
async fn tukar_baris_tindakan(
    mut baris: SoapDokterTindakan,
    isinya: &IsiSoap,
    tindakan: &super::soap::BarisTindakan,
) -> laravel::Result<()> {
    let (sumber_tarif, nomor_sk, tanggal_sk) = soap::jejak_baris_soap();

    baris
        .update()
        .nomor_rm(isinya.nomor_rm.clone())
        .nama(isinya.nama.clone())
        .seks(isinya.seks.clone().unwrap_or_default())
        .penjamin(isinya.penjamin.clone().unwrap_or_default())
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

/// Buat satu baris tindakan baru dengan jejak kepatuhan harga.
async fn buat_baris_tindakan(isinya: &IsiSoap, tindakan: &super::soap::BarisTindakan) -> laravel::Result<()> {
    let (sumber_tarif, nomor_sk, tanggal_sk) = soap::jejak_baris_soap();

    create!(SoapDokterTindakan {
        nomor_rm: isinya.nomor_rm.clone(),
        nama: isinya.nama.clone(),
        no_rawat: isinya.no_rawat.clone(),
        seks: isinya.seks.clone().unwrap_or_default(),
        penjamin: isinya.penjamin.clone().unwrap_or_default(),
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

/// Resep: hapus seluruh baris `no_rawat` lalu isi ulang dari resep halaman (sinkronisasi lama).
async fn sinkron_obat(isinya: &IsiSoap) -> laravel::Result<()> {
    SoapDokterObat::query()
        .filter(SoapDokterObat::no_rawat.eq(&isinya.no_rawat))
        .delete()
        .await?;

    for obat in soap::obat_bernama(&isinya.obat) {
        create!(SoapDokterObat {
            nomor_rm: isinya.nomor_rm.clone(),
            nama: isinya.nama.clone(),
            no_rawat: isinya.no_rawat.clone(),
            seks: isinya.seks.clone().unwrap_or_default(),
            penjamin: isinya.penjamin.clone().unwrap_or_default(),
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

/// Odontogram: hapus baris `no_rawat` lalu isi ulang gigi-giginya.
async fn simpan_odontogram(pelaku: &Pelaku, isinya: &IsiSoap) -> laravel::Result<()> {
    if isinya.odontogram.is_empty() {
        return Ok(());
    }
    Odontogram::query()
        .filter(Odontogram::no_rawat.eq(&isinya.no_rawat))
        .delete()
        .await?;

    for gigi in &isinya.odontogram {
        let nomor_gigi = gigi.tooth_number.clone().unwrap_or_default();
        let diagnosis = gigi.diagnosis.clone().unwrap_or_default();
        if nomor_gigi.is_empty() {
            continue;
        }
        create!(Odontogram {
            user_input: Some(pelaku.nama.clone()),
            nomor_rm: Some(isinya.nomor_rm.clone()),
            nama: Some(isinya.nama.clone()),
            no_rawat: isinya.no_rawat.clone(),
            seks: isinya.seks.clone(),
            penjamin: isinya.penjamin.clone(),
            tanggal_lahir: isinya.tanggal_lahir,
            tooth_number: nomor_gigi,
            diagnosis_code: diagnosis,
            diagnosis_name: gigi.diagnosis_name.clone(),
            procedure_code: gigi.procedure.clone().filter(|p| !p.is_empty()),
            procedure_name: gigi.procedure_name.clone(),
        })
        .await?;
    }
    Ok(())
}

/// Catat riwayat `soap_dokter_*` dengan konteks asesmen dan rencana untuk linimasa CPPT.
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
