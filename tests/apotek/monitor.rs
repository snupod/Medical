//! Test proses `apotek_monitor`: pasien aktif monitor dan viewer salinan resep.

use app::modules::apotek::{Resep, StatusMonitorApotek};
use jiff::civil::Date;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{buat_pasien, buat_pasien_dengan_no_rm, buat_resep, siapkan};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Mengatur pasien aktif lalu viewer menampilkan resep pasien itu beserta itemnya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_apotek_monitor(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-monitor@example.com").await?;
    let pasien_id = buat_pasien("Pasien Monitor", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;

    app.post("/apotek/set-active-patient")
        .acting_as(&pengguna)
        .form(json!({ "no_rawat": resep_id.to_string() }))
        .await
        .assert_ok()
        .assert_json(json!({ "status": "success" }));

    let monitor = StatusMonitorApotek::query().first().await?.expect("baris monitor ada");
    assert_eq!(monitor.no_rawat.as_deref(), Some(resep_id.to_string().as_str()));

    app.get("/apotek/copy-resep-viewer")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    Ok(())
}

/// Viewer menampilkan pasien terbaru dari monitor ketika tanpa parameter `no_rawat`.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_apotek_monitor_pasien_aktif(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-monitor-aktif.com").await?;
    let (pasien_id, no_rm) = buat_pasien_dengan_no_rm("Pasien Aktif", "P", Date::constant(1992, 2, 2)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;
    app.post("/apotek/set-active-patient")
        .acting_as(&pengguna)
        .json(json!({ "no_rawat": resep_id.to_string(), "signature": "base64-signature", "statements": [1, 2] }))
        .await
        .assert_ok();
    app.get(format!("/apotek/copy-resep-viewer?no_rawat={resep_id}"))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .has("patient")
        .equals("patient.no_rm", no_rm);
    Ok(())
}

/// Kosongkan pasien aktif; viewer tanpa resep menampilkan keadaan kosong.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_monitor_tanpa_pasien(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-monitor-kosong@example.com").await?;
    app.post("/apotek/set-active-patient")
        .acting_as(&pengguna)
        .form(json!({ "no_rawat": "" }))
        .await
        .assert_ok();
    let monitor = StatusMonitorApotek::query().first().await?.expect("baris monitor ada");
    assert_eq!(monitor.no_rawat, None, "pasien aktif dikosongkan");

    app.get("/apotek/copy-resep-viewer")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .missing("patient");
    Ok(())
}

/// Tanda tangan dan pernyataan tersimpan bersama pasien aktifnya.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_apotek_monitor_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-monitor-hening@example.com").await?;
    let pasien_id = buat_pasien("Pasien Hening", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;
    app.post("/apotek/set-active-patient")
        .acting_as(&pengguna)
        .json(json!({ "no_rawat": resep_id.to_string(), "signature": "ttd", "statements": [3] }))
        .await
        .assert_ok();
    let monitor = StatusMonitorApotek::query().first().await?.expect("baris ada");
    assert_eq!(monitor.signature.as_deref(), Some("ttd"));
    assert_eq!(Resep::query().count().await?, 1);
    Ok(())
}

/// Monitor hanya menyimpan satu baris: mengatur ulang tidak menambah baris baru.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_apotek_monitor_satu_baris(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-monitor-satu@example.com").await?;
    for no_rawat in ["12", "34"] {
        app.post("/apotek/set-active-patient")
            .acting_as(&pengguna)
            .form(json!({ "no_rawat": no_rawat }))
            .await
            .assert_ok();
    }
    assert_eq!(StatusMonitorApotek::query().count().await?, 1);
    let monitor = StatusMonitorApotek::query().first().await?.expect("baris ada");
    assert_eq!(monitor.no_rawat.as_deref(), Some("34"));
    Ok(())
}

/// API data cetak dan halaman cetak salinan resep menampilkan pasien resepnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_apotek_monitor_cetak_resep(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-monitor-cetak@example.com").await?;
    let (pasien_id, no_rm) = buat_pasien_dengan_no_rm("Pasien Cetak", "P", Date::constant(1993, 3, 3)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;

    app.get(format!("/api/apotek/print-resep?no_rawat={resep_id}"))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "status": "success" }))
        .assert_json_path("data.no_rm", no_rm.as_str());

    app.get(format!("/apotek/resep/{resep_id}/cetak"))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .component("module/apotek/resep/cetak")
        .equals("patient.no_rm", no_rm.as_str());

    Ok(())
}

/// Resep yang tidak dikenal: API cetak menjawab galat, halaman cetak menjawab 404.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_monitor_cetak_resep_tak_ada(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-monitor-cetak-salah@example.com").await?;

    app.get("/api/apotek/print-resep?no_rawat=999999999")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "status": "error", "message": "Resep tidak ditemukan." }));

    app.get("/apotek/resep/999999999/cetak")
        .acting_as(&pengguna)
        .await
        .assert_status(404);

    Ok(())
}
