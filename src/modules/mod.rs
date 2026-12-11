//! Modul bisnis. Tiap modul hanya mengekspos API publiknya lewat `mod.rs`; peta modul, pemilik
//! tabel, dan arah dependensinya ada di [`crate::modul`].

pub mod akses;
pub mod akuntansi;
pub mod apotek;
pub mod bridging;
pub mod gudang;
pub mod kasir;
pub mod laporan;
pub mod layanan_khusus;
pub mod master;
pub mod pasien;
pub mod pelayanan;
pub mod pendaftaran;
pub mod pengaturan;
pub mod penunjang;
pub mod program_kesehatan;
pub mod rawat_inap;
pub mod sdm_payroll;
