//! Test proses `akses_kunci_api_gudang`: endpoint yang dipakai instalasi gudang utama dilindungi
//! kunci API `GUDANG_API_KEY`, dikirim lewat tiga bentuk header.

use laravel::prelude::*;
use laravel::testing::prelude::*;

/// Rute uji yang dilindungi middleware kunci API.
mod rute_uji {
    use laravel::prelude::*;

    use app::modules::akses::kunci_api_gudang;

    pub fn routes(route: &mut Router) {
        route
            .post("/uji/gudang", || async { "terima" })
            .middleware(kunci_api_gudang);
    }
}

fn aplikasi_uji() -> Application {
    app::testing::configure()
        .with_env("GUDANG_API_KEY", "kunci-uji-rahasia")
        .with_routing(|routing, _| {
            routing.web(rute_uji::routes);
        })
        .create()
}

fn aplikasi_tanpa_kunci() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(rute_uji::routes);
        })
        .create()
}

/// Kunci yang sah diterima, kunci yang salah atau tidak dikirim ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn alur_akses_kunci_api_gudang(app: Application) {
    let sah = app
        .post("/uji/gudang")
        .header("x-gudang-api-key", "kunci-uji-rahasia")
        .await;
    sah.assert_ok().assert_see("terima");

    app.post("/uji/gudang").await.assert_unauthorized().assert_json(json!({
        "success": false,
        "error": "Unauthorized",
        "message": "API key required untuk mengakses endpoint gudang utama",
    }));
}

/// Ketiga bentuk header yang dipahami aplikasi lama diterima, dengan spasi di sekelilingnya
/// juga (dipangkas).
#[laravel::test(app = aplikasi_uji)]
async fn sukses_akses_kunci_api_gudang_bentuk_header(app: Application) {
    let bearer = app
        .post("/uji/gudang")
        .header("authorization", "Bearer kunci-uji-rahasia")
        .await;
    bearer.assert_ok().assert_see("terima");

    let khusus = app
        .post("/uji/gudang")
        .header("x-gudang-api-key", "  kunci-uji-rahasia  ")
        .await;
    khusus.assert_ok().assert_see("terima");

    let umum = app.post("/uji/gudang").header("x-api-key", "kunci-uji-rahasia").await;
    umum.assert_ok().assert_see("terima");
}

/// Bila `GUDANG_API_KEY` belum dikonfigurasi, endpoint ditutup 500, bukan terbuka.
#[laravel::test(app = aplikasi_tanpa_kunci)]
async fn gagal_akses_kunci_api_gudang_belum_dikonfigurasi(app: Application) {
    app.post("/uji/gudang")
        .header("x-gudang-api-key", "kunci-uji-rahasia")
        .await
        .assert_internal_server_error()
        .assert_json(json!({
            "success": false,
            "error": "Server configuration error",
            "message": "API key gudang utama belum dikonfigurasi",
        }));
}

/// Kunci yang salah ditolak 401 dengan pesan yang sama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_akses_kunci_api_gudang_salah(app: Application) {
    app.post("/uji/gudang")
        .header("authorization", "Bearer kunci-lain")
        .await
        .assert_unauthorized()
        .assert_json(json!({
            "success": false,
            "error": "Unauthorized",
            "message": "Invalid API key",
        }));
}

/// Pemeriksaan tidak menyisakan keadaan: permintaan sah berikutnya tetap diterima.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_akses_kunci_api_gudang_tanpa_peringatan(app: Application) {
    app.post("/uji/gudang")
        .header("x-api-key", "kunci-salah")
        .await
        .assert_unauthorized();

    app.post("/uji/gudang")
        .header("x-api-key", "kunci-uji-rahasia")
        .await
        .assert_ok()
        .assert_see("terima");
}
