//! Instalasi ini dijalankan sebagai fasilitas jenis apa.

use laravel::config::Section;

use crate::modules::pengaturan::JenisFasilitas;

/// Jenis fasilitas instalasi ini.
#[derive(Clone, Section)]
pub struct Fasilitas {
    /// Dibaca dari `KODE_FASILITAS`: `PRATAM`, `UTAMA`, `RS`, `PUSKESMAS`, atau `MANDIRI`.
    /// Aplikasi menolak menyala bila kodenya tak dikenal.
    #[env("KODE_FASILITAS", default = JenisFasilitas::RumahSakit)]
    pub jenis: JenisFasilitas,
}
