//! Residensi: jadwal praktik residen per unit dan tanggal, dan pengesahan logbook oleh pembimbing.

use jiff::civil::Date;
use laravel::model::create;
use laravel::pagination::Paginator;
use serde::Serialize;

use super::models::{ResidensiJadwal, ResidensiLogbook};

/// Baris jadwal pada prop halaman (`jadwals.data[]`).
#[derive(Serialize)]
pub struct BarisJadwal {
    pub id: i64,
    pub residen_id: i64,
    pub pembimbing_id: Option<i64>,
    pub unit: String,
    pub tanggal: String,
    pub status: String,
    pub logbooks: Vec<BarisLogbook>,
}

/// Logbook pada baris jadwal.
#[derive(Serialize)]
pub struct BarisLogbook {
    pub id: i64,
    pub kegiatan: String,
    pub diverifikasi: bool,
}

/// Masukan penjadwalan residen.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required, min_value(1))]
    pub residen_id: i64,
    #[validate(min_value(1))]
    pub pembimbing_id: Option<i64>,
    #[validate(required, max_length(100))]
    pub unit: String,
    #[validate(required)]
    pub tanggal: Date,
    pub status: Option<String>,
}

/// Halaman residensi: 25 jadwal terbaru dengan logbooknya. Dua kueri berapa pun isinya.
pub async fn halaman() -> laravel::Result<Paginator<BarisJadwal>> {
    let jadwal = ResidensiJadwal::query()
        .order_by(ResidensiJadwal::id.desc())
        .paginate(25)
        .await?;
    let id_kumpulan: Vec<i64> = jadwal.items().iter().map(|j| j.id).collect();
    let logbook = if id_kumpulan.is_empty() {
        Vec::new()
    } else {
        ResidensiLogbook::query()
            .filter(ResidensiLogbook::jadwal_id.is_in(&id_kumpulan))
            .order_by(ResidensiLogbook::id)
            .get()
            .await?
    };

    let isi = jadwal.map(|j| BarisJadwal {
        id: j.id,
        residen_id: j.residen_id,
        pembimbing_id: j.pembimbing_id,
        unit: j.unit,
        tanggal: j.tanggal.to_string(),
        status: j.status,
        logbooks: logbook
            .iter()
            .filter(|l| l.jadwal_id == j.id)
            .map(|l| BarisLogbook {
                id: l.id,
                kegiatan: l.kegiatan.clone(),
                diverifikasi: l.diverifikasi,
            })
            .collect(),
    });

    Ok(isi)
}

/// Jadwalkan residen; bentrok pada residen, tanggal, dan unit ditolak dengan pesan (lama
/// `Jadwal residen bentrok pada tanggal dan unit tersebut.`).
pub async fn jadwalkan(input: Masukan) -> laravel::Result<std::result::Result<(), String>> {
    let bentrok = ResidensiJadwal::query()
        .filter(ResidensiJadwal::residen_id.eq(input.residen_id))
        .filter(ResidensiJadwal::tanggal.eq(input.tanggal))
        .filter(ResidensiJadwal::unit.eq(&input.unit))
        .exists()
        .await?;
    if bentrok {
        return Ok(Err("Jadwal residen bentrok pada tanggal dan unit tersebut.".to_owned()));
    }

    create!(ResidensiJadwal {
        residen_id: input.residen_id,
        pembimbing_id: input.pembimbing_id,
        unit: input.unit,
        tanggal: input.tanggal,
        status: input.status.unwrap_or_else(|| "terjadwal".to_owned()),
    })
    .await?;

    Ok(Ok(()))
}

/// Sahkan logbook kegiatan atas nama pembimbing yang menjalankan.
pub async fn verifikasi_logbook(logbook_id: i64, oleh: i64) -> laravel::Result<std::result::Result<(), String>> {
    let Some(logbook) = ResidensiLogbook::find(logbook_id).await? else {
        return Ok(Err("Logbook tidak ditemukan.".to_owned()));
    };
    let mut logbook = logbook;
    logbook
        .update()
        .diverifikasi(true)
        .diverifikasi_oleh(Some(oleh))
        .await?;

    Ok(Ok(()))
}
