//! Kontrak yang disediakan modul lain untuk modul `pendaftaran`.
//!
//! `PenyediaStatusKunjungan` dibaca dari data tahap pelayanan yang milik modul `pelayanan`
//! (tahapan perawat, dokter, dan bidan atas satu kunjungan); `GerbangKunjungan` ditegakkan
//! modul `apotek` saat kunjungan difinalkan. Modul penyedia mendaftarkan implementasinya ke
//! container; bila belum ada, pemakai memakai jawaban bawaan yang aman.

use std::collections::BTreeMap;

use async_trait::async_trait;

pub use super::domain::Temuan;
use crate::kernel::galat::Galat;

/// Tahap satu kunjungan menurut nomor register, seperti kolom pada layar pendaftaran.
/// Semua nol berarti belum masuk tahap mana pun.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusKunjungan {
    /// 0 belum hadir, 1 terdaftar, 2 hadir, 3 dibatalkan.
    pub status_daftar: i64,
    /// 0 menunggu, 1 sedang dilayani, 2 selesai perawat.
    pub status_perawat: i64,
    /// 0 menunggu, 1 sedang dilayani, 2 selesai dokter.
    pub status_dokter: i64,
    /// 0 menunggu, 1 sedang dilayani, 2 selesai bidan (poli KIA).
    pub status_bidan: i64,
    /// Waktu perubahan tahap terakhir yang tercatat modul pelayanan.
    pub waktu: Option<jiff::Timestamp>,
}

/// Pembaca keadaan tahap kunjungan; disediakan modul `pelayanan`, lalu di-tiruan pada test.
#[async_trait]
pub trait PenyediaStatusKunjungan: Send + Sync {
    /// Keadaan tahap untuk tiap nomor register; nomor yang tidak dikenal diabaikan.
    async fn muat(&self, nomor_register: &[String]) -> Result<BTreeMap<String, StatusKunjungan>, Galat>;
}

/// Konteks kunjungan yang diperiksa gerbang keselamatan.
#[derive(Clone, Debug)]
pub struct KonteksKunjungan {
    pub id: i64,
    pub nomor_register: String,
    /// Teks `YYYY-MM-DD HH:MM:SS` kolom `tanggal_kujungan`.
    pub tanggal: String,
    /// Teks sejenis bila kunjungan sudah punya tanggal pulang.
    pub tanggal_pulang: Option<String>,
}

/// Gerbang keselamatan kunjungan pada finalisasi; disediakan modul `apotek` (aturan obat,
/// pencatatan bypass, dan pemotongan stok).
#[async_trait]
pub trait GerbangKunjungan: Send + Sync {
    /// Seluruh temuan atas kunjungan, tanpa mengubah apa pun.
    async fn periksa(&self, konteks: &KonteksKunjungan) -> Result<Vec<Temuan>, Galat>;

    /// Terapkan keputusan petugas: catat bypass yang dilewati lalu potong stok resepnya.
    /// Kembalikan banyaknya mutasi stok yang dibuat.
    async fn terapkan(
        &self,
        konteks: &KonteksKunjungan,
        temuan_bypass: &[usize],
        alasan_bypass: Option<&str>,
        petugas_id: i64,
    ) -> Result<usize, Galat>;
}
