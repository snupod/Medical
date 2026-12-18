//! Antrean transplantasi organ dan pencocokannya (perilaku `LayananTransplantasi`).

use jiff::civil::Date;
use laravel::model::create;
use serde_json::{Value, json};

use super::models::AntrianTransplantasi;

/// Masukan antrean transplantasi.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required)]
    pub pasien_id: i64,
    #[validate(required, one_of(["ginjal", "hati", "jantung", "paru"]))]
    pub organ: String,
    #[validate(max_length(5))]
    pub gol_darah: Option<String>,
    #[validate(required)]
    pub tanggal_daftar: Date,
    pub prioritas: Option<i32>,
}

/// Masukan pencocokan donor.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanCocok {
    #[validate(required, one_of(["ginjal", "hati", "jantung", "paru"]))]
    pub organ: String,
    #[validate(max_length(5))]
    pub gol_darah: Option<String>,
}

/// Daftar antrean terbaru.
pub async fn halaman() -> laravel::Result<Vec<Value>> {
    let antrean: Vec<AntrianTransplantasi> = AntrianTransplantasi::query()
        .order_by(AntrianTransplantasi::id.desc())
        .limit(200)
        .get()
        .await?;
    Ok(antrean
        .iter()
        .map(|a| {
            json!({
                "id": a.id, "pasien_id": a.pasien_id, "nama_pasien": a.nama_pasien, "no_rm": a.no_rm,
                "organ": a.organ, "gol_darah": a.gol_darah, "tanggal_daftar": a.tanggal_daftar.to_string(),
                "status": a.status, "prioritas": a.prioritas,
            })
        })
        .collect())
}

/// Daftarkan pasien ke antrean organ beserta snapshot identitasnya.
pub async fn daftar(masukan: &Masukan) -> laravel::Result<()> {
    let pasien = crate::modules::pasien::Pasien::find(masukan.pasien_id).await?;
    create!(AntrianTransplantasi {
        pasien_id: masukan.pasien_id,
        nama_pasien: pasien.as_ref().map(|p| p.nama.clone()),
        no_rm: pasien.as_ref().map(|p| p.no_rm.clone()),
        organ: masukan.organ.clone(),
        gol_darah: masukan.gol_darah.clone(),
        tanggal_daftar: masukan.tanggal_daftar,
        status: "menunggu".to_owned(),
        prioritas: masukan.prioritas.unwrap_or(0),
    })
    .await?;
    Ok(())
}

/// Cocokkan donor FIFO: prioritas tertinggi, lalu tanggal daftar terawal, per organ/golongan.
pub async fn cocokkan(organ: &str, gol_darah: Option<&str>) -> laravel::Result<Option<AntrianTransplantasi>> {
    let mut cari = AntrianTransplantasi::query().filter(
        AntrianTransplantasi::organ.eq(organ)
            & AntrianTransplantasi::status.eq("menunggu")
            & match gol_darah {
                None => AntrianTransplantasi::gol_darah.is_null(),
                Some(gol) => AntrianTransplantasi::gol_darah.eq(gol),
            },
    );
    cari = cari
        .order_by(AntrianTransplantasi::prioritas.desc())
        .order_by(AntrianTransplantasi::tanggal_daftar);
    let kandidat = cari.first().await?;
    let Some(kandidat) = kandidat else {
        return Ok(None);
    };
    let mut cocok = kandidat.clone();
    laravel::model::update!(cocok {
        status: "cocok".to_owned()
    })
    .await?;
    Ok(Some(cocok))
}
