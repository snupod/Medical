//! Autentikasi: halaman dan aksi login, logout, lupa dan atur ulang sandi, konfirmasi sandi,
//! serta verifikasi email. Kontraknya mengikuti aplikasi lama:
//!
//! - Form login memakai satu field `login` yang boleh berisi email atau username, `password`,
//!   dan kotak centang `remember`; galat kredensial diletakkan pada field `login`.
//! - Pengaturan ulang sandi: halaman lupa (`forgot-password`), kirim tautan, halaman atur ulang
//!   (`reset-password/{token}` dengan `email` pada query), dan simpan sandi baru.
//! - Konfirmasi sandi: halaman dan aksi `confirm-password`.
//! - Verifikasi email: halaman pemberitahuan, kirim ulang tautan (dibatasi 6 per menit), dan
//!   tautan bertanda tangan `verify-email/{id}/{hash}` (dibatasi 6 per menit).

use laravel::auth::{Auth, Authenticate, EmailVerification, MustVerifyEmail, Passwords, RedirectIfAuthenticated};
use laravel::hash::Password;
use laravel::http::middleware::Throttle;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::routing::{Params, Router};
use laravel::validation::{Valid, ValidRequest, invalid};

use super::User;

/// Pesan kredensial salah, sama seperti `auth.failed` aplikasi lama.
const KREDENSIAL_SALAH: &str = "These credentials do not match our records.";

/// Pesan sandi konfirmasi salah, sama seperti `auth.password` aplikasi lama.
const SANDI_KONFIRMASI_SALAH: &str = "The provided password is incorrect.";

/// Batas percobaan gagal login per menit.
const BATAS_LOGIN: u32 = 5;

/// Batas kirim ulang tautan verifikasi dan konfirmasi sandi per menit.
const BATAS_VERIFIKASI: u32 = 6;

/// Satu percobaan login: field `login` menggantikan email atau username, seperti aplikasi lama.
#[laravel::input]
#[validate(anyone)]
pub struct Masuk {
    #[validate(required)]
    login: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

/// Halaman login. Prop `status` dan `canResetPassword` dibaca halaman frontend lama.
#[laravel::auth::page(login)]
pub async fn tampilkan_login(session: Session) -> Page {
    let status: Option<String> = session.get("status");

    inertia::render("auth/login", props! { status, canResetPassword => true })
}

/// Terima percobaan login: cari pengguna menurut email atau username, batasi percobaan gagal
/// menurut `login|IP` (revisi R-04), lalu masukkan ke sesi dan arahkan ke halaman yang dimaksud.
pub async fn login(auth: Auth<User>, masuk: ValidRequest<Masuk>) -> laravel::Result<Redirect> {
    let (form, request) = masuk.into_parts();

    let kunci = format!("login:{}|{}", form.login.to_lowercase(), request.ip());
    let batas = Limit::per_minute(BATAS_LOGIN);

    rate_limit::check(&kunci, batas).await??;

    let pengguna = auth.validate(&form.login, &form.password).await?;

    let Some(pengguna) = pengguna else {
        rate_limit::hit(&kunci, batas).await?;

        invalid!(login => KREDENSIAL_SALAH);
    };

    auth.login(&pengguna).remember(form.remember).await?;

    rate_limit::clear(&kunci).await?;

    Ok(Redirect::intended(show, ()))
}

/// Keluar dari sesi: hapus sesi, regenerasi identitas sesi, batalkan "ingat saya", lalu
/// kembalikan ke halaman depan.
pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}

/// Alamat email untuk formulir lupa sandi.
#[laravel::input]
#[validate(anyone)]
pub struct EmailAturUlang {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

/// Halaman lupa sandi. Prop `status` dibaca halaman frontend lama.
pub async fn tampilkan_lupa_sandi(session: Session) -> Page {
    let status: Option<String> = session.get("status");

    inertia::render("auth/forgot-password", props! { status })
}

/// Kirim tautan atur ulang sandi. Hasilnya netral, meskipun email tidak terdaftar.
pub async fn kirim_tautan_sandi(
    passwords: Passwords<User>,
    Valid(form): Valid<EmailAturUlang>,
) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with("status", "Tautan pengaturan ulang akan dikirim jika akun tersebut ada."))
}

/// Isi query halaman atur ulang sandi: alamat email dari tautan.
#[laravel::query]
pub struct TautanAturUlang {
    #[default]
    email: String,
}

/// Halaman atur ulang sandi: token dari path, email dari query, sesuai tautan yang dikirim.
#[laravel::auth::page(reset_password)]
pub async fn tampilkan_atur_ulang(Params(token): Params<String>, Query(tautan): Query<TautanAturUlang>) -> Page {
    inertia::render("auth/reset-password", props! { token, "email" => &tautan.email })
}

/// Isi formulir atur ulang sandi.
#[laravel::input]
#[validate(anyone)]
pub struct AturUlangSandi {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Simpan sandi baru dari tautan atur ulang.
pub async fn atur_ulang_sandi(
    passwords: Passwords<User>,
    Valid(form): Valid<AturUlangSandi>,
) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(tampilkan_login).with("status", "Your password has been reset."))
}

/// Halaman konfirmasi sandi untuk aksi yang sensitif.
pub async fn tampilkan_konfirmasi() -> Page {
    inertia::render("auth/confirm-password", props! {})
}

/// Sandi untuk dikonfirmasi.
#[laravel::input]
#[validate(authenticated)]
pub struct SandiKonfirmasi {
    #[validate(required, current_password)]
    password: Password,
}

/// Catat bahwa sandi sudah dikonfirmasi pada sesi ini. `Authenticated` menjamin pengunjungnya
/// berpengguna; kuncinya diperiksa terhadap pengguna di sesi lewat guard.
pub async fn konfirmasi_sandi(
    _pengguna: Authenticated<User>,
    auth: Auth<User>,
    Valid(form): Valid<SandiKonfirmasi>,
) -> laravel::Result<Redirect> {
    if !auth.check_password(&form.password).await? {
        invalid!(password => SANDI_KONFIRMASI_SALAH);
    }

    Ok(Redirect::intended(show, ()))
}

/// Halaman pemberitahuan verifikasi email.
#[laravel::auth::page(verification_notice)]
pub async fn tampilkan_verifikasi(pengguna: Authenticated<User>) -> Response {
    if pengguna.0.has_verified_email() {
        return Redirect::intended(show, ()).into_response();
    }

    inertia::render("auth/verify-email", props! { "email" => &pengguna.0.email }).into_response()
}

/// Kirim ulang tautan verifikasi, kecuali pengguna sudah terverifikasi.
pub async fn kirim_ulang_verifikasi(
    pengguna: Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    if pengguna.0.has_verified_email() {
        return Ok(redirect!(show));
    }

    verification.send_link(&pengguna).await?;

    Ok(Redirect::back().with("status", "verification-link-sent"))
}

/// Terima tautan verifikasi yang diklik: tandai email terverifikasi dan lanjut ke halaman
/// yang dimaksud.
#[laravel::auth::page(verify_email)]
pub async fn verifikasi(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(Redirect::intended(show, ()).with("status", "Email Anda sudah terverifikasi."))
}

/// Halaman dasbor setelah login; penanda `home` sampai halaman dasbor sungguhan ada.
#[laravel::auth::page(home)]
pub async fn show(_pengguna: Authenticated<User>) -> Page {
    inertia::render("dashboard", props! {})
}

/// Rute autentikasi modul `akses`, dengan nama dan path yang sama seperti aplikasi lama.
pub fn routes(route: &mut Router) {
    // Halaman dasbor sementara, tujuan `Redirect::intended` dan penanda `home`.
    route.get("/dashboard", show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", tampilkan_login);
        route.post("/login", login);
        route.get("/forgot-password", tampilkan_lupa_sandi);
        route.post("/forgot-password", kirim_tautan_sandi);
        route.get("/reset-password/{token}", tampilkan_atur_ulang);
        route.post("/reset-password", atur_ulang_sandi);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/verify-email", tampilkan_verifikasi);
        route
            .post("/email/verification-notification", kirim_ulang_verifikasi)
            .middleware(Throttle::per_minute(BATAS_VERIFIKASI));
        route
            .get("/verify-email/{id}/{hash}", verifikasi)
            .middleware(Throttle::per_minute(BATAS_VERIFIKASI));
        route.get("/confirm-password", tampilkan_konfirmasi);
        route
            .post("/confirm-password", konfirmasi_sandi)
            .middleware(Throttle::per_minute(BATAS_VERIFIKASI));
        route.post("/logout", logout);
    });
}
