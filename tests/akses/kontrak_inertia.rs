//! Test proses `akses_kontrak_inertia`: data yang dibagikan ke setiap halaman, hasil validasi,
//! dan halaman yang tidak ditemukan. Bentuk prop bersama sama dengan
//! `medisarva/app/Http/Middleware/HandleInertiaRequests.php`.

use app::modules::akses::{User, peran};
use app::modules::pengaturan::{SetBpjs, WebSetting, fasilitas};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::pegawai_dengan_peran;

/// Halaman uji yang dirender lewat middleware prop bersama.
mod rute_uji {
    use laravel::inertia::{self, props};
    use laravel::prelude::*;

    pub fn routes(route: &mut Router) {
        route.get("/uji/halaman", || async { inertia::render("Dashboard", props! {}) });
    }
}

fn aplikasi_uji() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(rute_uji::routes);
        })
        .create()
}

/// Tamu menerima halaman tanpa identitas; setelah pegawai berperan masuk, halaman yang sama
/// membawa identitas dan izinnya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_akses_kontrak_inertia(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    app.get("/uji/halaman")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.user", serde_json::Value::Null);

    let pengguna = User::find(pegawai_dengan_peran(&["Kasir"]).await?)
        .await?
        .expect("pengguna");
    app.get("/uji/halaman")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.user.id", pengguna.id)
        .contains("auth.user.roles", "Kasir")
        .satisfies("auth.permissions", |izin: Vec<String>| {
            izin.contains(&"kasir.transaksi".to_owned())
        });

    Ok(())
}

/// Prop `auth` untuk tamu: `user` null dan `permissions` kosong.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_akses_kontrak_inertia_auth_tamu(app: Application) {
    app.get("/uji/halaman")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.user", serde_json::Value::Null)
        .has_count("auth.permissions", 0);
}

/// Prop `auth` untuk pengguna berperan: `user` berisi id, name, username, email, roles;
/// `permissions` berisi seluruh izinnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_akses_kontrak_inertia_auth_pengguna(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    let pengguna = User::find(pegawai_dengan_peran(&["Kasir"]).await?)
        .await?
        .expect("pengguna");
    app.get("/uji/halaman")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.user.id", pengguna.id)
        .equals("auth.user.name", &pengguna.name)
        .equals("auth.user.email", &pengguna.email)
        .has("auth.user.username")
        .equals("auth.user.roles", json!(["Kasir"]))
        .satisfies("auth.permissions", |izin: Vec<String>| {
            izin.contains(&"kasir.transaksi".to_owned())
        });

    Ok(())
}

/// Prop `fasilitas` mengikuti bentuk lama, termasuk `jenis_label`; `name` dan `status` selalu ada.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_akses_kontrak_inertia_prop_lain(app: Application) -> laravel::Result<()> {
    fasilitas().await?;

    app.get("/uji/halaman")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("name", "Medisarva")
        .equals("status", serde_json::Value::Null)
        .equals("fasilitas.jenis", "rumah_sakit")
        .equals("fasilitas.jenis_label", "Rumah Sakit")
        .equals("fasilitas.supports_inap", true)
        .contains("fasilitas.modul", "rawat_inap")
        .equals("web_setting", serde_json::Value::Null);

    Ok(())
}

/// Prop `web_setting` membawa identitas aplikasi, termasuk kode klinik yang diisi pengguna.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_akses_kontrak_inertia_web_setting(app: Application) -> laravel::Result<()> {
    create!(WebSetting {
        nama: "Klinik Uji".to_owned(),
        kode_klinik: Some("K01".to_owned()),
        kode_group_klinik: Some("G01".to_owned()),
        alamat: Some("Jl. Uji No. 1".to_owned()),
        is_bpjs_active: false,
        is_satusehat_active: true,
        is_gudangutama_active: false,
    })
    .await?;

    app.get("/uji/halaman")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("web_setting.nama", "Klinik Uji")
        .equals("web_setting.kode_klinik", "K01")
        .equals("web_setting.kode_group_klinik", "G01")
        .equals("web_setting.alamat", "Jl. Uji No. 1")
        .equals("web_setting.profile_image", serde_json::Value::Null)
        .equals("web_setting.is_bpjs_active", false)
        .equals("web_setting.is_satusehat_active", true)
        .equals("web_setting.is_gudangutama_active", false);

    Ok(())
}

/// Prop `flash` membawa isi sesi `success`, `error`, dan `nomor_antrian`.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_akses_kontrak_inertia_flash(app: Application) {
    app.get("/uji/halaman")
        .with_session(json!({"success": "Tersimpan", "error": "Gagal"}))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("flash.success", "Tersimpan")
        .equals("flash.error", "Gagal")
        .equals("flash.nomor_antrian", serde_json::Value::Null);
}

/// Prop `sidebarOpen` mengikuti cookie `sidebar_state` yang ditulis JavaScript, tanpa enkripsi.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_akses_kontrak_inertia_sidebar(app: Application) {
    let tertutup = app.get("/uji/halaman").header("cookie", "sidebar_state=false").await;
    tertutup.assert_ok().assert_inertia().equals("sidebarOpen", false);

    let terbuka = app.get("/uji/halaman").header("cookie", "sidebar_state=true").await;
    terbuka.assert_ok().assert_inertia().equals("sidebarOpen", true);

    app.get("/uji/halaman")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("sidebarOpen", true);
}

/// Alamat yang tidak ditemukan menjawab 404 lewat halaman galat Inertia. Teks halamannya
/// disediakan komponen frontend menurut status, seperti `errors/not-found` aplikasi lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_akses_kontrak_inertia_404_halaman(app: Application) {
    let respons = app.get("/uji/tidak-ada").await;

    assert_eq!(respons.status(), 404);
    respons.assert_inertia().component("Error").equals("error.status", 404);
}

/// Permintaan JSON menjawab 404 dengan pesan yang sama seperti aplikasi lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_akses_kontrak_inertia_404_json(app: Application) {
    app.get("/uji/tidak-ada")
        .header("accept", "application/json")
        .await
        .assert_not_found()
        .assert_json(json!({ "message": "Halaman tidak ditemukan." }));
}

/// Masukan tidak valid dialihkan kembali ke halaman asal, dan galatnya dibaca halaman lewat
/// prop `errors`.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_akses_kontrak_inertia_validasi_kembali(app: Application) {
    let kembali = app
        .post("/login")
        .from("/login")
        .form([("login", ""), ("password", "")])
        .await;

    kembali.assert_redirect_back_with_errors(&["login", "password"]);

    app.get("/login")
        .with_cookies_from(&kembali)
        .await
        .assert_ok()
        .assert_inertia()
        .has("errors.login")
        .has("errors.password");
}

/// Kredensial BPJS tidak dibagikan ke peramban (R-02).
#[laravel::test(app = aplikasi_uji)]
async fn gagal_akses_kontrak_inertia_tanpa_kredensial_bpjs(app: Application) -> laravel::Result<()> {
    create!(SetBpjs {
        kpfk: "kpfk-rahasia".to_owned(),
        consid: "consid-rahasia".to_owned(),
        username: "pengguna-rahasia".to_owned(),
        password: "sandi-rahasia".to_owned(),
        secret_key: "kunci-rahasia".to_owned(),
        user_key: "kunci-pengguna-rahasia".to_owned(),
    })
    .await?;

    let respons = app.get("/uji/halaman").await;
    respons.assert_ok().assert_dont_see("sandi-rahasia");
    respons.assert_inertia().missing("set_bpjs");

    Ok(())
}

/// Halaman tanpa sesi dan tanpa pengaturan tetap utuh: prop bersama selalu terkirim.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_akses_kontrak_inertia_tanpa_peringatan(app: Application) {
    fasilitas().await.expect("seeder fasilitas");

    app.get("/uji/halaman").await.assert_ok().assert_inertia().has_any(&[
        "name",
        "status",
        "auth",
        "fasilitas",
        "web_setting",
        "flash",
        "sidebarOpen",
    ]);
}
