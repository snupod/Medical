//! Rawat inap: ruangan, kamar, tempat tidur, admisi, mutasi ruang, permintaan tempat tidur,
//! tarif kamar, dan perekaman rekonsiliasi obat lewat kontraknya.

mod aksi;
pub mod domain;
mod handlers;
pub mod kontrak;
mod models;

pub use handlers::routes;
pub use kontrak::{ObatRekonsiliasi, PerekamRekonsiliasi};
pub use models::{Admisi, Kamar, MutasiRuang, PermintaanTempatTidur, Rencana, Ruangan, TarifKamar, TempatTidur};
