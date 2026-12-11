//! Capaian SPM per indikator dan periode bulanan (perilaku `LayananSpm`).

use laravel::model::create;
use serde_json::{Value, json};

use crate::kernel::galat::{Galat, JenisGalat};

use super::models::SpmCapaian;

/// Masukan capaian SPM.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required, max_length(100))]
    pub indikator: String,
    #[validate(required, min_value(0.0))]
    pub target: f64,
    #[validate(required, min_value(0.0))]
    pub capaian: f64,
    #[validate(required, max_length(7))]
    pub periode: String,
}

/// Saringan halaman SPM: satu periode YYYY-MM.
#[laravel::query]
pub struct Saringan {
    pub periode: Option<String>,
}

/// Halaman SPM: daftar capaian satu periode beserta ringkasan persennya.
pub async fn halaman(saringan: &Saringan) -> laravel::Result<(Vec<Value>, Vec<Value>, String)> {
    let periode = match saringan.periode.clone() {
        Some(p) if !p.is_empty() => p,
        _ => crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang())?
            .strftime("%Y-%m")
            .to_string(),
    };
    let daftar: Vec<SpmCapaian> = SpmCapaian::query()
        .filter(SpmCapaian::periode.eq(&periode))
        .order_by(SpmCapaian::indikator)
        .limit(200)
        .get()
        .await?;
    Ok((baris_json(&daftar), ringkasan(&daftar), periode))
}

/// Susun capaian; idempoten per indikator dan periode, format periode dijaga YYYY-MM.
pub async fn susun(masukan: &Masukan) -> laravel::Result<()> {
    if !periode_sah(&masukan.periode) {
        return Err(galat("Periode SPM tidak valid. Gunakan format YYYY-MM."));
    }
    laravel::db::transaction(async move |_| {
        let cari = SpmCapaian::query()
            .filter(SpmCapaian::indikator.eq(&masukan.indikator) & SpmCapaian::periode.eq(&masukan.periode));
        match cari.first().await? {
            Some(mut lama) => {
                laravel::model::update!(lama {
                    target: masukan.target,
                    capaian: masukan.capaian
                })
                .await?;
            }
            None => {
                create!(SpmCapaian {
                    indikator: masukan.indikator.clone(),
                    target: masukan.target,
                    capaian: masukan.capaian,
                    periode: masukan.periode.clone(),
                })
                .await?;
            }
        }
        Ok(())
    })
    .await
}

/// Baris capaian beserta persen ketercapaiannya.
fn baris_json(daftar: &[SpmCapaian]) -> Vec<Value> {
    daftar
        .iter()
        .map(|b| {
            json!({
                "id": b.id, "indikator": b.indikator, "target": b.target, "capaian": b.capaian,
                "periode": b.periode, "persen": persen(b.target, b.capaian),
            })
        })
        .collect()
}

/// Ringkasan daftar capaian satu periode.
fn ringkasan(daftar: &[SpmCapaian]) -> Vec<Value> {
    daftar
        .iter()
        .map(|b| {
            json!({
                "indikator": b.indikator, "target": b.target, "capaian": b.capaian,
                "persen": persen(b.target, b.capaian),
            })
        })
        .collect()
}

/// Persen ketercapaian satu desimal; nol bila targetnya nol.
fn persen(target: f64, capaian: f64) -> f64 {
    if target <= 0.0 {
        return 0.0;
    }
    (capaian / target * 100.0 * 10.0).round() / 10.0
}

/// Format periode YYYY-MM dengan bulan 01-12.
fn periode_sah(periode: &str) -> bool {
    let bagian: Vec<&str> = periode.split('-').collect();
    bagian.len() == 2
        && bagian[0].len() == 4
        && bagian[0].chars().all(|c| c.is_ascii_digit())
        && matches!(
            bagian[1],
            "01" | "02" | "03" | "04" | "05" | "06" | "07" | "08" | "09" | "10" | "11" | "12"
        )
}

/// Galat bisnis SPM.
fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}
