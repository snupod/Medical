//! Aksi rekonsiliasi obat tiga titik (perilaku `LayananRekonsiliasiObat`): catat satu titik
//! idempoten per kunjungan, dan gerbang kelengkapan sebelum discharge final. Layar rawat inap
//! mengaksesnya lewat kontrak `PerekamRekonsiliasi` yang menyediakan aksi ini.

use laravel::model::{create, update};
use serde_json::{Value, json};

use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::rawat_inap::domain::TitikRekonsiliasi;
use crate::modules::rawat_inap::kontrak::ObatRekonsiliasi;

use super::models::RekonsiliasiObat;

fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}

/// Catat satu titik rekonsiliasi atas satu kunjungan: daftar tidak boleh kosong, tiap baris
/// wajib punya nama, dosis, dan rute; titik yang sama ditimpa (lama `updateOrCreate`).
pub async fn catat(
    pendaftaran_id: i64,
    titik: TitikRekonsiliasi,
    daftar: &[ObatRekonsiliasi],
    catatan: Option<&str>,
    dibuat_oleh: i64,
) -> laravel::Result<()> {
    if daftar.is_empty() {
        return Err(galat("Daftar obat rekonsiliasi tidak boleh kosong."));
    }
    if daftar
        .iter()
        .any(|b| b.name.trim().is_empty() || b.dosis.trim().is_empty() || b.rute.trim().is_empty())
    {
        return Err(galat("Setiap baris obat wajib memiliki nama, dosis, dan rute."));
    }

    let isi = json!(
        daftar
            .iter()
            .map(|b| json!({ "name": b.name, "dosis": b.dosis, "rute": b.rute }))
            .collect::<Vec<_>>()
    );

    let lama = RekonsiliasiObat::query()
        .filter(RekonsiliasiObat::pendaftaran_id.eq(pendaftaran_id))
        .filter(RekonsiliasiObat::titik.eq(titik.nilai()))
        .first()
        .await
        .map_err(dari_galat_framework)?;
    match lama {
        Some(mut baris) => {
            update!(baris {
                daftar: isi,
                catatan: catatan.map(|c| c.to_owned()),
                dibuat_oleh: Some(dibuat_oleh),
            })
            .await
            .map_err(dari_galat_framework)?;
        }
        None => {
            create!(RekonsiliasiObat {
                pendaftaran_id,
                titik: titik.nilai().to_owned(),
                daftar: isi,
                catatan: catatan.map(|c| c.to_owned()),
                dibuat_oleh: Some(dibuat_oleh),
            })
            .await
            .map_err(dari_galat_framework)?;
        }
    }

    Ok(())
}

/// Daftar baris rekonsiliasi untuk satu pilihan pendaftaran (atau seluruhnya bila `None`),
/// diurut kunjungan lalu titiknya, bentuk baris halaman rekonsiliasi.
pub async fn daftar(pendaftaran_id: Option<i64>) -> laravel::Result<Value> {
    let mut kueri = RekonsiliasiObat::query().order_by(RekonsiliasiObat::id);
    if let Some(id) = pendaftaran_id {
        kueri = kueri.filter(RekonsiliasiObat::pendaftaran_id.eq(id));
    }
    let baris: Vec<RekonsiliasiObat> = kueri.get().await?;

    Ok(json!(
        baris
            .iter()
            .map(|b| {
                json!({
                    "id": b.id,
                    "pendaftaran_id": b.pendaftaran_id,
                    "titik": b.titik,
                    "daftar": b.daftar,
                    "catatan": b.catatan,
                })
            })
            .collect::<Vec<_>>()
    ))
}

/// Gerbang sebelum discharge final: ketiga titik wajib terisi (lama `periksaKelengkapan`).
pub async fn pastikan_lengkap(pendaftaran_id: i64) -> laravel::Result<()> {
    let baris: Vec<String> = RekonsiliasiObat::query()
        .filter(RekonsiliasiObat::pendaftaran_id.eq(pendaftaran_id))
        .get()
        .await
        .map_err(dari_galat_framework)?
        .into_iter()
        .map(|b| b.titik)
        .collect();

    let kurang = [
        TitikRekonsiliasi::Admisi,
        TitikRekonsiliasi::Discharge,
        TitikRekonsiliasi::Transfer,
    ]
    .iter()
    .find(|titik| !baris.contains(&titik.nilai().to_owned()));

    match kurang {
        Some(_) => Err(galat(
            "Rekonsiliasi obat belum lengkap: titik admisi, discharge, dan transfer wajib terisi.",
        )),
        None => Ok(()),
    }
}
