//! Pasien: data pasien dan riwayatnya.
//!
//! Modul lain tidak menulis tabel pasien secara langsung: riwayat dicatat lewat [`catat_riwayat`]
//! dan nomor antrian pendaftaran dibuat oleh pendengar event [`PasienDidaftarkan`].

mod actions;
pub mod domain;
mod events;
mod handlers;
mod models;
mod persetujuan;
mod riwayat;
mod verifikasi;

pub use domain::BATAS_RIWAYAT;
pub use events::PasienDidaftarkan;
pub use handlers::routes;
pub use models::{Pasien, PasienHistory};
pub use riwayat::{Riwayat, catat_riwayat};
