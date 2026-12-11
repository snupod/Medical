//! Test proses `pengaturan_gambar_profil`: logo aplikasi terunggah lewat
//! `/api/web-settings/update` (multipart), tersimpan di disk `setting`, dan disajikan
//! kembali di `/setting/*` seperti aplikasi lama.

use app::modules::akses::{User, peran};
use app::modules::pengaturan::fasilitas;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;

use app::testing::pegawai_dengan_peran;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Unggah logo: tersimpan, namanya tercatat, dan berkasnya disajikan di `/setting/*`.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pengaturan_gambar_profil(app: Application) -> laravel::Result<()> {
    laravel::storage::fake("setting")?;
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "logo@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    let respons = app
        .post("/api/web-settings/update")
        .acting_as(&pengguna)
        .attach("profile_image", Attachment::fake_image("logo.png", 120, 120))
        .form([
            ("nama", "Klinik Logo"),
            ("alamat", "Jl. Logo No. 1"),
            ("kode_klinik", "L01"),
        ])
        .await;

    respons.assert_ok();
    let nama = respons
        .json()
        .pointer("/data/profile_image")
        .and_then(|nilai| nilai.as_str().map(str::to_owned))
        .expect("nama berkas tercatat di respons");

    app.get(format!("/setting/{nama}").as_str()).await.assert_ok();

    let tercatat: Option<String> = laravel::db::query!("SELECT profile_image FROM web_settings")
        .scalar()
        .await?;
    assert_eq!(tercatat.as_deref(), Some(nama.as_str()));
    Ok(())
}

/// Mengunggah ulang mengganti logo: berkas lama dihapus, namanya diperbarui.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pengaturan_gambar_profil_diganti(app: Application) -> laravel::Result<()> {
    laravel::storage::fake("setting")?;
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "logo-ganti@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");
    let isi = [
        ("nama", "Klinik Ganti"),
        ("alamat", "Jl. Ganti No. 1"),
        ("kode_klinik", "G01"),
    ];

    let pertama = app
        .post("/api/web-settings/update")
        .acting_as(&pengguna)
        .attach("profile_image", Attachment::fake_image("pertama.png", 80, 80))
        .form(isi)
        .await;
    let lama = pertama
        .json()
        .pointer("/data/profile_image")
        .and_then(|nilai| nilai.as_str().map(str::to_owned))
        .expect("logo pertama");

    let kedua = app
        .post("/api/web-settings/update")
        .acting_as(&pengguna)
        .attach("profile_image", Attachment::fake_image("kedua.png", 90, 90))
        .form(isi)
        .await;
    let baru = kedua
        .json()
        .pointer("/data/profile_image")
        .and_then(|nilai| nilai.as_str().map(str::to_owned))
        .expect("logo kedua");

    assert_ne!(lama, baru);
    app.get(format!("/setting/{baru}").as_str()).await.assert_ok();
    app.get(format!("/setting/{lama}").as_str()).await.assert_not_found();
    Ok(())
}

/// Berkas yang bukan gambar ditolak validasi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pengaturan_gambar_profil_bukan_gambar(app: Application) -> laravel::Result<()> {
    laravel::storage::fake("setting")?;
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "logo-tolak@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/api/web-settings/update")
        .acting_as(&pengguna)
        .attach("profile_image", Attachment::fake("catatan.pdf", 10))
        .form([
            ("nama", "Klinik Tertolak"),
            ("alamat", "Jl. Tertolak No. 1"),
            ("kode_klinik", "T01"),
        ])
        .await
        .assert_invalid(&["profile_image"]);

    Ok(())
}

/// Pengguna tanpa izin ditolak 403 sebelum berkas dibaca.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pengaturan_gambar_profil_tanpa_izin(app: Application) -> laravel::Result<()> {
    laravel::storage::fake("setting")?;
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Radiografer", "logo-tolak-izin@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/api/web-settings/update")
        .acting_as(&pengguna)
        .attach("profile_image", Attachment::fake_image("logo.png", 60, 60))
        .form([
            ("nama", "Klinik Terlarang"),
            ("alamat", "Jl. Terlarang No. 1"),
            ("kode_klinik", "X01"),
        ])
        .await
        .assert_forbidden();

    Ok(())
}

/// Menyimpan identitas tanpa mengunggah logo tidak mengubah gambar yang tercatat.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pengaturan_gambar_profil_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    laravel::storage::fake("setting")?;
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "logo-hening@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    for _ in 0..2 {
        app.post("/api/web-settings/update")
            .acting_as(&pengguna)
            .form([
                ("nama", "Klinik Hening"),
                ("alamat", "Jl. Hening No. 1"),
                ("kode_klinik", "H01"),
            ])
            .await
            .assert_ok()
            .assert_json(json!({ "data": { "profile_image": null } }));
    }

    Ok(())
}
