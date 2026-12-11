//! Kasir: transaksi pembayaran, tagihan, dana pasien, billing gabungan, dan tutup kas.
//!
//! Modul lain membaca dan mengubah tabel modul ini hanya lewat API publik di sini.

mod bayar;
mod billing;
pub mod dana;
mod domain;
mod handlers;
mod kait_terbayar;
mod models;
mod nomor;
mod tagihan;
mod tutup;

pub use handlers::routes;
pub use models::{
    BillingGabungan, Deposit, Diskon, Kasir, KasirDetail, KasirTutup, Piutang, PiutangAngsuran, Tagihan,
    TagihanKomponen, TagihanPendaftaran, VirtualAccount,
};
pub use nomor::{JenisDokumen, berikut};
pub use tagihan::{tambah_diskon, tambah_rincian};
