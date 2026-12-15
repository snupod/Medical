//! Saluran perubahan permintaan barang ke peramban lewat server-sent events.
//!
//! Setiap aksi yang mengubah permintaan mengumumkan kode dan jenis perubahannya di kanal
//! siaran dalam proses. Koneksi `GET /api/gudang/aliran` hanya menyalin pengumuman itu;
//! tidak ada kueri berkala, jadi server menganggur selama permintaan tidak berubah.
//!
//! `ponytail:` kanal ini hidup di satu proses. Bila aplikasi dijalankan di beberapa proses,
//! ganti isi `kabarkan`/`aliran` dengan Redis pub/sub; pemanggil dan peramban tidak berubah.

use std::sync::LazyLock;

use laravel::http::Json;
use laravel::http::sse::{Event, EventStream};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;
use tokio::sync::broadcast;

use crate::modules::akses::User;

/// Cukup untuk menampung ledakan perubahan singkat; koneksi yang tertinggal cukup menyusul
/// dengan memuat ulang halaman.
const KAPASITAS: usize = 64;

/// Satu perubahan permintaan: kode request dan jenis perubahannya
/// (`kirim`, `konfirmasi`, `proses`, `terima`, `tolak`).
#[derive(Clone, Debug, Serialize)]
pub struct Perubahan {
    pub kode_request: String,
    pub jenis: &'static str,
}

static SALURAN: LazyLock<broadcast::Sender<Perubahan>> = LazyLock::new(|| broadcast::channel(KAPASITAS).0);

/// Umumkan bahwa permintaan `kode_request` berubah dengan jenis `jenis`.
/// Tanpa koneksi terbuka, pesannya dibuang.
pub fn kabarkan(kode_request: &str, jenis: &'static str) {
    if !kode_request.is_empty() {
        let _ = SALURAN.send(Perubahan {
            kode_request: kode_request.to_owned(),
            jenis,
        });
    }
}

/// Aliran perubahan permintaan untuk sesi login. Peramban hanya memuat ulang halaman saat
/// menerima pengumuman; koneksi diam tidak menghasilkan kueri.
pub async fn aliran_permintaan(_pengguna: Authenticated<User>) -> EventStream {
    EventStream::channel(|pengirim| async move {
        let mut langganan = SALURAN.subscribe();

        // Menyambung ulang juga menyegarkan halaman, menutup celah perubahan saat koneksi putus.
        pengirim
            .send(Event::new("permintaan", Json(json!({ "jenis": "sambung" }))))
            .await?;

        loop {
            let perubahan = match langganan.recv().await {
                Ok(perubahan) => perubahan,
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            };

            pengirim
                .send(Event::new(
                    "permintaan",
                    Json(json!({ "jenis": perubahan.jenis, "kode_request": perubahan.kode_request })),
                ))
                .await?;
        }

        Ok(())
    })
}
