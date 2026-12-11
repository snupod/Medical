//! Kontrak yang disediakan modul lain untuk modul `rawat_inap`.
//!
//! Data rekonsiliasi obat tiga titik milik modul `pelayanan` (tabelnya dan gerbang
//! kelengkapannya disana); layar rekonsiliasi rawat inap membaca dan merekam lewat kontrak
//! ini. Modul penyedia mendaftarkan implementasinya ke container, lalu di-tiruan pada test.

use async_trait::async_trait;
use serde_json::Value;

use super::domain::TitikRekonsiliasi;
use crate::kernel::galat::Galat;

/// Satu baris obat pada rekonsiliasi.
#[derive(Clone, Debug)]
pub struct ObatRekonsiliasi {
    pub name: String,
    pub dosis: String,
    pub rute: String,
}

/// Rekaman dan bacaan rekonsiliasi obat; disediakan modul `pelayanan`, lalu di-tiruan pada test.
#[async_trait]
pub trait PerekamRekonsiliasi: Send + Sync {
    /// Daftar baris rekonsiliasi untuk satu pilihan pendaftaran (atau seluruhnya bila `None`),
    /// bentuknya baris halaman rekonsiliasi.
    async fn daftar(&self, pendaftaran_id: Option<i64>) -> Result<Value, Galat>;

    /// Catat satu titik rekonsiliasi atas satu kunjungan.
    async fn catat(
        &self,
        pendaftaran_id: i64,
        titik: TitikRekonsiliasi,
        daftar: &[ObatRekonsiliasi],
        catatan: Option<&str>,
        petugas: i64,
    ) -> Result<(), Galat>;
}
