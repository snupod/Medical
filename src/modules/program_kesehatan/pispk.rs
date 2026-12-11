//! Keluarga PIS-PK beserta 12 indikator IKS dan hitungannya (perilaku `LayananPisPk`).

use laravel::model::create;
use serde_json::{Value, json};

use crate::kernel::galat::{Galat, JenisGalat};

use super::models::{PisPkIndikator, PisPkKeluarga};

/// 12 kode indikator tetap PIS-PK (PMK 39/2016); satu definisi seperti lama.
pub const KODE_INDIKATOR: &[&str] = &[
    "IKS01", "IKS02", "IKS03", "IKS04", "IKS05", "IKS06", "IKS07", "IKS08", "IKS09", "IKS10", "IKS11", "IKS12",
];

/// Masukan keluarga PIS-PK.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanKeluarga {
    #[validate(required, max_length(20))]
    pub no_kk: String,
    pub alamat: Option<String>,
    pub jml_anggota: Option<i32>,
}

/// Masukan satu indikator IKS.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanIndikator {
    #[validate(required)]
    pub keluarga_id: i64,
    #[validate(required)]
    pub kode: String,
    #[validate(required)]
    pub nilai: bool,
    pub berlaku: Option<bool>,
}

/// Masukan hitung IKS.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanHitung {
    #[validate(required)]
    pub keluarga_id: i64,
}

/// Hasil IKS satu keluarga: persen dan kategorinya.
pub struct HasilIks {
    pub iks: f64,
    pub kategori: String,
}

/// Daftar keluarga beserta indikatornya dan hasil IKS; tiga kueri berapa pun isinya.
pub async fn halaman() -> laravel::Result<(Vec<Value>, Vec<&'static str>)> {
    let keluarga: Vec<PisPkKeluarga> = PisPkKeluarga::query()
        .order_by(PisPkKeluarga::id.desc())
        .limit(200)
        .get()
        .await?;
    let id: Vec<i64> = keluarga.iter().map(|k| k.id).collect();
    let indikator = indikator_kumpulan(&id).await?;
    let daftar = keluarga
        .iter()
        .map(|k| {
            let milik: Vec<&PisPkIndikator> = indikator.iter().filter(|i| i.keluarga_id == k.id).collect();
            let hasil = hasil_iks(&milik);
            json!({
                "id": k.id, "no_kk": k.no_kk, "alamat": k.alamat, "jml_anggota": k.jml_anggota,
                "iks": hasil.iks, "kategori": hasil.kategori,
                "indikators": milik
                    .iter()
                    .map(|i| json!({ "id": i.id, "kode": i.kode, "nilai": i.nilai, "berlaku": i.berlaku }))
                    .collect::<Vec<_>>(),
            })
        })
        .collect();
    Ok((daftar, KODE_INDIKATOR.to_vec()))
}

/// Simpan keluarga; idempoten per no_kk.
pub async fn simpan_keluarga(masukan: &MasukanKeluarga) -> laravel::Result<()> {
    laravel::db::transaction(async move |_| {
        let cari = PisPkKeluarga::query().filter(PisPkKeluarga::no_kk.eq(&masukan.no_kk));
        match cari.first().await? {
            Some(mut lama) => {
                laravel::model::update!(lama {
                    alamat: masukan.alamat.clone(),
                    jml_anggota: masukan.jml_anggota.unwrap_or(lama.jml_anggota),
                })
                .await?;
            }
            None => {
                create!(PisPkKeluarga {
                    no_kk: masukan.no_kk.clone(),
                    alamat: masukan.alamat.clone(),
                    jml_anggota: masukan.jml_anggota.unwrap_or(0),
                })
                .await?;
            }
        }
        Ok(())
    })
    .await
}

/// Tetapkan satu indikator IKS; idempoten per keluarga dan kode.
pub async fn set_indikator(masukan: &MasukanIndikator) -> laravel::Result<()> {
    if !KODE_INDIKATOR.contains(&masukan.kode.as_str()) {
        return Err(galat(format!(
            "Kode indikator PIS-PK tidak valid: {}. Gunakan IKS01..IKS12.",
            masukan.kode
        )));
    }
    PisPkKeluarga::find(masukan.keluarga_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Keluarga tidak ditemukan."))?;
    laravel::db::transaction(async move |_| {
        let cari = PisPkIndikator::query()
            .filter(PisPkIndikator::keluarga_id.eq(masukan.keluarga_id) & PisPkIndikator::kode.eq(&masukan.kode));
        let berlaku = masukan.berlaku.unwrap_or(true);
        match cari.first().await? {
            Some(mut lama) => {
                laravel::model::update!(lama {
                    nilai: masukan.nilai,
                    berlaku: berlaku
                })
                .await?;
            }
            None => {
                create!(PisPkIndikator {
                    keluarga_id: masukan.keluarga_id,
                    kode: masukan.kode.clone(),
                    nilai: masukan.nilai,
                    berlaku: berlaku,
                })
                .await?;
            }
        }
        Ok(())
    })
    .await
}

/// Hitung IKS satu keluarga; pesannya menyebut persen dan kategorinya seperti lama.
pub async fn hitung(keluarga_id: i64) -> laravel::Result<String> {
    let baris: Vec<PisPkIndikator> = PisPkIndikator::query()
        .filter(PisPkIndikator::keluarga_id.eq(keluarga_id) & PisPkIndikator::berlaku.eq(true))
        .get()
        .await?;
    let hasil = hasil_iks(&baris.iter().collect::<Vec<_>>());
    Ok(format!("IKS keluarga {}% ({}).", hasil.iks, hasil.kategori))
}

/// Hitung IKS dari baris indikator berlaku: sehat per seluruh berlaku.
fn hasil_iks(indikator: &[&PisPkIndikator]) -> HasilIks {
    if indikator.is_empty() {
        return HasilIks {
            iks: 0.0,
            kategori: "tidak".to_owned(),
        };
    }
    let sehat = indikator.iter().filter(|i| i.nilai).count() as f64;
    let iks = (sehat / indikator.len() as f64 * 100.0 * 10.0).round() / 10.0;
    HasilIks {
        iks,
        kategori: kategori(iks).to_owned(),
    }
}

/// Kategori keluarga dari nilai IKS: sehat >= 80, pra 50-79, tidak < 50.
fn kategori(iks: f64) -> &'static str {
    if iks >= 80.0 {
        "sehat"
    } else if iks >= 50.0 {
        "pra"
    } else {
        "tidak"
    }
}

/// Seluruh indikator keluarga-keluarga tersebut; satu kueri.
async fn indikator_kumpulan(id: &[i64]) -> laravel::Result<Vec<PisPkIndikator>> {
    if id.is_empty() {
        return Ok(Vec::new());
    }
    PisPkIndikator::query()
        .filter(PisPkIndikator::keluarga_id.is_in(id.to_vec()))
        .get()
        .await
}

/// Galat bisnis PIS-PK.
fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}
