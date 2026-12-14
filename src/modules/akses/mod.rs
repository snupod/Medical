//! Akses: akun pengguna, posisi kerja, peran, dan izin.
//!
//! Posisi kerja (`posker`) membawa peran, dan peran membawa izin. Akun pengguna dihubungkan ke
//! posisi lewat data pegawai, yang diserahkan modul `sdm_payroll` lewat kontrak `PenyediaPosker`.

mod actions;
mod auth;
mod middleware;
mod models;
mod penyedia_pengguna;
mod seeder;

pub use actions::{daftar_semua_izin, izin_dasar_pengguna, izin_pengguna, periksa_izin, simpan_override_izin};
pub use auth::{routes, tampilkan_login};
pub use middleware::{can, kunci_api_gudang, pastikan_modul};
pub use models::{Permission, Posker, Role, User, UserFactory};
pub use penyedia_pengguna::PenggunaLogin;
pub use seeder::{GUARD, peran};

use crate::kernel::pelaku::Pelaku;

/// Pengguna yang terautentikasi adalah pelaku proses; namanya menjadi stempel audit `user_input`.
impl From<&User> for Pelaku {
    fn from(pengguna: &User) -> Self {
        Self {
            nama: pengguna.name.clone(),
        }
    }
}
