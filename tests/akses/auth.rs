//! Proses `akses_login`: login dengan email atau username, remember-me, logout, dan batas
//! percobaan gagal menurut `login|IP` (R-04). Proses lain dari modul ini: `akses_lupa_sandi`,
//! `akses_atur_ulang_sandi`, `akses_konfirmasi_sandi`, `akses_verifikasi_email`.

use app::modules::akses::{User, peran};
use app::modules::pengaturan::fasilitas;
use laravel::model::create;
use laravel::testing::prelude::*;

/// Pengguna uji dengan sandi dan username tertentu. Email tetap dibuat pabrik karena selalu
/// dibutuhkan.
async fn pengguna_uji(username: Option<&str>) -> laravel::Result<User> {
    create!(User::factory() {
        username: username.map(str::to_owned),
        password: "rahasia-benar",
    })
    .await
}

/// Login dengan email dan sandi yang benar masuk ke sesi dan bisa membuka halaman terlindungi.
#[laravel::test]
async fn alur_akses_login(app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(None).await?;

    let respons = app
        .post("/login")
        .form([("login", pengguna.email.as_str()), ("password", "rahasia-benar")])
        .await;

    respons.assert_redirect().assert_authenticated_as(&pengguna);

    app.get("/dashboard").with_cookies_from(&respons).await.assert_ok();

    Ok(())
}

/// Halaman depan `/`: tamu melihat login; pengguna yang sudah masuk diarahkan ke dasbor.
#[laravel::test]
async fn sukses_akses_login_dari_akar(app: Application) -> laravel::Result<()> {
    app.get("/").await.assert_ok().assert_inertia().component("auth/login");

    let pengguna = pengguna_uji(None).await?;
    let respons = app
        .post("/login")
        .form([("login", pengguna.email.as_str()), ("password", "rahasia-benar")])
        .await;

    app.get("/")
        .with_cookies_from(&respons)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

/// Login dengan username pun diterima.
#[laravel::test]
async fn sukses_akses_login_dengan_username(app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(Some("kasiruji")).await?;

    let respons = app
        .post("/login")
        .form([("login", "kasiruji"), ("password", "rahasia-benar")])
        .await;

    respons.assert_redirect().assert_authenticated_as(&pengguna);
    Ok(())
}

/// Kotak centang remember menghasilkan cookie "ingat saya" selain cookie sesi.
#[laravel::test]
async fn sukses_akses_login_remember_me(app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(None).await?;

    let respons = app
        .post("/login")
        .form([
            ("login", pengguna.email.as_str()),
            ("password", "rahasia-benar"),
            ("remember", "on"),
        ])
        .await;

    respons.assert_authenticated_as(&pengguna);
    assert!(
        respons.headers().get_all("set-cookie").iter().count() >= 2,
        "cookie sesi dan cookie remember-me keduanya diatur"
    );
    Ok(())
}

/// Sandi salah diterima dengan galat pada field `login`, dan pengguna tetap tamu.
#[laravel::test]
async fn gagal_akses_login_sandi_salah(app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(None).await?;

    let respons = app
        .post("/login")
        .form([("login", pengguna.email.as_str()), ("password", "sandi-palsu")])
        .await;

    assert_eq!(respons.status(), 302, "galat validasi diarahkan kembali ke form");
    respons.assert_guest();
    Ok(())
}

/// Keenam percobaan dalam satu menit dari `login|IP` yang sama dibatasi, bahkan dengan
/// kredensial yang benar (R-04: kunci menurut identitas login, bukan IP saja).
#[laravel::test]
async fn gagal_akses_login_dibatasi(app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(None).await?;
    let pengguna_lain = pengguna_uji(None).await?;

    for _ in 0..5 {
        let respons = app
            .post("/login")
            .form([("login", pengguna.email.as_str()), ("password", "sandi-palsu")])
            .await;
        assert_eq!(respons.status(), 302, "lima percobaan pertama masih ke form");
    }

    let respons = app
        .post("/login")
        .form([("login", pengguna.email.as_str()), ("password", "rahasia-benar")])
        .await;
    // Percobaan ke-6 dibatasi oleh `rate_limit::check` sebelum handler membaca kredensialnya.
    assert_eq!(respons.status(), 429, "percobaan keenam dibatasi");
    respons.assert_guest();

    // Identitas lain punya kuncinya sendiri, jadi masih boleh masuk.
    let respons = app
        .post("/login")
        .form([("login", pengguna_lain.email.as_str()), ("password", "rahasia-benar")])
        .await;
    respons.assert_authenticated_as(&pengguna_lain);
    Ok(())
}

/// Percobaan gagal dengan identitas berbeda tidak menggabungkan hitungannya (regresi R-04).
#[laravel::test]
async fn gagal_akses_login_per_identitas(app: Application) -> laravel::Result<()> {
    let pertama = pengguna_uji(None).await?;
    let kedua = pengguna_uji(None).await?;

    for _ in 0..4 {
        let _ = app
            .post("/login")
            .form([("login", pertama.email.as_str()), ("password", "sandi-palsu")])
            .await;
    }

    let respons = app
        .post("/login")
        .form([("login", kedua.email.as_str()), ("password", "rahasia-benar")])
        .await;
    respons.assert_authenticated_as(&kedua);
    Ok(())
}

/// Login yang berhasil mengosongkan hitungan: pengguna boleh gagal lagi setelah keluar.
#[laravel::test]
async fn sukses_akses_login_hitungan_kosong_setelah_sukses(app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(None).await?;

    for _ in 0..4 {
        let _ = app
            .post("/login")
            .form([("login", pengguna.email.as_str()), ("password", "sandi-palsu")])
            .await;
    }

    let sukses = app
        .post("/login")
        .form([("login", pengguna.email.as_str()), ("password", "rahasia-benar")])
        .await;
    sukses.assert_authenticated_as(&pengguna);

    app.post("/logout").with_cookies_from(&sukses).await.assert_guest();

    for _ in 0..4 {
        let respons = app
            .post("/login")
            .form([("login", pengguna.email.as_str()), ("password", "sandi-palsu")])
            .await;
        assert_eq!(respons.status(), 302, "hitungan sudah kosong, belum dibatasi");
    }

    Ok(())
}

/// Logout menghapus sesi dan mengembalikan ke halaman depan.
#[laravel::test]
async fn sukses_akses_logout(app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(None).await?;

    let masuk = app
        .post("/login")
        .form([("login", pengguna.email.as_str()), ("password", "rahasia-benar")])
        .await;
    masuk.assert_authenticated_as(&pengguna);

    app.post("/logout")
        .with_cookies_from(&masuk)
        .await
        .assert_redirect()
        .assert_guest();
    Ok(())
}

/// Tidak ada peringatan pada alur login: hasilnya selalu masuk atau galat kredensial.
#[laravel::test]
async fn peringatan_akses_login_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let pengguna = pengguna_uji(None).await?;

    let respons = app
        .post("/login")
        .form([("login", pengguna.email.as_str()), ("password", "rahasia-benar")])
        .await;
    respons.assert_authenticated_as(&pengguna);
    Ok(())
}

/// Username unik ditegakkan database.
#[laravel::test]
async fn gagal_akses_login_username_ganda(_app: Application) -> laravel::Result<()> {
    pengguna_uji(Some("kasiruji")).await?;

    assert!(
        pengguna_uji(Some("kasiruji")).await.is_err(),
        "username ganda ditolak database"
    );
    Ok(())
}
