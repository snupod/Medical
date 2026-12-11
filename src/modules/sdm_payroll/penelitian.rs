//! Penelitian klinik: usulan baru dan alur status draft → berjalan → selesai.

use jiff::civil::Date;
use laravel::model::create;
use laravel::pagination::Paginator;
use laravel::validation::invalid;
use serde::Serialize;

use super::domain::{StatusPenelitian, ubah_status_penelitian};
use super::models::Penelitian;

/// Baris penelitian pada prop halaman (`penelitians.data[]`).
#[derive(Serialize)]
pub struct BarisPenelitian {
    pub id: i64,
    pub judul: String,
    pub status: String,
    pub tanggal_mulai: Option<String>,
    pub tanggal_selesai: Option<String>,
    pub catatan: Option<String>,
}

/// Halaman penelitian: 25 usulan terbaru.
pub async fn halaman() -> laravel::Result<Paginator<BarisPenelitian>> {
    let halaman = Penelitian::query().order_by(Penelitian::id.desc()).paginate(25).await?;

    Ok(halaman.map(|p| BarisPenelitian {
        id: p.id,
        judul: p.judul,
        status: p.status,
        tanggal_mulai: p.tanggal_mulai.map(|d| d.to_string()),
        tanggal_selesai: p.tanggal_selesai.map(|d| d.to_string()),
        catatan: p.catatan,
    }))
}

/// Masukan usulan penelitian baru.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanBuat {
    #[validate(required, max_length(200))]
    pub judul: String,
    pub ketua_id: Option<i64>,
    pub tanggal_mulai: Option<Date>,
    pub tanggal_selesai: Option<Date>,
    pub catatan: Option<String>,
}

/// Buat usulan penelitian baru dengan status `draft`.
pub async fn buat(input: MasukanBuat) -> laravel::Result<()> {
    create!(Penelitian {
        judul: input.judul,
        ketua_id: input.ketua_id,
        status: "draft".to_owned(),
        tanggal_mulai: input.tanggal_mulai,
        tanggal_selesai: input.tanggal_selesai,
        catatan: input.catatan,
    })
    .await?;

    Ok(())
}

/// Masukan pengubahan status.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanStatus {
    #[validate(required)]
    pub status: String,
    pub tanggal_selesai: Option<Date>,
}

/// Ubah status penelitian mengikuti alur yang sah; tanggal selesai yang dikirim ikut tersimpan
/// terlebih dahulu seperti lama. Alur yang tidak sah atau selesai tanpa tanggal ditolak dengan
/// pesan (lama `withErrors` di pesan galat).
pub async fn ubah_status(id: i64, input: MasukanStatus) -> laravel::Result<std::result::Result<(), String>> {
    let Some(mut penelitian) = Penelitian::find(id).await? else {
        return Ok(Err("Penelitian tidak ditemukan.".to_owned()));
    };
    let Some(status) = StatusPenelitian::dari(&input.status) else {
        invalid!(status => "Status penelitian tidak dikenal.");
    };
    let kini = StatusPenelitian::dari(&penelitian.status)
        .ok_or_else(|| laravel::Error::msg("status penelitian tersimpan tidak dikenal"))?;
    if input.tanggal_selesai.is_some() {
        penelitian.update().tanggal_selesai(input.tanggal_selesai).await?;
    }
    let selesai_tersimpan = match input.tanggal_selesai {
        Some(tanggal) => Some(tanggal),
        None => penelitian.tanggal_selesai,
    };

    match ubah_status_penelitian(kini, status) {
        Ok(status) => {
            // Penyelesaian wajib tanggal selesai; status yang sama dibiarkan seperti lama.
            let berubah = kini != status;
            if berubah && status == StatusPenelitian::Selesai && selesai_tersimpan.is_none() {
                return Ok(Err("Penelitian selesai wajib memiliki tanggal selesai.".to_owned()));
            }
            if berubah {
                penelitian.update().status(status.nilai()).await?;
            }
            Ok(Ok(()))
        }
        Err(galat) => Ok(Err(galat.pesan)),
    }
}
