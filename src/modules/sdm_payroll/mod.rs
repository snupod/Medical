//! SDM dan penggajian: data pegawai (staff, dokter, perawat), jadwal, lisensi, pemetaan
//! subspesialis, residensi, penelitian, kehadiran, cuti, dan gaji.
//!
//! Fase 2 hanya menulis data pegawai (rantai izin memerlukannya); sisanya dibangun di Fase 4.

mod akun;
mod baris;
mod dokter;
pub mod domain;
mod handlers;
mod jadwal;
mod kelengkapan;
mod lisensi;
mod models;
mod payroll;
mod pegawai;
mod pemetaan;
mod penelitian;
mod perawat;
mod posker_pengguna;
mod residensi;
mod unggah;

pub use baris::Saringan;
pub use handlers::routes;
pub use models::{
    Absensi, Cuti, Dokter, DokterJadwal, DokterPelatihan, DokterPendidikan, DokterSubspesialis, JabatanSdm, Lisensi,
    PegajianGaji, Penelitian, Perawat, PerawatPelatihan, PerawatPendidikan, Periode, ResidensiJadwal, ResidensiLogbook,
    Staff,
};
