//! Saluran perubahan papan pendaftaran ke peramban lewat server-sent events.
//!
//! Setiap aksi yang mengubah kunjungan mengumumkan tanggalnya di kanal siaran dalam proses.
//! Koneksi `GET /api/pendaftaran/aliran` hanya menyalin pengumuman itu; tidak ada kueri
//! berkala, jadi server menganggur selama papan tidak berubah.
//!
//! `ponytail:` kanal ini hidup di satu proses. Bila aplikasi dijalankan di beberapa proses,
//! ganti isi `kabarkan`/`langganan` dengan Redis pub/sub; pemanggil dan peramban tidak berubah.

use std::sync::LazyLock;

use laravel::http::Json;
use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;
use tokio::sync::broadcast;

use crate::modules::akses::User;

/// Cukup untuk menampung ledakan perubahan singkat; koneksi yang tertinggal cukup menyusul
/// dengan memuat ulang papan.
const KAPASITAS: usize = 64;

/// Satu perubahan papan: tanggal kunjungan (`YYYY-MM-DD`) dan jenis perubahannya.
#[derive(Clone, Debug, Serialize)]
pub struct Perubahan {
    pub tanggal: String,
    pub jenis: &'static str,
}

static SALURAN: LazyLock<broadcast::Sender<Perubahan>> = LazyLock::new(|| broadcast::channel(KAPASITAS).0);

/// Umumkan bahwa papan `tanggal` berubah. Tanpa koneksi terbuka, pesannya dibuang.
pub fn kabarkan(tanggal: &str, jenis: &'static str) {
    let tanggal = tanggal.get(..10).unwrap_or(tanggal).to_owned();
    let _ = SALURAN.send(Perubahan { tanggal, jenis });
}

fn langganan() -> broadcast::Receiver<Perubahan> {
    SALURAN.subscribe()
}

/// Saringan aliran: satu tanggal papan, dan token untuk akses monitor publik.
#[laravel::query]
#[derive(Serialize)]
pub struct SaringanAliran {
    pub tanggal: Option<String>,
    pub token: Option<String>,
}

/// Token monitor yang dibuat sistem dan disimpan di pengaturan; kosong berarti akses publik
/// tertutup. Dibaca dari database agar bisa diputar kapan saja dari halaman Pengaturan.
pub async fn token_sah(token: Option<&str>) -> bool {
    let Some(token) = token.filter(|t| !t.is_empty()) else {
        return false;
    };

    match crate::modules::pengaturan::WebSetting::query()
        .order_by(crate::modules::pengaturan::WebSetting::id)
        .first()
        .await
    {
        Ok(Some(pengaturan)) => pengaturan.token_monitor.as_deref() == Some(token),
        _ => false,
    }
}

fn buat_aliran(saringan: SaringanAliran) -> EventStream {
    let tanggal = saringan.tanggal.and_then(|teks| {
        let teks = teks.trim();
        (!teks.is_empty()).then(|| teks.get(..10).unwrap_or(teks).to_owned())
    });

    EventStream::channel(move |pengirim| async move {
        let mut langganan = langganan();

        // Menyambung ulang juga menyegarkan papan, menutup celah perubahan saat koneksi putus.
        pengirim
            .send(Event::new("papan", Json(json!({ "jenis": "sambung" }))))
            .await?;

        loop {
            let perubahan = match langganan.recv().await {
                Ok(perubahan) => perubahan,
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            };

            if tanggal.as_deref().is_some_and(|diminta| diminta != perubahan.tanggal) {
                continue;
            }

            pengirim
                .send(Event::new(
                    "papan",
                    Json(json!({ "jenis": perubahan.jenis, "tanggal": perubahan.tanggal })),
                ))
                .await?;
        }

        Ok(())
    })
}

/// Aliran perubahan papan untuk satu tanggal (sesi login). Peramban hanya memuat ulang papan
/// saat menerima pengumuman; koneksi diam tidak menghasilkan kueri.
pub async fn aliran(_pengguna: Authenticated<User>, Query(saringan): Query<SaringanAliran>) -> EventStream {
    buat_aliran(saringan)
}

/// Aliran yang sama untuk layar monitor publik tanpa login, dikunci token instalasi.
/// Muatan pengumumannya hanya jenis dan tanggal — tanpa data pasien.
pub async fn aliran_publik(saringan: SaringanAliran) -> laravel::Result<EventStream> {
    if !token_sah(saringan.token.as_deref()).await {
        return Err(laravel::abort(403));
    }

    Ok(buat_aliran(saringan))
}
