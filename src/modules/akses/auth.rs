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
use laravel::validation::{ValidRequest, invalid};

use super::User;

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

        let bahasa = crate::adaptor::bahasa::dari_request(&request);
        invalid!(login => bahasa.pilih(
            "Kredensial ini tidak cocok dengan catatan kami.",
            "These credentials do not match our records."
        ));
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
    form: ValidRequest<EmailAturUlang>,
) -> laravel::Result<Redirect> {
    let (form, request) = form.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with(
        "status",
        bahasa.pilih(
            "Tautan pengaturan ulang akan dikirim jika akun tersebut ada.",
            "A password reset link will be sent if that account exists.",
        ),
    ))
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
    form: ValidRequest<AturUlangSandi>,
) -> laravel::Result<Redirect> {
    let (form, request) = form.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(tampilkan_login).with(
        "status",
        bahasa.pilih("Sandi Anda berhasil diatur ulang.", "Your password has been reset."),
    ))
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
    form: ValidRequest<SandiKonfirmasi>,
) -> laravel::Result<Redirect> {
    let (form, request) = form.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    if !auth.check_password(&form.password).await? {
        invalid!(password => bahasa.pilih("Sandi yang diberikan salah.", "The provided password is incorrect."));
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
    request: Request,
) -> laravel::Result<Redirect> {
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    if pengguna.0.has_verified_email() {
        return Ok(redirect!(show));
    }

    verification.send_link(&pengguna).await?;

    Ok(Redirect::back().with(
        "status",
        bahasa.pilih("Tautan verifikasi telah dikirim ulang.", "Verification link sent."),
    ))
}

/// Terima tautan verifikasi yang diklik: tandai email terverifikasi dan lanjut ke halaman
/// yang dimaksud.
#[laravel::auth::page(verify_email)]
pub async fn verifikasi(verification: EmailVerification<User>, request: Request) -> laravel::Result<Redirect> {
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    verification.verify().await?;

    Ok(Redirect::intended(show, ()).with(
        "status",
        bahasa.pilih("Email Anda sudah terverifikasi.", "Your email has been verified."),
    ))
}

/// Halaman dasbor setelah login; penanda `home` sampai halaman dasbor sungguhan ada.
#[laravel::auth::page(home)]
pub async fn show(_pengguna: Authenticated<User>) -> Page {
    inertia::render("dashboard", props! {})
}

/// Halaman profil pengguna yang sedang masuk; datanya dari akun dan izinnya sendiri.
pub async fn profil(pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let izin = super::izin_pengguna(pengguna.0.id).await?;
    let mut kategori = std::collections::BTreeSet::new();
    for izin_item in izin.daftar() {
        kategori.insert(izin_item.split('.').next().unwrap_or(izin_item));
    }

    Ok(inertia::render(
        "profile",
        props! {
            name => &pengguna.0.name,
            email => &pengguna.0.email,
            username => pengguna.0.username.clone(),
            roles => izin.peran().to_vec(),
            jumlahIzin => izin.daftar().count(),
            jumlahKategori => kategori.len(),
            emailTerverifikasi => pengguna.0.email_verified_at.is_some(),
            bergabung => pengguna.0.created_at.to_string(),
        },
    ))
}

/// Halaman depan `/`: tamu langsung melihat halaman login; yang sudah masuk diarahkan ke dasbor.
pub async fn beranda(auth: Auth<User>, session: Session) -> laravel::Result<Response> {
    if auth.user().await?.is_some() {
        return Ok(redirect!(show).into_response());
    }

    let status: Option<String> = session.get("status");

    Ok(inertia::render("auth/login", props! { status, canResetPassword => true }).into_response())
}

/// Halaman notifikasi pengguna; datanya menyusul dari sistem notifikasi backend.
pub async fn notifikasi(_pengguna: Authenticated<User>) -> Page {
    inertia::render("notifications", props! {})
}

/// Masukan perubahan profil sendiri pada halaman pengaturan akun.
#[laravel::input]
#[validate(anyone)]
pub struct ProfilMasukan {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email)]
    pub email: String,
    #[validate(max_length(255))]
    pub username: Option<String>,
}

/// Simpan nama, email, dan nama pengguna sendiri; bentrok unik ditolak pada fieldnya.
pub async fn perbarui_profil(
    mut pengguna: Authenticated<User>,
    form: ValidRequest<ProfilMasukan>,
) -> laravel::Result<Redirect> {
    let (form, request) = form.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    let email_ganda = User::query()
        .filter(User::email.eq(&form.email))
        .filter(User::id.ne(pengguna.0.id))
        .first()
        .await?
        .is_some();
    if email_ganda {
        invalid!(email => bahasa.pilih("Email sudah dipakai akun lain.", "This email is already used by another account."));
    }

    if let Some(username) = &form.username
        && !username.is_empty()
    {
        let nama_ganda = User::query()
            .filter(User::username.eq(username))
            .filter(User::id.ne(pengguna.0.id))
            .first()
            .await?
            .is_some();
        if nama_ganda {
            invalid!(username => bahasa.pilih("Nama pengguna sudah dipakai akun lain.", "This username is already used by another account."));
        }
    }

    pengguna
        .0
        .update_values(laravel::db::values! {
            name: form.name.clone(),
            email: form.email.clone(),
            username: form.username.clone().filter(|u| !u.is_empty()),
        })
        .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih("Profil berhasil diperbarui.", "Profile updated successfully."),
    ))
}

/// Halaman pengaturan akun: profil, preferensi, tampilan.
pub async fn pengaturan_akun(pengguna: Authenticated<User>) -> Page {
    inertia::render(
        "settings",
        props! {
            name => &pengguna.0.name,
            email => &pengguna.0.email,
            username => pengguna.0.username.clone(),
        },
    )
}

/// Rute autentikasi modul `akses`, dengan nama dan path yang sama seperti aplikasi lama.
pub fn routes(route: &mut Router) {
    route.get("/", beranda);
    route.get("/notifikasi", notifikasi);

    // Halaman dasbor sementara, tujuan `Redirect::intended` dan penanda `home`.
    route.get("/dashboard", show);
    route.get("/profil", profil);
    route.get("/pengaturan-akun", pengaturan_akun);
    route.post("/profil", perbarui_profil);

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
