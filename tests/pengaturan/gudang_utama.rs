//! Test proses `pengaturan_gudang_utama`: memilih dan me-reset database eksternal gudang
//! utama yang aktif.

use app::modules::akses::{User, peran};
use app::modules::pengaturan::{ExternalDatabase, fasilitas};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::pegawai_dengan_peran;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

async fn database_eksternal(nama: &str, database: &str, aktif: bool) -> laravel::Result<()> {
    create!(ExternalDatabase {
        name: nama.to_owned(),
        database: database.to_owned(),
        username: "uji".to_owned(),
        password: "rahasia".to_owned(),
        active: aktif,
    })
    .await
    .map(|_| ())
}

async fn keadaan_aktif() -> laravel::Result<Vec<String>> {
    laravel::db::query!("SELECT database FROM external_databases WHERE active = 1")
        .select_as()
        .await
}

/// Memilih satu gudang mematikan yang lain; me-reset mematikan semuanya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pengaturan_gudang_utama(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "gudang-pilih@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    database_eksternal("Gudang A", "gudang_a", true).await?;
    database_eksternal("Gudang B", "gudang_b", true).await?;

    app.post("/api/web-settings/set-active-gudang")
        .acting_as(&pengguna)
        .json(json!({ "gudang_utama_id": "gudang_b" }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Gudang utama berhasil dipilih." }));

    assert_eq!(keadaan_aktif().await?, ["gudang_b"]);

    app.post("/api/web-settings/reset-active-gudang")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Reset gudang utama berhasil." }));

    assert!(keadaan_aktif().await?.is_empty(), "tidak ada yang aktif setelah reset");
    Ok(())
}

/// Memilih ulang gudang lain memindahkan aktifnya; balasan tetap sama bentuknya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pengaturan_gudang_utama_pindah_pilihan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "gudang-pindah@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    database_eksternal("Gudang A", "gudang_a", true).await?;
    database_eksternal("Gudang B", "gudang_b", false).await?;

    for pilihan in ["gudang_b", "gudang_a"] {
        app.post("/api/web-settings/set-active-gudang")
            .acting_as(&pengguna)
            .json(json!({ "gudang_utama_id": pilihan }))
            .await
            .assert_ok();
        assert_eq!(keadaan_aktif().await?, [pilihan]);
    }

    Ok(())
}

/// Nama database yang tidak ada mematikan semuanya tetapi permintaan tetap sah; masukan
/// kosong ditolak validasi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pengaturan_gudang_utama_tak_ada(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "gudang-tak-ada@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/api/web-settings/set-active-gudang")
        .acting_as(&pengguna)
        .json(json!({ "gudang_utama_id": "" }))
        .await
        .assert_invalid(&["gudang_utama_id"]);

    Ok(())
}

/// Pengguna tanpa izin ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pengaturan_gudang_utama_tanpa_izin(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Radiografer", "gudang-tolak@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/api/web-settings/set-active-gudang")
        .acting_as(&pengguna)
        .json(json!({ "gudang_utama_id": "gudang_a" }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Reset pada keadaan kosong tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pengaturan_gudang_utama_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "gudang-kosong@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    for _ in 0..2 {
        app.post("/api/web-settings/reset-active-gudang")
            .acting_as(&pengguna)
            .await
            .assert_ok();
    }

    Ok(())
}
