//! Pembantu test modul `layanan_khusus`: seeder dan akun.

use app::modules::akses::User;

/// Akun pegawai berperan tertentu; perannya harus sudah terpasang oleh seeder peran.
pub async fn pengguna_peran(nama_peran: &str, email: &str) -> laravel::Result<User> {
    let id = app::testing::pegawai_dengan_peran(nama_peran, email).await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Bentuk awal setiap test proses layanan khusus: seeder, lalu akun admin.
pub async fn siapkan(email: &str) -> laravel::Result<User> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;
    pengguna_peran("Admin", email).await
}
