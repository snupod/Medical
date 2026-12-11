//! Seeder bawaan: merangkai seeder tiap modul secara berurutan.
//!
//! Fasilitas lebih dulu, karena daftar peran bergantung pada modul yang aktif pada fasilitas.

use laravel::db::seeder;

/// Muat data awal seluruh modul.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    crate::modules::pengaturan::fasilitas().await?;
    crate::modules::akses::peran().await
}
