//! SO perawat (perilaku `Pelayanan_So_Perawat_Controller`): daftar kunjungan hari ini,
//! pemeriksaan, penyimpanan idempoten, dan konfirmasi hadir pasien.

use laravel::db::Values;
use laravel::model::create;
use laravel::pagination::Paginator;
use serde::Serialize;
use serde_json::json;

use crate::kernel::pelaku::Pelaku;
use crate::modules::akses::User;
use crate::modules::pasien::Pasien;

use super::domain;
use super::models::{Pelayanan, SoPerawat, StatusKunjungan};
use super::{kait, kunjungan, riwayat, status};

/// Baris daftar SO perawat.
#[derive(Serialize)]
pub struct BarisSo {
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
}

/// Halaman daftar SO perawat: kunjungan hari ini bersama statusnya (tiga kueri berapa pun
/// isinya).
pub async fn halaman(saringan: &kunjungan::Saringan) -> laravel::Result<Paginator<BarisSo>> {
    let halaman = kunjungan::halaman(saringan, &kunjungan::Batasan::default()).await?;
    let nomor: Vec<String> = halaman.items().iter().map(|k| k.nomor_register.clone()).collect();
    let so = peta_so(&nomor).await?;
    let status_baris = peta_status(&nomor).await?;

    Ok(halaman.map(|k| {
        let (status_daftar, status_perawat, status_dokter) = status_baris
            .get(&k.nomor_register)
            .map(|s| (s.status_daftar, s.status_perawat, s.status_dokter))
            .unwrap_or((
                domain::STATUS_DAFTAR_BELUM,
                domain::STATUS_PERAWAT_BELUM,
                domain::STATUS_MEDIK_BELUM,
            ));
        BarisSo {
            id: k.id,
            nomor_rm: k.nomor_rm.clone(),
            nomor_register: k.nomor_register.clone(),
            tanggal_kujungan: k.tanggal_kujungan.clone(),
            pasien: k.pasien.clone(),
            dokter_name: k.dokter_name.clone(),
            tindakan_button: domain::tombol_perawat(status_perawat, so.contains(&k.nomor_register)),
            status_daftar,
            status_perawat,
            status_dokter,
        }
    }))
}

/// Himpunan `no_rawat` yang sudah punya SO perawat; satu kueri.
async fn peta_so(nomor: &[String]) -> laravel::Result<Vec<String>> {
    Ok(SoPerawat::query()
        .filter(SoPerawat::no_rawat.is_in(nomor))
        .get()
        .await?
        .into_iter()
        .map(|s| s.no_rawat)
        .collect())
}

/// Peta status per `nomor_register`; satu kueri.
async fn peta_status(nomor: &[String]) -> laravel::Result<std::collections::BTreeMap<String, StatusKunjungan>> {
    Ok(StatusKunjungan::query()
        .filter(StatusKunjungan::nomor_register.is_in(nomor))
        .get()
        .await?
        .into_iter()
        .map(|s| (s.nomor_register.clone(), s))
        .collect())
}

/// Isi halaman pemeriksaan perawat (create maupun edit).
#[derive(Serialize)]
pub struct Pemeriksaan {
    pub pelayanan: DataPasien,
    pub so_perawat: Option<SoPerawat>,
    /// Master dropdown komponen GCS dan alergi (modul `master`), bentuk prop lama.
    pub gcs_eye: serde_json::Value,
    pub gcs_verbal: serde_json::Value,
    pub gcs_motorik: serde_json::Value,
    pub gcs_kesadaran: serde_json::Value,
    pub alergi_data: serde_json::Value,
    pub norawat: String,
    pub mode: Option<String>,
}

/// Saringan `?mode=` pada halaman pemeriksaan perawat.
#[laravel::query]
pub struct SaringanMode {
    pub mode: Option<String>,
}

/// Data pasien pada halaman pemeriksaan, bentuknya sama dengan prop lama.
#[derive(Serialize)]
pub struct DataPasien {
    pub nomor_rm: String,
    pub nama: String,
    pub nomor_register: String,
    pub jenis_kelamin: String,
    pub penjamin: String,
    pub tanggal_lahir: String,
    pub umur: String,
    pub pst_prol: Option<String>,
    pub pst_prb: Option<String>,
}

/// Halaman pemeriksaan perawat untuk `no_rawat` (bentuk base64 diterjemahkan di handler);
/// `None` berarti kunjungan tidak ada.
pub async fn pemeriksaan(no_rawat: &str, mode: Option<String>) -> laravel::Result<Option<Pemeriksaan>> {
    let kunjungan = kunjungan::kunjungan(no_rawat).await?;
    if kunjungan.is_none() {
        return Ok(None);
    }
    let so = SoPerawat::query()
        .filter(SoPerawat::no_rawat.eq(no_rawat))
        .first()
        .await?;
    let pasien = data_pasien(kunjungan.as_ref(), so.as_ref()).await?;
    let gcs = crate::modules::master::medis::daftar_gcs().await?;

    Ok(Some(Pemeriksaan {
        pelayanan: pasien,
        so_perawat: so,
        gcs_eye: gcs["gcs_eye"].clone(),
        gcs_verbal: gcs["gcs_verbal"].clone(),
        gcs_motorik: gcs["gcs_motorik"].clone(),
        gcs_kesadaran: gcs["gcs_kesadaran"].clone(),
        alergi_data: crate::modules::master::medis::daftar_alergi().await?,
        norawat: no_rawat.to_owned(),
        mode,
    }))
}

/// Susun data pasien dari kunjungan; baris SO menjadi tambalan bila data kunjungan tidak ada.
async fn data_pasien(kunjungan: Option<&Pelayanan>, so: Option<&SoPerawat>) -> laravel::Result<DataPasien> {
    let Some(k) = kunjungan else {
        return Ok(DataPasien {
            nomor_rm: String::new(),
            nama: String::new(),
            nomor_register: String::new(),
            jenis_kelamin: String::new(),
            penjamin: String::new(),
            tanggal_lahir: String::new(),
            umur: String::new(),
            pst_prol: None,
            pst_prb: None,
        });
    };

    data_pasien_terisi(k, so).await
}

/// Susun data pasien yang terisi dari kunjungan dan baris SO.
async fn data_pasien_terisi(k: &Pelayanan, so: Option<&SoPerawat>) -> laravel::Result<DataPasien> {
    let pasien = k.pasien_id.parse::<i64>().ok();
    let pasien = match pasien {
        Some(id) => Pasien::find(id).await?,
        None => None,
    };
    let lahir = pasien
        .as_ref()
        .and_then(|p| p.tanggal_lahir)
        .or_else(|| so.and_then(|s| s.tanggal_lahir));
    let umur = domain::umur_teks(lahir, laravel::now().date());
    let jenis = pasien
        .as_ref()
        .and_then(|p| p.jenis_kelamin.clone())
        .unwrap_or_default();

    Ok(DataPasien {
        nomor_rm: k.nomor_rm.clone(),
        nama: pasien.as_ref().map(|p| p.nama.clone()).unwrap_or_default(),
        nomor_register: k.nomor_register.clone(),
        jenis_kelamin: domain::kelamin_teks(&jenis).to_owned(),
        penjamin: so.map(|s| s.penjamin.clone()).unwrap_or_default(),
        tanggal_lahir: lahir.map(|l| l.to_string()).unwrap_or_default(),
        umur,
        pst_prol: pasien.as_ref().and_then(|p| p.pst_prol.clone()),
        pst_prb: pasien.as_ref().and_then(|p| p.pst_prb.clone()),
    })
}

/// Masukan pemeriksaan perawat; seluruh kolom boleh kosong kecuali kuncinya (lama: semua
/// `nullable`).
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required)]
    pub no_rawat: String,
    #[validate(required)]
    pub nomor_rm: String,
    #[validate(required)]
    pub nama: String,
    pub seks: Option<String>,
    pub penjamin: Option<String>,
    pub tanggal_lahir: Option<String>,
    pub umur: Option<String>,
    pub sistol: Option<String>,
    pub distol: Option<String>,
    pub tensi: Option<String>,
    pub suhu: Option<String>,
    pub nadi: Option<String>,
    pub rr: Option<String>,
    pub tinggi: Option<String>,
    pub berat: Option<String>,
    pub spo2: Option<String>,
    pub lingkar_perut: Option<String>,
    pub nilai_bmi: Option<String>,
    pub status_bmi: Option<String>,
    pub jenis_alergi: Option<String>,
    pub alergi: Option<String>,
    pub eye: Option<i32>,
    pub verbal: Option<i32>,
    pub motorik: Option<i32>,
    pub kesadaran: Option<String>,
    pub summernote: Option<String>,
    pub table_data: Option<String>,
}

/// Simpan SO perawat: isi idempoten (kolom kosong saja) bila `no_rawat` sudah ada, atau buat
/// baru. Selanjutnya perawat selesai (2), riwayat `so_perawat_tambah`, dan titik kait BPJS.
pub async fn simpan(pengguna: &User, input: Masukan) -> laravel::Result<()> {
    let pelaku = Pelaku::from(pengguna);
    let isinya = normalisasi(&input);
    let sudah_ada = SoPerawat::query()
        .filter(SoPerawat::no_rawat.eq(&input.no_rawat))
        .first()
        .await?;

    match sudah_ada {
        Some(_) => isi_kolom_kosong(&input.no_rawat, &isinya, &pelaku).await?,
        None => buat_baru(&isinya, &pelaku).await?,
    }

    status::tandai_perawat_selesai(&isinya.no_rawat).await?;
    kait::umumkan_antrian(&isinya.no_rawat, "selesai_perawat").await;
    riwayat::catat(
        &pelaku,
        "so_perawat_tambah",
        &isinya.nomor_rm,
        &isinya.nama,
        &isinya.no_rawat,
        json!({ "tableData": isinya.table_data, "tensi": isinya.tensi }),
        &[
            ("perawat_name", Some(pelaku.nama.clone())),
            ("klinik_name", nama_klinik().await),
        ],
    )
    .await?;

    Ok(())
}

/// Buat baris SO perawat baru dari isi yang sudah dinormalisasi.
async fn buat_baru(isinya: &IsiSo, pelaku: &Pelaku) -> laravel::Result<()> {
    create!(SoPerawat {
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
        kesadaran: isinya.kesadaran.clone(),
        summernote: isinya.summernote.clone(),
        files: None,
    })
    .await?;

    Ok(())
}

/// Perbarui SO perawat `no_rawat`; barisnya harus ada. Perawat selesai (2) dan riwayat
/// `so_perawat_edit`.
pub async fn perbarui(pengguna: &User, no_rawat: &str, input: Masukan) -> laravel::Result<()> {
    let pelaku = Pelaku::from(pengguna);
    let isinya = normalisasi(&input);
    let ada = SoPerawat::query()
        .filter(SoPerawat::no_rawat.eq(no_rawat))
        .exists()
        .await?;
    if !ada {
        return Err(laravel::Error::msg("Data SO Perawat tidak ditemukan"));
    }

    isi_kolom_semua(no_rawat, &isinya, &pelaku).await?;
    status::tandai_perawat_selesai(no_rawat).await?;
    riwayat::catat(
        &pelaku,
        "so_perawat_edit",
        &isinya.nomor_rm,
        &isinya.nama,
        no_rawat,
        json!({ "tableData": isinya.table_data, "tensi": isinya.tensi }),
        &[
            ("perawat_name", Some(pelaku.nama.clone())),
            ("klinik_name", nama_klinik().await),
        ],
    )
    .await?;

    Ok(())
}

/// Pasien hadir untuk pemeriksaan perawat: daftar selesai (3) dan perawat berjalan (1);
/// kunjungan yang tidak ada ditolak (lama: 404).
pub async fn hadir(no_rawat: &str) -> laravel::Result<()> {
    if kunjungan::kunjungan(no_rawat).await?.is_none() {
        return Err(laravel::Error::msg("Data pelayanan tidak ditemukan"));
    }
    status::tandai_daftar_selesai(no_rawat).await?;
    status::tandai_perawat_berjalan(no_rawat).await?;
    kait::umumkan_antrian(no_rawat, "hadir").await;
    Ok(())
}

/// Baris SO perawat yang sudah dinormalisasi dari masukan.
pub struct IsiSo {
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: Option<String>,
    pub penjamin: Option<String>,
    pub tanggal_lahir: Option<jiff::civil::Date>,
    pub umur: Option<String>,
    pub table_data: Option<String>,
    pub sistol: Option<String>,
    pub distol: Option<String>,
    pub tensi: Option<String>,
    pub suhu: Option<String>,
    pub nadi: Option<String>,
    pub rr: Option<String>,
    pub tinggi: Option<String>,
    pub berat: Option<String>,
    pub spo2: Option<String>,
    pub lingkar_perut: Option<String>,
    pub nilai_bmi: Option<String>,
    pub status_bmi: Option<String>,
    pub jenis_alergi: Option<String>,
    pub alergi: Option<String>,
    pub eye: Option<i32>,
    pub verbal: Option<i32>,
    pub motorik: Option<i32>,
    pub kesadaran: Option<String>,
    pub summernote: Option<String>,
}

/// Normalisasi masukan: tensi dari pasangan sistol/distol bila kosong, dan umur dihitung ulang
/// dari tanggal lahir.
pub fn normalisasi(input: &Masukan) -> IsiSo {
    let tanggal_lahir = input
        .tanggal_lahir
        .as_deref()
        .and_then(|teks| teks.trim().parse::<jiff::civil::Date>().ok());
    let umur = tanggal_lahir
        .map(|lahir| domain::umur_teks(Some(lahir), laravel::now().date()))
        .or_else(|| input.umur.clone());
    let tensi = domain::tensi_dari_pasangan(input.tensi.as_deref(), input.sistol.as_deref(), input.distol.as_deref())
        .or_else(|| input.tensi.clone());

    IsiSo {
        nomor_rm: input.nomor_rm.clone(),
        nama: input.nama.clone(),
        no_rawat: input.no_rawat.clone(),
        seks: input.seks.clone(),
        penjamin: input.penjamin.clone(),
        tanggal_lahir,
        umur,
        table_data: input.table_data.clone(),
        sistol: input.sistol.clone(),
        distol: input.distol.clone(),
        tensi,
        suhu: input.suhu.clone(),
        nadi: input.nadi.clone(),
        rr: input.rr.clone(),
        tinggi: input.tinggi.clone(),
        berat: input.berat.clone(),
        spo2: input.spo2.clone(),
        lingkar_perut: input.lingkar_perut.clone(),
        nilai_bmi: input.nilai_bmi.clone(),
        status_bmi: input.status_bmi.clone(),
        jenis_alergi: input.jenis_alergi.clone(),
        alergi: input.alergi.clone(),
        eye: input.eye,
        verbal: input.verbal,
        motorik: input.motorik,
        kesadaran: input.kesadaran.clone(),
        summernote: input.summernote.clone(),
    }
}

/// Nama klinik identitas aplikasi untuk pelengkap riwayat.
async fn nama_klinik() -> Option<String> {
    super::kunjungan::nama_klinik().await
}

/// Timpa seluruh kolom SO dengan isi masukan (jalur pembaruan, seperti `update($validated)` lama;
/// nilai kosong dari middleware dipangkas menjadi kosong).
async fn isi_kolom_semua(no_rawat: &str, isinya: &IsiSo, pelaku: &Pelaku) -> laravel::Result<()> {
    let mut so = SoPerawat::query()
        .filter(SoPerawat::no_rawat.eq(no_rawat))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Data SO Perawat tidak ditemukan"))?;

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
        .kesadaran(isinya.kesadaran.clone())
        .summernote(isinya.summernote.clone())
        .await?;

    Ok(())
}

/// Isi idempoten: hanya kolom yang masih kosong yang diisi nilai masukan yang terisi.
async fn isi_kolom_kosong(no_rawat: &str, isinya: &IsiSo, pelaku: &Pelaku) -> laravel::Result<()> {
    let so = SoPerawat::query()
        .filter(SoPerawat::no_rawat.eq(no_rawat))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Data SO Perawat tidak ditemukan"))?;
    let mut nilai = Values::new();

    for (kolom, baru, lama) in pasangan_teks(&so, isinya) {
        let kosong = lama.as_deref().is_none_or(str::is_empty);
        if kosong && let Some(isi) = baru {
            nilai = nilai.set(kolom, isi);
        }
    }
    if so.tanggal_lahir.is_none()
        && let Some(lahir) = isinya.tanggal_lahir
    {
        nilai = nilai.set("tanggal_lahir", lahir);
    }
    for (kolom, baru, lama) in [
        ("eye", isinya.eye, so.eye),
        ("verbal", isinya.verbal, so.verbal),
        ("motorik", isinya.motorik, so.motorik),
    ] {
        if lama.is_none()
            && let Some(angka) = baru
        {
            nilai = nilai.set(kolom, angka);
        }
    }

    nilai = nilai.set("user_input", pelaku.nama.clone());
    SoPerawat::query()
        .filter(SoPerawat::no_rawat.eq(no_rawat))
        .update_values(nilai)
        .await?;
    Ok(())
}

/// Pasangan `(kolom, baru, lama)` untuk kolom teks SO perawat.
fn pasangan_teks(so: &SoPerawat, isinya: &IsiSo) -> [(&'static str, Option<String>, Option<String>); 20] {
    [
        ("seks", isinya.seks.clone(), Some(so.seks.clone())),
        ("penjamin", isinya.penjamin.clone(), Some(so.penjamin.clone())),
        ("umur", isinya.umur.clone(), so.umur.clone()),
        ("table_data", isinya.table_data.clone(), so.table_data.clone()),
        ("sistol", isinya.sistol.clone(), so.sistol.clone()),
        ("distol", isinya.distol.clone(), so.distol.clone()),
        ("tensi", isinya.tensi.clone(), so.tensi.clone()),
        ("suhu", isinya.suhu.clone(), so.suhu.clone()),
        ("nadi", isinya.nadi.clone(), so.nadi.clone()),
        ("rr", isinya.rr.clone(), so.rr.clone()),
        ("tinggi", isinya.tinggi.clone(), so.tinggi.clone()),
        ("berat", isinya.berat.clone(), so.berat.clone()),
        ("spo2", isinya.spo2.clone(), so.spo2.clone()),
        ("lingkar_perut", isinya.lingkar_perut.clone(), so.lingkar_perut.clone()),
        ("nilai_bmi", isinya.nilai_bmi.clone(), so.nilai_bmi.clone()),
        ("status_bmi", isinya.status_bmi.clone(), so.status_bmi.clone()),
        ("jenis_alergi", isinya.jenis_alergi.clone(), so.jenis_alergi.clone()),
        ("alergi", isinya.alergi.clone(), so.alergi.clone()),
        ("kesadaran", isinya.kesadaran.clone(), so.kesadaran.clone()),
        ("summernote", isinya.summernote.clone(), so.summernote.clone()),
    ]
}
