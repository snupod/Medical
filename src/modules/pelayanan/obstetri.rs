//! Aksi obstetri (perilaku `Persalinan_Controller` + `LayananPersalinan`): pemeriksaan
//! kehamilan, persalinan dengan cara dari enum, dan kelahiran bayi yang wajib datanya
//! terisi. Kelahiran adalah sumber data RL 4b.

use laravel::model::create;
use serde_json::{Value, json};

use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::akses::User;
use crate::modules::pendaftaran::Pendaftaran;

use super::domain;
use super::models::{Kelahiran, ObstetriPemeriksaan, Persalinan};

fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}

/// Masukan pemeriksaan kehamilan.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPeriksa {
    #[validate(required, exists(Pendaftaran::id))]
    pub pendaftaran_id: i64,
    pub usia_gestasi_minggu: Option<i8>,
    #[validate(max_length(30))]
    pub metode_rencana_lahir: Option<String>,
    pub gravidah: Option<i8>,
    pub paritas: Option<i8>,
    pub detak_jantung_janin: Option<i16>,
    #[validate(max_length(30))]
    pub posisi_janin: Option<String>,
    #[validate(max_length(2000))]
    pub catatan: Option<String>,
}

/// Masukan persalinan.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPersalinan {
    #[validate(required, exists(Pendaftaran::id))]
    pub pendaftaran_id: i64,
    /// Nilai [`domain::CARA_PERSALINAN`].
    #[validate(required, one_of("spontan", "forseps", "vacuum", "sectio_caesarea"))]
    pub cara: String,
    #[validate(required)]
    pub tanggal_persalinan: String,
    pub umur_gestasi_minggu: Option<i8>,
    #[validate(max_length(191))]
    pub penyulit_maternal: Option<String>,
    #[validate(max_length(191))]
    pub penyulit_neonatal: Option<String>,
}

/// Masukan kelahiran satu bayi.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanKelahiran {
    pub persalinan_id: i64,
    #[validate(required, max_length(191))]
    pub nama_bayi: String,
    #[validate(required, one_of("L", "P"))]
    pub jenis_kelamin: String,
    pub panjang_cm: Option<i16>,
    pub berat_gram: Option<i32>,
    #[validate(max_length(10))]
    pub astat_bayi: Option<String>,
    #[validate(max_length(191))]
    pub nama_ayah: Option<String>,
    #[validate(max_length(191))]
    pub nama_ibu: Option<String>,
}

/// Catat pemeriksaan kehamilan atas satu kunjungan.
pub async fn catat_pemeriksaan(pengguna: &User, masukan: MasukanPeriksa) -> laravel::Result<ObstetriPemeriksaan> {
    let kunjungan = Pendaftaran::find_or_fail(masukan.pendaftaran_id)
        .await
        .map_err(dari_galat_framework)?;

    Ok(create!(ObstetriPemeriksaan {
        pendaftaran_id: kunjungan.id,
        pasien_id: kunjungan.pasien_id,
        usia_gestasi_minggu: masukan.usia_gestasi_minggu,
        metode_rencana_lahir: masukan.metode_rencana_lahir,
        gravidah: masukan.gravidah,
        paritas: masukan.paritas,
        detak_jantung_janin: masukan.detak_jantung_janin,
        posisi_janin: masukan.posisi_janin,
        catatan: masukan.catatan,
        oleh: Some(pengguna.id),
    })
    .await
    .map_err(dari_galat_framework)?)
}

/// Catat persalinan: cara dari enum, umur gestasi 20–42 minggu, dan pasiennya dari kunjungan.
pub async fn catat_persalinan(pengguna: &User, masukan: MasukanPersalinan) -> laravel::Result<Persalinan> {
    if !domain::cara_persalinan_sah(&masukan.cara) {
        return Err(galat("Cara persalinan tidak dikenal."));
    }
    if !domain::umur_gestasi_sah(masukan.umur_gestasi_minggu) {
        return Err(galat("Umur gestasi wajib diisi 20 sampai 42 minggu."));
    }
    let kunjungan = Pendaftaran::find_or_fail(masukan.pendaftaran_id)
        .await
        .map_err(dari_galat_framework)?;
    let tanggal = waktu(&masukan.tanggal_persalinan)?;

    Ok(create!(Persalinan {
        pendaftaran_id: kunjungan.id,
        pasien_id: kunjungan.pasien_id,
        cara: masukan.cara.clone(),
        tanggal_persalinan: tanggal,
        umur_gestasi_minggu: masukan.umur_gestasi_minggu,
        penyulit_maternal: masukan.penyulit_maternal,
        penyulit_neonatal: masukan.penyulit_neonatal,
        oleh: Some(pengguna.id),
    })
    .await
    .map_err(dari_galat_framework)?)
}

/// Catat satu kelahiran atas satu persalinan; data bayi wajib terisi.
pub async fn catat_kelahiran(masukan: MasukanKelahiran) -> laravel::Result<Kelahiran> {
    let persalinan = Persalinan::find_or_fail(masukan.persalinan_id)
        .await
        .map_err(dari_galat_framework)?;

    Ok(create!(Kelahiran {
        persalinan_id: persalinan.id,
        nama_bayi: masukan.nama_bayi.clone(),
        jenis_kelamin: masukan.jenis_kelamin.clone(),
        panjang_cm: masukan.panjang_cm,
        berat_gram: masukan.berat_gram,
        astat_bayi: masukan.astat_bayi,
        nama_ayah: masukan.nama_ayah,
        nama_ibu: masukan.nama_ibu,
    })
    .await
    .map_err(dari_galat_framework)?)
}

/// Daftar pemeriksaan kehamilan terbaru lebih dahulu untuk halaman persalinan.
pub async fn daftar_periksa() -> laravel::Result<Vec<ObstetriPemeriksaan>> {
    Ok(ObstetriPemeriksaan::query()
        .order_by(ObstetriPemeriksaan::created_at.desc())
        .order_by(ObstetriPemeriksaan::id.desc())
        .limit(50)
        .get()
        .await?)
}

/// Daftar persalinan terbaru lebih dahulu; tiap baris adalah objek JSON modelnya ditambah
/// kunci `kelahirans` berisi bayi-bayi miliknya.
pub async fn daftar_persalinan() -> laravel::Result<Vec<Value>> {
    let persalinans: Vec<Persalinan> = Persalinan::query()
        .order_by(Persalinan::tanggal_persalinan.desc())
        .order_by(Persalinan::id.desc())
        .limit(50)
        .get()
        .await?;
    if persalinans.is_empty() {
        return Ok(Vec::new());
    }

    let id_persalinan: Vec<i64> = persalinans.iter().map(|p| p.id).collect();
    let mut per_persalinan: std::collections::BTreeMap<i64, Vec<Value>> = std::collections::BTreeMap::new();
    for bayi in Kelahiran::query()
        .filter(Kelahiran::persalinan_id.is_in(&id_persalinan))
        .order_by(Kelahiran::id)
        .get()
        .await?
    {
        per_persalinan
            .entry(bayi.persalinan_id)
            .or_default()
            .push(serde_json::to_value(&bayi).expect("kelahiran terserialisasi"));
    }

    Ok(persalinans
        .iter()
        .map(|p| {
            let mut baris = serde_json::to_value(p).expect("persalinan terserialisasi");
            baris["kelahirans"] = json!(per_persalinan.get(&p.id).cloned().unwrap_or_default());
            baris
        })
        .collect())
}

/// Baris RL 4b: kelahiran dalam rentang tanggal persalinan, kembalikan per bayi.
pub async fn rl4_kelahiran(dari: &str, sampai: &str) -> laravel::Result<Value> {
    let awal = waktu(&format!("{dari} 00:00:00"))?;
    let akhir = waktu(&format!("{sampai} 23:59:59"))?;
    let persalinans: Vec<Persalinan> = Persalinan::query()
        .filter(Persalinan::tanggal_persalinan.ge(awal) & Persalinan::tanggal_persalinan.le(akhir))
        .order_by(Persalinan::tanggal_persalinan)
        .get()
        .await?;
    let id_persalinan: Vec<i64> = persalinans.iter().map(|p| p.id).collect();
    if id_persalinan.is_empty() {
        return Ok(json!([]));
    }
    let baris: Vec<Kelahiran> = Kelahiran::query()
        .filter(Kelahiran::persalinan_id.is_in(&id_persalinan))
        .order_by(Kelahiran::id)
        .get()
        .await?;
    let tanggal_persalinan: std::collections::BTreeMap<i64, String> = persalinans
        .iter()
        .map(|p| (p.id, p.tanggal_persalinan.to_string()))
        .collect();

    Ok(json!(
        baris
            .iter()
            .map(|b| {
                json!({
                    "nama_bayi": b.nama_bayi,
                    "jenis_kelamin": b.jenis_kelamin,
                    "berat_gram": b.berat_gram,
                    "panjang_cm": b.panjang_cm,
                    "tanggal_persalinan": tanggal_persalinan.get(&b.persalinan_id),
                })
            })
            .collect::<Vec<_>>()
    ))
}

/// Baca `YYYY-MM-DD[ HH:MM:SS]` menjadi waktu zona aplikasi, rumahnya di domain.
fn waktu(teks: &str) -> laravel::Result<laravel::time::Timestamp> {
    domain::waktu_dari(teks).map_err(laravel::Error::msg)
}
