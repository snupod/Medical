//! Test proses `akses_csrf`: permintaan yang mengubah keadaan dari luar situs wajib membawa
//! token CSRF, termasuk endpoint `/api` yang diautentikasi dengan sesi (R-03).

use app::modules::akses::User;
use laravel::model::create;
use laravel::testing::{TestResponse, prelude::*};

/// Rute uji: endpoint `/api` untuk SPA yang diautentikasi dengan sesi.
mod rute_uji {
    use app::modules::akses::User;
    use laravel::prelude::*;

    pub fn routes(route: &mut Router) {
        route.post("/api/uji/simpan", |pengguna: Authenticated<User>| async move {
            format!("tersimpan-{}", pengguna.id)
        });
    }
}

fn aplikasi_uji() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(rute_uji::routes);
        })
        .create()
}

async fn buat_pengguna() -> laravel::Result<User> {
    create!(User {
        name: "Pegawai Uji",
        email: "csrf@example.com",
        password: "rahasia-benar",
    })
    .await
}

/// Decode nilai cookie yang dibungkus persen (`%2B` dst.), seperti yang dilakukan axios
/// sebelum mengirimnya sebagai header `X-XSRF-TOKEN`.
fn decode_persen(nilai: &str) -> String {
    let byte = nilai.as_bytes();
    let mut hasil = Vec::with_capacity(byte.len());
    let mut i = 0;
    while i < byte.len() {
        let pasangan = (byte[i] == b'%' && i + 3 <= byte.len())
            .then(|| std::str::from_utf8(&byte[i + 1..i + 3]).ok())
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        if let Some(angka) = pasangan {
            hasil.push(angka);
            i += 3;
        } else {
            hasil.push(byte[i]);
            i += 1;
        }
    }
    String::from_utf8(hasil).expect("nilai cookie berupa teks")
}

/// Nilai terenkripsi cookie `XSRF-TOKEN` pada header `Set-Cookie` respons. Header
/// `X-XSRF-TOKEN` harus memuat nilai ini, bukan yang sudah didekripsi `TestResponse::cookie`.
fn xsrf_cookie(respons: &TestResponse) -> String {
    let mentah = respons
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|nilai| nilai.to_str().ok())
        .find_map(|nilai| {
            let (nama, sisa) = nilai.split_once('=')?;
            (nama.trim() == "XSRF-TOKEN").then(|| sisa.split(';').next().unwrap_or(sisa).to_owned())
        })
        .expect("cookie XSRF-TOKEN pada respons");

    decode_persen(&mentah)
}

/// Lintas situs tanpa token ditolak; dengan token dari cookie `XSRF-TOKEN` pada sesi yang
/// menerbitkannya, permintaan diterima.
#[laravel::test(app = aplikasi_uji)]
async fn alur_akses_csrf(app: Application) -> laravel::Result<()> {
    let pengguna = buat_pengguna().await?;

    app.post("/api/uji/simpan")
        .acting_as(&pengguna)
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_status(419);

    let token = app.get("/sanctum/csrf-cookie").acting_as(&pengguna).await;
    let terenkripsi = xsrf_cookie(&token);

    app.post("/api/uji/simpan")
        .acting_as(&pengguna)
        .with_cookies_from(&token)
        .header("sec-fetch-site", "cross-site")
        .header("x-xsrf-token", terenkripsi)
        .await
        .assert_ok()
        .assert_see("tersimpan-");

    Ok(())
}

/// `GET /sanctum/csrf-cookie` menjawab 204 dan menyegarkan cookie `XSRF-TOKEN`.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_akses_csrf_cookie_token(app: Application) {
    app.get("/sanctum/csrf-cookie")
        .await
        .assert_no_content()
        .assert_cookie_present("XSRF-TOKEN");
}

/// Permintaan dari halaman aplikasi sendiri (asal sama) tidak perlu membawa token.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_akses_csrf_asal_sendiri(app: Application) -> laravel::Result<()> {
    let pengguna = buat_pengguna().await?;

    app.post("/api/uji/simpan")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_see("tersimpan-");

    Ok(())
}

/// Permintaan lintas situs tanpa token ditolak 419, juga pada `/api` yang memakai sesi (R-03).
#[laravel::test(app = aplikasi_uji)]
async fn gagal_akses_csrf_tanpa_token(app: Application) -> laravel::Result<()> {
    let pengguna = buat_pengguna().await?;

    app.post("/api/uji/simpan")
        .acting_as(&pengguna)
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_status(419);

    Ok(())
}

/// Token yang tidak cocok dengan sesi juga ditolak 419.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_akses_csrf_token_salah(app: Application) -> laravel::Result<()> {
    let pengguna = buat_pengguna().await?;

    app.post("/api/uji/simpan")
        .acting_as(&pengguna)
        .header("sec-fetch-site", "cross-site")
        .header("x-xsrf-token", "token-yang-tidak-cocok")
        .await
        .assert_status(419);

    Ok(())
}

/// Permintaan yang ditolak tidak menyisakan keadaan: permintaan sah berikutnya tetap diterima.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_akses_csrf_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = buat_pengguna().await?;

    app.post("/api/uji/simpan")
        .acting_as(&pengguna)
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_status(419);

    app.post("/api/uji/simpan")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_see("tersimpan-");

    Ok(())
}
