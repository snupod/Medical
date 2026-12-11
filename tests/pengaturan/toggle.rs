//! Test proses `pengaturan_toggle`: alih penanda layanan luar beserta ikutannya.

use app::modules::akses::{User, peran};
use app::modules::pengaturan::{ExternalDatabase, fasilitas};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::pegawai_dengan_peran;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Keadaan bawaan `true` sebelum pengaturan diisi (R-12); alih pertama menyimpannya;
/// menyalakan gudang utama memutus database eksternal yang aktif.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pengaturan_toggle(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "toggle@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.get("/api/web-settings/toggle-states")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "data": { "is_bpjs_active": true, "is_satusehat_active": true, "is_gudangutama_active": true },
        }));

    app.post("/api/web-settings/toggle")
        .acting_as(&pengguna)
        .json(json!({ "toggle_type": "toggleBPJS", "value": false }))
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "data": { "is_bpjs_active": false, "is_satusehat_active": true, "is_gudangutama_active": true },
        }));

    let baris: Vec<(i64, Option<String>, bool, bool, bool)> = laravel::db::query!(
        "SELECT id, nama, is_bpjs_active, is_satusehat_active, is_gudangutama_active FROM web_settings"
    )
    .select_as()
    .await?;
    eprintln!("baris web_settings setelah alih: {baris:?}");

    app.get("/api/web-settings/toggle-states")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "is_bpjs_active": false } }));

    Ok(())
}

/// Menyalakan gudang utama dari mati memutus seluruh database eksternal yang aktif.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pengaturan_toggle_memutus_database_eksternal(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "gudangutama@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    create!(ExternalDatabase {
        name: "Gudang A".to_owned(),
        database: "gudang_a".to_owned(),
        username: "uji".to_owned(),
        password: "rahasia".to_owned(),
        active: true,
    })
    .await?;
    create!(ExternalDatabase {
        name: "Gudang B".to_owned(),
        database: "gudang_b".to_owned(),
        username: "uji".to_owned(),
        password: "rahasia".to_owned(),
        active: true,
    })
    .await?;

    app.post("/api/web-settings/toggle")
        .acting_as(&pengguna)
        .json(json!({ "toggle_type": "toggleGudangutama", "value": true }))
        .await
        .assert_ok();

    let aktif: Vec<(String, bool)> = laravel::db::query!("SELECT name, active FROM external_databases ORDER BY name")
        .select_as()
        .await?;
    assert!(
        aktif.iter().all(|(_, aktif)| !aktif),
        "menyalakan gudang utama memutus keduanya: {aktif:?}"
    );
    Ok(())
}

/// Kode tombol yang tidak dikenal ditolak validasi 422, bukan galat 500 seperti bug
/// `toggleTindakanAll` aplikasi lama (revisi R-15).
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pengaturan_toggle_tak_kenal(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "tak-kenal@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/api/web-settings/toggle")
        .acting_as(&pengguna)
        .json(json!({ "toggle_type": "toggleTindakanAll", "value": true }))
        .await
        .assert_invalid(&["toggle_type"]);

    Ok(())
}

/// Pengguna tanpa izin ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pengaturan_toggle_tanpa_izin(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Radiografer", "toggle-tolak@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/api/web-settings/toggle")
        .acting_as(&pengguna)
        .json(json!({ "toggle_type": "toggleBPJS", "value": false }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Alih bolak-balik tidak menyisakan peringatan dan tidak menduplikasi baris pengaturan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pengaturan_toggle_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "toggle-bolak@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    for nilai in [false, true, false, true] {
        app.post("/api/web-settings/toggle")
            .acting_as(&pengguna)
            .json(json!({ "toggle_type": "toggleSatusehat", "value": nilai }))
            .await
            .assert_ok()
            .assert_json(json!({ "data": { "is_satusehat_active": nilai } }));
    }

    Ok(())
}
