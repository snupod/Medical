//! Pengaturan: modul dan fasilitas, identitas aplikasi, serta kredensial layanan luar.
//!
//! Modul lain membaca pengaturan lewat API publik modul ini; tabelnya hanya diubah di sini.

mod actions;
mod domain;
mod handlers;
mod models;
mod modul_aktif;
mod seeder;

pub use handlers::routes;
pub use models::{
    ExternalDatabase, JenisFasilitas, Modul, ModulKlinik, NomorDokumen, SetBpjs, SetSehat, SettingFasilitas, WebSetting,
};
pub use modul_aktif::{fasilitas_aktif, kode_modul_aktif, kode_modul_pada};
pub use seeder::fasilitas;
