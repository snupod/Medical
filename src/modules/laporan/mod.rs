//! Laporan: antrean pelaporan SIRS ke Kemenkes, indikator hunian, dan katalog RL.
//!
//! Modul lain membaca dan mengubah tabel modul ini hanya lewat API publik di sini.

mod actions;
pub mod domain;
mod handlers;
mod models;

pub use actions::{kirim as kirim_laporan_sirs, susun as susun_laporan_sirs};
pub use handlers::routes;
pub use models::{LaporanSirs, RlGolonganPenyakit, SirsIndikator};
