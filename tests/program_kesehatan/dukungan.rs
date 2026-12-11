//! Pembantu test modul `program_kesehatan`: seeder, akun, dan pasien contoh.

use app::modules::akses::User;
use app::modules::program_kesehatan::StpPenyakit;
use jiff::civil::Date;
use laravel::model::create;

/// Akun pegawai berperan tertentu; perannya harus sudah terpasang oleh seeder peran.
pub async fn pengguna_peran(nama_peran: &str, email: &str) -> laravel::Result<User> {
    let id = app::testing::pegawai_dengan_peran(nama_peran, email).await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Bentuk awal setiap test proses program kesehatan: seeder, lalu akun admin.
pub async fn siapkan(email: &str) -> laravel::Result<User> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;
    pengguna_peran("Admin", email).await
}

/// Satu pasien contoh; idnya diambil dari database, tanpa mengandaikan nomor tertentu.
pub async fn pasien(nama: &str) -> laravel::Result<i64> {
    let nomor: i64 = laravel::db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .unwrap_or(0);
    Ok(create!(app::modules::pasien::Pasien {
        uuid: format!("uuid-prog-{nomor}"),
        no_rm: format!("{:06}", nomor + 1),
        nama: nama.to_owned(),
        tanggal_lahir: Some(Date::constant(1994, 7, 7)),
        jenis_kelamin: Some("P".to_owned()),
        kewarganegaraan: "wni".to_owned(),
    })
    .await?
    .id)
}

/// Penyakit surveilans contoh untuk uji KLB.
pub async fn penyakit(kode: &str, nama: &str, kategori: &str, klb_ambang: i32) -> laravel::Result<i64> {
    Ok(create!(StpPenyakit {
        kode: kode.to_owned(),
        nama: nama.to_owned(),
        kategori: kategori.to_owned(),
        klb_ambang,
    })
    .await?
    .id)
}
