//! Test proses `pelayanan_triase`: GCS dan kesadarannya dihitung server, tingkat wajib
//! didukung tanda vital, dan finalisasi mengunci penilaian.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: triase urgent tercatat dengan GCS server, difinalkan petugas, lalu final
/// kedua ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pelayanan_triase(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-triase-alur@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "TRI00000001").await?;
    let isi = json!({
        "pendaftaran_id": pendaftaran.id,
        "gcs_mata": 3, "gcs_verbal": 4, "gcs_motorik": 5,
        "sistolik": 90, "diastolik": 60, "frek_nafas": 26, "frek_nadi": 110, "suhu": 37.2, "saturasi": 94,
        "tingkat": "urgent",
    });

    app.post("/pelayanan/triase")
        .acting_as(&pengguna)
        .json(isi)
        .await
        .assert_ok();

    let id = app::modules::pelayanan::Triase::query()
        .filter(app::modules::pelayanan::Triase::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("triase tersimpan")
        .id;
    assert_eq!(
        app::modules::pelayanan::Triase::find(id).await?.expect("triase").gcs,
        Some(12)
    );

    app.post(format!("/pelayanan/triase/{id}/final"))
        .acting_as(&pengguna)
        .await
        .assert_ok();
    app.post(format!("/pelayanan/triase/{id}/final"))
        .acting_as(&pengguna)
        .await
        .assert_status(422)
        .assert_json(json!({ "success": false }));

    Ok(())
}

/// GCS total dan sebutan kesadarannya mengikuti aturan domain (13–15 composmentis, 9–12
/// somnolen, 4–8 sopor, 3 koma).
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_triase_kesadaran(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-triase-sukses@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "TRI00000002").await?;

    app.post("/pelayanan/triase")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "gcs_mata": 4, "gcs_verbal": 5, "gcs_motorik": 6,
            "sistolik": 120, "frek_nafas": 16, "frek_nadi": 80, "saturasi": 99,
            "tingkat": "non_urgent", "final_hasil": true,
        }))
        .await
        .assert_ok();

    let triase = app::modules::pelayanan::Triase::query()
        .filter(app::modules::pelayanan::Triase::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("triase tersimpan");
    assert_eq!(triase.gcs, Some(15));
    assert_eq!(triase.kesadaran.as_deref(), Some("Composmentis"));
    assert!(triase.final_hasil, "final di permintaan langsung terkunci");
    assert_eq!(triase.final_oleh, Some(pengguna.id));

    Ok(())
}

/// Komponen GCS di luar rentang ditolak tanpa menulis baris.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_triase_gcs_diluar_rentang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-triase-gagal@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "TRI00000003").await?;

    app.post("/pelayanan/triase")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "gcs_mata": 7, "gcs_verbal": 5, "gcs_motorik": 6,
            "tingkat": "non_urgent",
        }))
        .await
        .assert_status(422)
        .assert_json(json!({ "success": false }));
    assert_eq!(dukungan::hitung("triases").await?, 0);

    Ok(())
}

/// Tingkat tinggi tanpa dukungan tanda vital ditolak; dengan dukungan yang sama lolos.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_triase_tingkat_tak_didukung(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-triase-peringatan@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "TRI00000004").await?;
    let mut isi = json!({
        "pendaftaran_id": pendaftaran.id,
        "gcs_mata": 4, "gcs_verbal": 5, "gcs_motorik": 6,
        "sistolik": 120, "frek_nafas": 16, "frek_nadi": 80, "saturasi": 99,
        "tingkat": "resusitasi",
    });

    app.post("/pelayanan/triase")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_status(422)
        .assert_json(json!({ "success": false }));
    assert_eq!(dukungan::hitung("triases").await?, 0);

    // Tanda vital genting mendukung tingkat resusitasi.
    isi["sistolik"] = json!(60);
    isi["frek_nafas"] = json!(8);
    app.post("/pelayanan/triase")
        .acting_as(&pengguna)
        .json(isi)
        .await
        .assert_ok();
    assert_eq!(dukungan::hitung("triases").await?, 1);

    Ok(())
}
