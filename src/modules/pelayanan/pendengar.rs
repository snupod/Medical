//! Pendengar modul `pelayanan` atas event [`crate::modules::pendaftaran`]: menulis tabel
//! `pelayanan_statuses` milik modul ini, mengikuti penulisan langsung yang dulu dilakukan
//! controller pendaftaran (`Pelayanan_status::updateOrCreate`).
//!
//! - `PendaftaranTercatat` → `status_daftar = 1` (terdaftar) beserta pasien dan tanggalnya.
//! - `PendaftaranHadir` → `status_daftar = 2` (hadir).
//! - `PendaftaranDipanggil` → tahap yang dipanggil naik (`perawat` berjalan, `dokter` hadir
//!   dengan waktu panggil dan perawat final).
//! - `PendaftaranDibatalkan` → baris status dan kunjungan milik modul ini dihapus, perilaku
//!   `pendaftaranbatal` lama.

use laravel::event::{Event, listener};
use laravel::model::create;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use super::domain;
use super::models::{Pelayanan, StatusKunjungan};
use crate::kernel::waktu::ZONA_WAKTU;

use super::status;

/// Ubah `tanggal` event (`YYYY-MM-DD HH:MM:SS`) menjadi waktu dengan zona aplikasi.
fn ke_waktu(tanggal: &str) -> Option<Timestamp> {
    let tanggal_mulai = tanggal.get(..10)?.parse::<Date>().ok()?;
    let jam = tanggal.get(11..13)?.parse::<i8>().ok()?;
    let menit = tanggal.get(14..16)?.parse::<i8>().ok()?;
    let detik = tanggal.get(17..19)?.parse::<i8>().ok()?;

    tanggal_mulai
        .at(jam, menit, detik, 0)
        .in_tz(ZONA_WAKTU)
        .ok()
        .map(|saat| saat.timestamp())
}

/// Kunjungan baru tercatat pada pendaftaran: baris status dibuat dengan `status_daftar = 1`.
#[listener]
pub async fn pendaftaran_tercatat(
    event: Event<crate::modules::pendaftaran::PendaftaranTercatat>,
) -> laravel::Result<()> {
    StatusKunjungan::update_or_create(
        StatusKunjungan::nomor_register.eq(event.nomor_register.clone()),
        create!(StatusKunjungan {
            nomor_register: event.nomor_register.clone(),
            pasien_id: Some(event.pasien_id),
            tanggal_kujungan: ke_waktu(&event.tanggal),
            status_daftar: domain::STATUS_DAFTAR_TERDAFTAR,
            ..
        }),
    )
    .await?;

    // Baris kunjungan pelayanan dibuat di sini: seluruh halaman pemeriksaan
    // mensyaratkannya, dan tidak ada jalur lain yang membuatnya.
    if let Some(p) = crate::modules::pendaftaran::Pendaftaran::find(event.pendaftaran_id).await?
        && !Pelayanan::query()
            .filter(Pelayanan::nomor_register.eq(event.nomor_register.clone()))
            .exists()
            .await?
        && let Some(tanggal) = event.tanggal.get(..10).and_then(|t| t.parse::<Date>().ok())
    {
        create!(Pelayanan {
            nomor_rm: p.nomor_rm.clone(),
            pasien_id: p.pasien_id.map(|id| id.to_string()).unwrap_or_default(),
            nomor_register: event.nomor_register.clone(),
            tanggal_kujungan: tanggal,
            poli_id: p.poli_id.map(|id| id.to_string()).unwrap_or_default(),
            dokter_id: p.dokter_id.map(|id| id.to_string()).unwrap_or_default(),
            ..
        })
        .await?;
    }

    Ok(())
}

/// Pasien ditandai hadir di loket: `status_daftar = 2`, identitasnya ikut disegarkan.
#[listener]
pub async fn pendaftaran_hadir(event: Event<crate::modules::pendaftaran::PendaftaranHadir>) -> laravel::Result<()> {
    StatusKunjungan::update_or_create(
        StatusKunjungan::nomor_register.eq(event.nomor_register.clone()),
        create!(StatusKunjungan {
            nomor_register: event.nomor_register.clone(),
            pasien_id: Some(event.pendaftaran_id),
            tanggal_kujungan: ke_waktu(&event.tanggal),
            status_daftar: domain::STATUS_DAFTAR_HADIR,
            ..
        }),
    )
    .await?;

    Ok(())
}

/// Antrean dipanggil pada satu tahap: `perawat` menaikkan status perawat (1), `dokter` hadir
/// memeriksa (waktu panggil terisi, perawat dipaksa final); tahap `pendaftaran` tidak menyentuh
/// tabel modul ini.
#[listener]
pub async fn pendaftaran_dipanggil(
    event: Event<crate::modules::pendaftaran::PendaftaranDipanggil>,
) -> laravel::Result<()> {
    match event.tahap.as_str() {
        "perawat" => {
            status::tandai_perawat_berjalan(&event.nomor_register).await?;
        }
        "dokter" => {
            status::set_dokter_hadir(&event.nomor_register).await?;
        }
        _ => {}
    }

    Ok(())
}

/// Kunjungan dibatalkan: baris status dan kunjungan milik modul ini dihapus seperti lama.
#[listener]
pub async fn pendaftaran_dibatalkan(
    event: Event<crate::modules::pendaftaran::PendaftaranDibatalkan>,
) -> laravel::Result<()> {
    StatusKunjungan::query()
        .filter(StatusKunjungan::nomor_register.eq(event.nomor_register.clone()))
        .delete()
        .await?;
    Pelayanan::query()
        .filter(Pelayanan::nomor_register.eq(event.nomor_register.clone()))
        .delete()
        .await?;

    Ok(())
}
