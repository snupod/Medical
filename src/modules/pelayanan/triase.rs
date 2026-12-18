//! Aksi triase IGD (perilaku `Triase_Controller` + `PenilaiTriase`/`PenilaiSkorVital`): GCS
//! dan kesadarannya dihitung server, tingkat wajib didukung tanda vital, dan finalisasi
//! mengunci penilaian.

use laravel::model::{create, update};
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::akses::User;
use crate::modules::pendaftaran::Pendaftaran;

use super::domain;
use super::models::Triase;

fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}

/// Masukan triase; bentuknya sama dengan validasi `store` lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanCatat {
    #[validate(required, exists(Pendaftaran::id))]
    pub pendaftaran_id: i64,
    pub gcs_mata: Option<i8>,
    pub gcs_verbal: Option<i8>,
    pub gcs_motorik: Option<i8>,
    pub sistolik: Option<i16>,
    pub diastolik: Option<i16>,
    pub frek_nafas: Option<i16>,
    pub frek_nadi: Option<i16>,
    pub suhu: Option<f32>,
    pub saturasi: Option<i16>,
    pub skala_nyeri: Option<i8>,
    #[validate(
        required,
        one_of(["resusitasi", "emergency", "urgent", "less_urgent", "non_urgent", "doa"])
    )]
    pub tingkat: String,
    #[validate(max_length(500))]
    pub alasan_tingkat: Option<String>,
    pub final_hasil: Option<bool>,
}

/// Catat triase: GCS total dan kesadarannya dari komponen, tingkat wajib didukung tanda vital.
pub async fn catat(pengguna: &User, masukan: MasukanCatat) -> laravel::Result<Triase> {
    let gcs = domain::skor_gcs(masukan.gcs_mata, masukan.gcs_verbal, masukan.gcs_motorik);
    let kesadaran = gcs.map(domain::kesadaran_gcs);
    if masukan.gcs_mata.is_some() && gcs.is_none() {
        return Err(galat(
            "Komponen GCS di luar rentang: mata 1-4, verbal 1-5, motorik 1-6.",
        ));
    }
    domain::triase_tingkat_sesuai(
        &masukan.tingkat,
        masukan.sistolik,
        masukan.frek_nafas,
        masukan.frek_nadi,
        masukan.saturasi,
    )
    .map_err(galat)?;

    let kunjungan = Pendaftaran::find_or_fail(masukan.pendaftaran_id)
        .await
        .map_err(dari_galat_framework)?;
    let finalnya = masukan.final_hasil.unwrap_or(false);

    Ok(create!(Triase {
        pendaftaran_id: kunjungan.id,
        pasien_id: kunjungan.pasien_id,
        gcs_mata: masukan.gcs_mata,
        gcs_verbal: masukan.gcs_verbal,
        gcs_motorik: masukan.gcs_motorik,
        gcs,
        kesadaran: kesadaran.map(|k| k.to_owned()),
        sistolik: masukan.sistolik,
        diastolik: masukan.diastolik,
        frek_nafas: masukan.frek_nafas,
        frek_nadi: masukan.frek_nadi,
        suhu: masukan
            .suhu
            .map(|v| laravel::numeric::Decimal::try_from(v).unwrap_or_default()),
        saturasi: masukan.saturasi,
        skala_nyeri: masukan.skala_nyeri,
        tingkat: Some(masukan.tingkat.clone()),
        alasan_tingkat: masukan.alasan_tingkat.clone(),
        final_hasil: finalnya,
        dibuat_oleh: Some(pengguna.id),
        final_oleh: finalnya.then_some(pengguna.id),
        final_pada: finalnya.then_some(laravel::now()),
    })
    .await
    .map_err(dari_galat_framework)?)
}

/// Finalkan triase: penilaian terkunci oleh petugas yang memfinalnya.
pub async fn finalkan(pengguna: &User, triase: Triase) -> laravel::Result<Triase> {
    if triase.final_hasil {
        return Err(galat("Triase ini sudah final."));
    }

    let mut triase = triase;
    let pada: Option<Timestamp> = Some(laravel::now().timestamp());
    update!(triase {
        final_hasil: true,
        final_oleh: Some(pengguna.id),
        final_pada: pada,
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(triase)
}

/// Daftar triase, terbaru lebih dahulu, saring tingkatnya bila diberikan.
pub async fn daftar(tingkat: Option<&str>) -> laravel::Result<Value> {
    let mut kueri = Triase::query().order_by(Triase::id.desc());
    if let Some(tingkat) = tingkat {
        kueri = kueri.filter(Triase::tingkat.eq(tingkat));
    }
    let baris: Vec<Triase> = kueri.limit(100).get().await?;

    Ok(json!(
        baris
            .iter()
            .map(|b| {
                json!({
                    "id": b.id,
                    "pendaftaran_id": b.pendaftaran_id,
                    "pasien_id": b.pasien_id,
                    "gcs": b.gcs,
                    "kesadaran": b.kesadaran,
                    "tingkat": b.tingkat,
                    "alasan_tingkat": b.alasan_tingkat,
                    "final": b.final_hasil,
                })
            })
            .collect::<Vec<_>>()
    ))
}
