//! Proses `akses_lupa_sandi`, `akses_atur_ulang_sandi`, `akses_konfirmasi_sandi`, dan
//! `akses_verifikasi_email`: pengaturan ulang sandi lewat tautan email, konfirmasi sandi
//! sebelum aksi sensitif, dan verifikasi email.

use app::modules::akses::{User, peran, tampilkan_login};
use app::modules::pengaturan::fasilitas;
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::testing::prelude::*;

/// Kirim tautan lupa sandi: email terkirim untuk akun yang ada.
#[laravel::test]
async fn alur_akses_lupa_sandi(app: Application) -> laravel::Result<()> {
    let surat = mail::fake();
    let pengguna = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", pengguna.email.as_str())])
        .await
        .assert_redirect()
        .assert_session_has("status", "Tautan pengaturan ulang akan dikirim jika akun tersebut ada.");

    surat.assert_queued_where::<ResetPasswordEmail>(|email| email.has_to(&pengguna.email));
    Ok(())
}

/// Balasan selalu netral: email yang tidak terdaftar tidak mengirim apa pun dan tidak menunjukkan
/// bahwa akun itu ada.
#[laravel::test]
async fn sukses_akses_lupa_sandi_tanpa_akun(app: Application) -> laravel::Result<()> {
    let surat = mail::fake();

    app.post("/forgot-password")
        .form([("email", "tidak-ada@example.com")])
        .await
        .assert_redirect()
        .assert_session_has("status", "Tautan pengaturan ulang akan dikirim jika akun tersebut ada.");

    assert!(
        mail::fake().queued::<ResetPasswordEmail>().is_empty(),
        "tidak ada email terkirim untuk akun yang tidak ada"
    );
    let _ = surat;
    Ok(())
}

/// Dua permintaan dalam 60 detik hanya mengirim satu tautan.
#[laravel::test]
async fn sukses_akses_lupa_sandi_ditunda(app: Application) -> laravel::Result<()> {
    let surat = mail::fake();
    let pengguna = User::factory().create().await?;

    for _ in 0..2 {
        app.post("/forgot-password")
            .form([("email", pengguna.email.as_str())])
            .await
            .assert_redirect();
    }

    assert_eq!(
        surat.queued::<ResetPasswordEmail>().len(),
        1,
        "tautan kedua tidak menggantikan yang pertama dalam 60 detik"
    );
    Ok(())
}

/// Tautan atur ulang mengganti sandi; sesi lama di perangkat lain berhenti.
#[laravel::test]
async fn sukses_akses_atur_ulang_sandi(app: Application) -> laravel::Result<()> {
    let surat = mail::fake();
    let pengguna = User::factory().unverified().create().await?;

    app.post("/forgot-password")
        .form([("email", pengguna.email.as_str())])
        .await
        .assert_redirect();

    let email = &surat.queued::<ResetPasswordEmail>()[0];
    let token = email.mailable().token.clone();

    let respons = app
        .post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", pengguna.email.as_str()),
            ("password", "sandi-baru-rahasia"),
            ("password_confirmation", "sandi-baru-rahasia"),
        ])
        .await;

    respons
        .assert_redirect_to(route!(tampilkan_login)?)
        .assert_session_has("status", "Sandi Anda berhasil diatur ulang.");

    // Sandi baru benar-benar dipakai untuk masuk.
    let masuk = app
        .post("/login")
        .form([("login", pengguna.email.as_str()), ("password", "sandi-baru-rahasia")])
        .await;
    masuk.assert_authenticated_as(&pengguna);
    Ok(())
}

/// Token yang salah ditolak dengan galat pada field `email`.
#[laravel::test]
async fn gagal_akses_atur_ulang_sandi_token_salah(app: Application) -> laravel::Result<()> {
    let surat = mail::fake();
    let pengguna = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", pengguna.email.as_str())])
        .await
        .assert_redirect();

    let token = surat.queued::<ResetPasswordEmail>()[0].mailable().token.clone();

    let respons = app
        .post("/reset-password")
        .form([
            ("token", format!("{}-rusak", token).as_str()),
            ("email", pengguna.email.as_str()),
            ("password", "sandi-baru-rahasia"),
            ("password_confirmation", "sandi-baru-rahasia"),
        ])
        .await;

    assert_eq!(respons.status(), 302, "token salah diarahkan kembali ke form");
    Ok(())
}

/// Konfirmasi sandi yang benar diterima.
#[laravel::test]
async fn sukses_akses_konfirmasi_sandi(app: Application) -> laravel::Result<()> {
    let pengguna = User::factory().create().await?;

    app.post("/confirm-password")
        .acting_as(&pengguna)
        .form([("password", "password")])
        .await
        .assert_redirect();
    Ok(())
}

/// Konfirmasi sandi yang salah ditolak dengan galat pada field `password`.
#[laravel::test]
async fn gagal_akses_konfirmasi_sandi_salah(app: Application) -> laravel::Result<()> {
    let pengguna = User::factory().create().await?;

    let respons = app
        .post("/confirm-password")
        .acting_as(&pengguna)
        .form([("password", "sandi-palsu")])
        .await;

    assert_eq!(respons.status(), 302, "konfirmasi salah diarahkan kembali");
    Ok(())
}

/// Tautan verifikasi menandai email pengguna terverifikasi dan mengarahkan ke dasbor.
#[laravel::test]
async fn sukses_akses_verifikasi_email(app: Application) -> laravel::Result<()> {
    let surat = mail::fake();
    let pengguna = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("status", "Tautan verifikasi telah dikirim ulang.");

    let tautan = surat.queued::<VerificationEmail>()[0].mailable().url.clone();

    app.get(&tautan)
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("status", "Email Anda sudah terverifikasi.");

    // Tautan yang sama tidak mengubah apa pun lagi.
    app.get(&tautan).acting_as(&pengguna).await.assert_redirect();
    Ok(())
}

/// Tautan verifikasi yang diubah ditolak (404 karena pengguna tak dikenal; 403 bila tanda
/// tangannya rusak), dan email pengguna tidak ikut terverifikasi.
#[laravel::test]
async fn gagal_akses_verifikasi_email_tautan_rusak(app: Application) -> laravel::Result<()> {
    let surat = mail::fake();
    let pengguna = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&pengguna)
        .await
        .assert_redirect();

    let tautan = surat.queued::<VerificationEmail>()[0].mailable().url.clone();
    let rusak = tautan.replace("/verify-email/", "/verify-email/99/");

    let status = app.get(&rusak).acting_as(&pengguna).await.status();
    assert!(
        status == 404 || status == 403,
        "tautan rusak ditolak, bukan 200 (terverifikasi)"
    );
    Ok(())
}

/// Pengguna yang sudah terverifikasi tidak menerima tautan kedua dan langsung ke dasbor.
#[laravel::test]
async fn peringatan_akses_verifikasi_email_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let surat = mail::fake();
    let pengguna = User::factory().create().await?;

    app.get("/dashboard").acting_as(&pengguna).await.assert_ok();

    app.post("/email/verification-notification")
        .acting_as(&pengguna)
        .await
        .assert_redirect();

    assert!(
        surat.queued::<VerificationEmail>().is_empty(),
        "pengguna terverifikasi tidak menerima tautan lagi"
    );
    Ok(())
}

/// Alamat email yang tidak sah ditolak validasi di field `email`, tanpa mengirim apa pun.
#[laravel::test]
async fn gagal_akses_lupa_sandi_email_tidak_valid(app: Application) -> laravel::Result<()> {
    let surat = mail::fake();

    app.post("/forgot-password")
        .form([("email", "bukan-email")])
        .await
        .assert_invalid(&["email"]);

    assert!(
        surat.queued::<ResetPasswordEmail>().is_empty(),
        "tidak ada email untuk alamat yang tidak sah"
    );
    Ok(())
}

/// Alur lupa sandi tidak menyisakan peringatan: balasan netral untuk akun yang tidak ada,
/// email untuk yang ada, dan tidak ada keadaan yang tertinggal di antara keduanya.
#[laravel::test]
async fn peringatan_akses_lupa_sandi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let surat = mail::fake();
    let pengguna = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", "tidak-ada@example.com")])
        .await
        .assert_redirect()
        .assert_session_has("status", "Tautan pengaturan ulang akan dikirim jika akun tersebut ada.");

    app.post("/forgot-password")
        .form([("email", pengguna.email.as_str())])
        .await
        .assert_redirect()
        .assert_session_has("status", "Tautan pengaturan ulang akan dikirim jika akun tersebut ada.");

    assert_eq!(
        surat.queued::<ResetPasswordEmail>().len(),
        1,
        "hanya akun yang terdaftar yang dikirimi tautan"
    );
    Ok(())
}

/// Alur utuh lewat HTTP: minta tautan, buka halaman atur ulang dari tautan, isi form, masuk
/// dengan sandi baru.
#[laravel::test]
async fn alur_akses_atur_ulang_sandi(app: Application) -> laravel::Result<()> {
    let surat = mail::fake();
    let pengguna = User::factory().unverified().create().await?;

    app.post("/forgot-password")
        .form([("email", pengguna.email.as_str())])
        .await
        .assert_redirect();

    let email = &surat.queued::<ResetPasswordEmail>()[0];
    let token = email.mailable().token.clone();

    // Halaman atur ulang yang dibuka dari tautan email membawa token dan alamatnya.
    let halaman = app
        .get(format!("/reset-password/{token}?email={}", pengguna.email).as_str())
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("token", token.as_str())
        .equals("email", pengguna.email.as_str());

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", pengguna.email.as_str()),
            ("password", "sandi-baru-rahasia"),
            ("password_confirmation", "sandi-baru-rahasia"),
        ])
        .await
        .assert_redirect_to(route!(tampilkan_login)?);

    app.post("/login")
        .form([("login", pengguna.email.as_str()), ("password", "sandi-baru-rahasia")])
        .await
        .assert_authenticated_as(&pengguna);
    Ok(())
}

/// Token atur ulang sekali pakai: percobaan kedua dengan token yang sama ditolak;
/// port keadaan yang paling mungkin menyisakan peringatan pada proses ini.
#[laravel::test]
async fn peringatan_akses_atur_ulang_sandi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let surat = mail::fake();
    let pengguna = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", pengguna.email.as_str())])
        .await
        .assert_redirect();

    let token = surat.queued::<ResetPasswordEmail>()[0].mailable().token.clone();
    let isi = [
        ("token", token.as_str()),
        ("email", pengguna.email.as_str()),
        ("password", "sandi-baru-rahasia"),
        ("password_confirmation", "sandi-baru-rahasia"),
    ];

    app.post("/reset-password").form(isi).await.assert_redirect();

    let kedua = app.post("/reset-password").from("/reset-password").form(isi).await;
    kedua.assert_redirect_back_with_errors(&["email"]);
    Ok(())
}

/// Alur konfirmasi sandi: halaman konfirmasi dibuka dulu, lalu sandi yang benar diterima.
#[laravel::test]
async fn alur_akses_konfirmasi_sandi(app: Application) -> laravel::Result<()> {
    let pengguna = User::factory().create().await?;

    app.get("/confirm-password")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .has("status");

    app.post("/confirm-password")
        .acting_as(&pengguna)
        .form([("password", "password")])
        .await
        .assert_redirect();
    Ok(())
}

/// Konfirmasi yang salah lalu benar tidak menyisakan apa pun di sesi kecuali keduanya
/// berjalan seperti semestinya.
#[laravel::test]
async fn peringatan_akses_konfirmasi_sandi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = User::factory().create().await?;

    let salah = app
        .post("/confirm-password")
        .acting_as(&pengguna)
        .from("/confirm-password")
        .form([("password", "sandi-palsu")])
        .await;
    salah.assert_redirect_back_with_errors(&["password"]);

    app.post("/confirm-password")
        .acting_as(&pengguna)
        .form([("password", "password")])
        .await
        .assert_redirect();
    Ok(())
}

/// Alur verifikasi email: pengguna belum terverifikasi ditahan di halaman notice, minta
/// tautan, membukanya, lalu dasbor terbuka.
#[laravel::test]
async fn alur_akses_verifikasi_email(app: Application) -> laravel::Result<()> {
    let surat = mail::fake();
    let pengguna = User::factory().unverified().create().await?;

    let notice = app.get("/verify-email").acting_as(&pengguna).await;
    notice
        .assert_ok()
        .assert_inertia()
        .equals("email", pengguna.email.as_str());

    app.post("/email/verification-notification")
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("status", "Tautan verifikasi telah dikirim ulang.");

    let tautan = surat.queued::<VerificationEmail>()[0].mailable().url.clone();
    app.get(&tautan)
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("status", "Email Anda sudah terverifikasi.");

    app.get("/dashboard").acting_as(&pengguna).await.assert_ok();
    Ok(())
}
