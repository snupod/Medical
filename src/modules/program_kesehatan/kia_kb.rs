//! Register KIA (kunjungan ANC/PNC/bayi/balita) dan peserta KB (perilaku `LayananKiaKb`).

use jiff::civil::Date;
use laravel::model::create;
use serde_json::{Value, json};

use crate::kernel::galat::{Galat, JenisGalat};

use super::models::{KbPeserta, KiaKunjungan, KiaRegister};

/// Masukan pendaftaran ibu KIA.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanIbu {
    #[validate(required)]
    pub pasien_id: i64,
    #[validate(max_length(150))]
    pub nama_ibu: Option<String>,
    pub hpht: Option<Date>,
    pub hpl: Option<Date>,
    pub status: Option<String>,
    pub risiko: Option<String>,
}

/// Masukan kunjungan KIA.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanKunjungan {
    #[validate(required)]
    pub tanggal: Date,
    #[validate(required, one_of(["ANC", "PNC", "bayi", "balita"]))]
    pub jenis: String,
    pub bb: Option<f64>,
    pub tb: Option<f64>,
    #[validate(max_length(20))]
    pub tensi: Option<String>,
    pub djj: Option<i32>,
    pub keluhan: Option<String>,
    #[validate(max_length(255))]
    pub tindakan: Option<String>,
}

/// Masukan pendaftaran peserta KB.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanKb {
    #[validate(required)]
    pub pasien_id: i64,
    #[validate(required, one_of(["IUD", "implant", "suntik", "pil", "kondom", "MOP", "MOW"]))]
    pub metode: String,
    #[validate(required)]
    pub tanggal_pasang: Date,
    pub kontrol_berikutnya: Option<Date>,
    pub status: Option<String>,
}

/// Saringan halaman KIA: status register.
#[laravel::query]
pub struct SaringanKia {
    pub status: Option<String>,
}

/// Saringan halaman KB: status dan metode.
#[laravel::query]
pub struct SaringanKb {
    pub status: Option<String>,
    pub metode: Option<String>,
}

/// Daftar register KIA dengan jumlah kunjungannya; dua kueri berapa pun isinya.
pub async fn halaman_kia(saringan: &SaringanKia) -> laravel::Result<(Vec<Value>, Value)> {
    let mut cari = KiaRegister::query().order_by(KiaRegister::id.desc()).limit(200);
    if let Some(status) = saringan.status.as_deref().filter(|s| !s.is_empty()) {
        cari = cari.filter(KiaRegister::status.eq(status));
    }
    let register = cari.get().await?;
    let id: Vec<i64> = register.iter().map(|r| r.id).collect();
    let kunjungan = super::hitungan_kunjungan(&id).await?;
    Ok((
        register
            .iter()
            .map(|r| {
                json!({
                    "id": r.id, "pasien_id": r.pasien_id, "no_rm": r.no_rm, "nama_ibu": r.nama_ibu,
                    "hpht": r.hpht.map(|d| d.to_string()), "hpl": r.hpl.map(|d| d.to_string()),
                    "status": r.status, "risiko": r.risiko,
                    "kunjungans_count": kunjungan.get(&r.id).copied().unwrap_or(0),
                })
            })
            .collect(),
        json!({ "status": saringan.status.clone().unwrap_or_default() }),
    ))
}

/// Daftarkan ibu ke register KIA; snapshot nama dan no. RM dari master pasien.
pub async fn daftar_ibu(masukan: &MasukanIbu) -> laravel::Result<()> {
    let pasien = crate::modules::pasien::Pasien::find(masukan.pasien_id).await?;
    create!(KiaRegister {
        pasien_id: masukan.pasien_id,
        no_rm: pasien.as_ref().map(|p| p.no_rm.clone()),
        nama_ibu: pasien
            .as_ref()
            .map(|p| p.nama.clone())
            .or_else(|| masukan.nama_ibu.clone())
            .unwrap_or_else(|| masukan.nama_ibu.clone().unwrap_or_default()),
        hpht: masukan.hpht,
        hpl: masukan.hpl,
        status: masukan.status.clone().unwrap_or_else(|| "hamil".to_owned()),
        risiko: masukan.risiko.clone().unwrap_or_else(|| "rendah".to_owned()),
    })
    .await?;
    Ok(())
}

/// Catat kunjungan pada register; ditolak bila register sudah selesai.
pub async fn catat_kunjungan(register_id: i64, masukan: &MasukanKunjungan) -> laravel::Result<()> {
    let register = KiaRegister::find(register_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Register KIA tidak ditemukan."))?;
    if register.status == "selesai" {
        return Err(galat("Kunjungan ditolak: register KIA sudah selesai."));
    }
    create!(KiaKunjungan {
        register_id,
        tanggal: masukan.tanggal,
        jenis: masukan.jenis.clone(),
        bb: masukan.bb,
        tb: masukan.tb,
        tensi: masukan.tensi.clone(),
        djj: masukan.djj,
        keluhan: masukan.keluhan.clone(),
        tindakan: masukan.tindakan.clone(),
    })
    .await?;
    Ok(())
}

/// Daftar peserta KB dengan saringannya.
pub async fn halaman_kb(saringan: &SaringanKb) -> laravel::Result<(Vec<Value>, Value)> {
    let mut cari = KbPeserta::query().order_by(KbPeserta::id.desc()).limit(200);
    if let Some(status) = saringan.status.as_deref().filter(|s| !s.is_empty()) {
        cari = cari.filter(KbPeserta::status.eq(status));
    }
    if let Some(metode) = saringan.metode.as_deref().filter(|m| !m.is_empty()) {
        cari = cari.filter(KbPeserta::metode.eq(metode));
    }
    let peserta = cari.get().await?;
    Ok((
        peserta
            .iter()
            .map(|p| {
                json!({
                    "id": p.id, "pasien_id": p.pasien_id, "nama_pasien": p.nama_pasien, "no_rm": p.no_rm,
                    "metode": p.metode, "tanggal_pasang": p.tanggal_pasang.to_string(),
                    "kontrol_berikutnya": p.kontrol_berikutnya.map(|d| d.to_string()), "status": p.status,
                })
            })
            .collect(),
        json!({
            "status": saringan.status.clone().unwrap_or_default(),
            "metode": saringan.metode.clone().unwrap_or_default(),
        }),
    ))
}

/// Daftarkan peserta KB; snapshot nama dan no. RM dari master pasien.
pub async fn daftar_kb(masukan: &MasukanKb) -> laravel::Result<()> {
    let pasien = crate::modules::pasien::Pasien::find(masukan.pasien_id).await?;
    create!(KbPeserta {
        pasien_id: masukan.pasien_id,
        nama_pasien: pasien.as_ref().map(|p| p.nama.clone()),
        no_rm: pasien.as_ref().map(|p| p.no_rm.clone()),
        metode: masukan.metode.clone(),
        tanggal_pasang: masukan.tanggal_pasang,
        kontrol_berikutnya: masukan.kontrol_berikutnya,
        status: masukan.status.clone().unwrap_or_else(|| "aktif".to_owned()),
    })
    .await?;
    Ok(())
}

/// Jadwalkan kontrol ulang KB; tanggalnya wajib setelah tanggal pasang.
pub async fn kontrol_ulang(peserta_id: i64, tanggal: Date) -> laravel::Result<()> {
    let mut peserta = KbPeserta::find(peserta_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Peserta KB tidak ditemukan."))?;
    if tanggal <= peserta.tanggal_pasang {
        return Err(galat("Tanggal kontrol harus setelah tanggal pasang."));
    }
    laravel::model::update!(peserta {
        kontrol_berikutnya: Some(tanggal)
    })
    .await?;
    Ok(())
}

/// Galat bisnis KIA/KB.
fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}
