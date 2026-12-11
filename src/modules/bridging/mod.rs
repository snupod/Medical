//! Bridging: SEP BPJS VClaim, klaim JKN, jejak panggilan, Satu Sehat, antrean laporan
//! Kemenkes, katalog INA-CBG, panel kunjungan bridging, dan penerusan Antrean dan rujukan PCare.
//!
//! Kredensial layanan luar dibaca lewat model kredensial modul `pengaturan`; modul lain
//! membaca dan mengubah tabel modul ini hanya lewat API publik di sini.

mod domain;
mod handlers;
mod inacbg;
pub mod jejak;
mod kemkes;
mod klaim;
mod kredensial;
pub mod kripto;
mod kunjungan;
mod models;
mod pencarian;
mod pendengar_pcare;
mod pendengar_rujukan;
mod satusehat;
mod sep;
mod transport;

pub use handlers::routes;
pub use kemkes::{kirim as kirim_laporan_kemkes, susun_rl4a, susun_rl4b};
pub use kunjungan::{BarisKunjungan, Saringan as SaringanKunjungan, sinkronkan as sinkronkan_kunjungan};
pub use models::{
    BerkasKlaim, BridgingLog, InacbgGrouping, InacbgTarif, KemkesLaporanAntrean, KemkesSinkron, KesehatanBridging,
    Klaim, KunciToken, Sep,
};
pub use pencarian::{Peserta, Rujukan, peserta as cari_peserta, rujukan as cari_rujukan};
pub use pendengar_pcare::{antrian_pelayanan_diperbarui, status_pcare};
pub use pendengar_rujukan::rujukan_pelayanan_dikirim;
pub use satusehat::{antri_pasien, kirim as kirim_antrean, token as token_satusehat};
pub use sep::{BarisPasienSep, Saring};
