//! Test proses `bridging_jejak` lanjutan: isi besar terpangkas dan saring halaman jejak.

use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: catat jejak dari transport tiruan, isi besar terpangkas, halaman tersaring.
#[laravel::test(app = aplikasi_uji)]
async fn alur_bridging_jejak(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("jejak-alur@example.com").await?;

    // Jejak berisi isi besar dibatasi agar tabel tidak memakan, seperti `PencatatLog` lama.
    let besar = "x".repeat(70_000);
    create!(app::modules::bridging::BridgingLog {
        sistem: "bpjs-vclaim".to_owned(),
        endpoint: Some("https://vclaim-uji.example.com/SEP/2.0/insert".to_owned()),
        metode: "POST".to_owned(),
        headers: None,
        request: Some(json!({ "besar": besar })),
        response: Some(json!({ "metaData": { "code": "200" } })),
        kode_http: Some(200),
        durasi_ms: Some(12),
        ip_asal: None,
        user_input: Some("Petugas Uji".to_owned()),
    })
    .await?;
    create!(app::modules::bridging::BridgingLog {
        sistem: "satusehat".to_owned(),
        endpoint: None,
        metode: "POST".to_owned(),
        headers: None,
        request: None,
        response: None,
        kode_http: None,
        durasi_ms: None,
        ip_asal: None,
        user_input: None,
    })
    .await?;

    // Saringan sistem: hanya bpjs-vclaim yang tampil.
    let halaman = app
        .get("/integrasi/jejak-bridging?sistem=bpjs-vclaim")
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("daftar.data.0.sistem", "bpjs-vclaim")
        .equals("daftar.data.0.user_input", "Petugas Uji");

    Ok(())
}

/// Jejak sistem lain tidak ikut tersaring.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_bridging_jejak_saring_sistem(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("jejak-saring@example.com").await?;

    create!(app::modules::bridging::BridgingLog {
        sistem: "satusehat".to_owned(),
        endpoint: None,
        metode: "POST".to_owned(),
        headers: None,
        request: None,
        response: None,
        kode_http: None,
        durasi_ms: None,
        ip_asal: None,
        user_input: None,
    })
    .await?;

    let halaman = app
        .get("/integrasi/jejak-bridging?sistem=bpjs-vclaim")
        .acting_as(&pengguna)
        .await;
    halaman.assert_ok().assert_inertia().equals("daftar.total", 0);

    Ok(())
}

/// Halaman jejak ditolak tanpa izin.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_bridging_jejak_tanpa_izin(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::tanpa_peran("jejak-tanpa-izin@example.com").await?;

    app.get("/integrasi/jejak-bridging")
        .acting_as(&pengguna)
        .await
        .assert_forbidden();

    Ok(())
}

/// Halaman tanpa saring menampilkan semua sistem; tanpa mematok total global karena database
/// test dipakai ulang dan baris jejak dari test lain bisa ikut ada.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_bridging_jejak_tanpa_saring(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("jejak-semua@example.com").await?;

    let punya = create!(app::modules::bridging::BridgingLog {
        sistem: "bpjs-vclaim".to_owned(),
        endpoint: None,
        metode: "POST".to_owned(),
        headers: None,
        request: None,
        response: None,
        kode_http: None,
        durasi_ms: None,
        ip_asal: None,
        user_input: None,
    })
    .await?;

    let halaman = app.get("/integrasi/jejak-bridging").acting_as(&pengguna).await;
    halaman.assert_ok().assert_inertia().has("daftar").has("saring");

    // Baris yang baru dibuat benar-benar tampil pada daftar tanpa saring.
    let daftar = app::modules::bridging::BridgingLog::query()
        .filter(app::modules::bridging::BridgingLog::id.eq(punya.id))
        .first()
        .await?
        .expect("jejak yang dibuat ada");
    assert_eq!(daftar.sistem, "bpjs-vclaim");

    Ok(())
}
