//! Model modul `sdm_payroll`.

mod dokter;
mod medis;
mod payroll;
mod perawat;
mod staff;

pub use dokter::Dokter;
pub use medis::{
    DokterJadwal, DokterPelatihan, DokterPendidikan, DokterSubspesialis, Lisensi, Penelitian, PerawatPelatihan,
    PerawatPendidikan, ResidensiJadwal, ResidensiLogbook,
};
pub use payroll::{Absensi, Cuti, JabatanSdm, PegajianGaji, Periode};
pub use perawat::Perawat;
pub use staff::Staff;
