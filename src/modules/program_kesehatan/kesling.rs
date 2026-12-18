//! Pencatatan pemeriksaan kesehatan lingkungan (perilaku `LayananGiziKesling::catatKesling`).

use jiff::civil::Date;
use laravel::model::create;
use serde_json::{Value, json};

use super::models::KeslingPemeriksaan;

/// Masukan pemeriksaan kesling.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required, one_of(["air", "jamban", "limbah", "vektor"]))]
    pub jenis: String,
    #[validate(required, max_length(150))]
    pub lokasi: String,
    #[validate(required)]
    pub tanggal: Date,
    #[validate(required, one_of(["baik", "cukup", "kurang"]))]
    pub hasil: String,
    pub tindak_lanjut: Option<String>,
    #[validate(max_length(100))]
    pub petugas: Option<String>,
    pub petugas_id: Option<i64>,
}

/// Halaman kesling: 25 pemeriksaan terbaru dan pilihan pegawai.
pub async fn halaman() -> laravel::Result<(Vec<Value>, Vec<Value>)> {
    let pemeriksaan: Vec<KeslingPemeriksaan> = KeslingPemeriksaan::query()
        .order_by(KeslingPemeriksaan::id.desc())
        .limit(200)
        .get()
        .await?;
    let petugas: Vec<Value> = crate::modules::sdm_payroll::Staff::query()
        .order_by(crate::modules::sdm_payroll::Staff::nama)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|s| json!({ "id": s.id, "nama": s.nama }))
        .collect();
    Ok((
        pemeriksaan
            .iter()
            .map(|p| {
                json!({
                    "id": p.id, "jenis": p.jenis, "lokasi": p.lokasi, "tanggal": p.tanggal.to_string(),
                    "hasil": p.hasil, "tindak_lanjut": p.tindak_lanjut, "petugas": p.petugas,
                    "petugas_id": p.petugas_id,
                })
            })
            .collect(),
        petugas,
    ))
}

/// Catat pemeriksaan kesling; petugas snapshot mengikuti master pegawai bila dipilih.
pub async fn catat(masukan: &Masukan) -> laravel::Result<()> {
    let petugas = match masukan.petugas_id {
        Some(id) => {
            let pegawai = crate::modules::sdm_payroll::Staff::find(id)
                .await?
                .ok_or_else(|| laravel::Error::msg("Pegawai tidak ditemukan."))?;
            (Some(pegawai.nama), Some(id))
        }
        None => (masukan.petugas.clone(), None),
    };
    create!(KeslingPemeriksaan {
        jenis: masukan.jenis.clone(),
        lokasi: masukan.lokasi.clone(),
        tanggal: masukan.tanggal,
        hasil: masukan.hasil.clone(),
        tindak_lanjut: masukan.tindak_lanjut.clone(),
        petugas: petugas.0,
        petugas_id: petugas.1,
    })
    .await?;
    Ok(())
}
