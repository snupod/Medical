//! Apotek: resep domain, gerbang keselamatan, stok FEFO, faktur prabayar, monitor, dan depo.
//!
//! Modul lain tidak menulis tabelnya langsung: stok diubah lewat [`pengurang`] yang menjaga
//! ledger `apotek_stok_mutasi` tetap tertelusur.

pub mod batch_gudang;
mod depo;
pub mod domain;
mod faktur;
mod gerbang;
mod handlers;
mod models;
mod monitor;
pub mod pengurang;
mod penyusun;
mod resep;
pub mod status_kasir;
mod stok;
mod verifikasi;

pub use handlers::routes;
pub use models::{
    Apotek, ApotekPrebayar, AuditBypass, DepoFarmasi, DepoStok, Resep, ResepItem, RestriksiDimensi, RestriksiHari,
    RestriksiVariabel, StatusMonitorApotek, StokApotek, StokMutasi, StokTerbuka,
};
