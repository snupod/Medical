//! Pembantu test modul `laporan`: pengguna berizin dan katalog RL contoh.

use laravel::model::create;

use app::modules::akses::User;

/// Akun pelaporan berizin menurut seeder peran.
pub async fn pelapor(email: &str) -> laravel::Result<User> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;
    let id = app::testing::pegawai_dengan_peran("Admin", email).await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Pengguna tanpa posker apa pun untuk uji 403.
pub async fn tanpa_peran(email: &str) -> laravel::Result<User> {
    // Fasilitas disiapkan seperti pelapor: tanpanya middleware modul menjawab 404
    // sebelum pemeriksaan izin, padahal yang diuji adalah penolakan izinnya.
    app::modules::pengaturan::fasilitas().await?;
    create!(User {
        name: "Tanpa Peran".to_owned(),
        email: email.to_owned(),
        password: "rahasia-benar",
    })
    .await
}

/// Satu baris katalog RL 4a; dipakai test pembangun RL.
pub async fn baris_katalog(form: &str, urut: u16, deskripsi: &str, kode_icd: &str) -> laravel::Result<i64> {
    Ok(create!(app::modules::laporan::RlGolonganPenyakit {
        form: form.to_owned(),
        id_jenis: 1,
        urut,
        deskripsi: deskripsi.to_owned(),
        kode: Some(kode_icd.to_owned()),
        kode_hirarki: None,
        kode_icd: Some(kode_icd.to_owned()),
    })
    .await?
    .id)
}
