//! Test proses `pelayanan_surat`: terbitkan surat per jenis, satu per jenis per kunjungan.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: surat sakit terbit dengan nomor `yymmdd-0001`, lalu surat sehat untuk
/// kunjungan yang sama; id pendaftaran dibaca dari database.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pelayanan_surat(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-surat-alur@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "SRU00000001").await?;

    let isi = json!({
        "pendaftaran_id": pendaftaran.id,
        "jenis": "sakit",
        "detail": { "mulai": "2026-12-11", "jumlah_hari": 2, "diagnosis": "Demam berdarah" },
    });
    let jawaban = app
        .post("/pelayanan/surat")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await;
    jawaban.assert_ok();
    jawaban.assert_json(json!({ "success": true }));

    let surat = app::modules::pelayanan::Surat::query()
        .filter(app::modules::pelayanan::Surat::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("surat tersimpan");
    assert_eq!(surat.jenis, "sakit");
    assert!(surat.nomor.ends_with("-0001"), "nomor pertama hari ini {}", surat.nomor);

    // Surat sehat pada kunjungan yang sama: jenis berbeda, boleh.
    app.post("/pelayanan/surat")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "jenis": "sehat",
            "detail": { "kesimpulan": "Sehat untuk bekerja" },
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }));
    assert_eq!(dukungan::hitung("surats").await?, 2);

    Ok(())
}

/// Surat dengan detail lengkap tersimpan beserta petugasnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_surat_detail_tersimpan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-surat-sukses@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "SRU00000002").await?;

    app.post("/pelayanan/surat")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "jenis": "transfer",
            "detail": { "tujuan": "RSUD Sidoarjo", "diagnosis": "Fraktur", "kondisi_pindah": "Stabil" },
        }))
        .await
        .assert_ok();

    let surat = app::modules::pelayanan::Surat::query()
        .filter(app::modules::pelayanan::Surat::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("surat tersimpan");
    assert_eq!(surat.detail["tujuan"], "RSUD Sidoarjo");
    assert_eq!(surat.petugas, Some(pengguna.id));

    Ok(())
}

/// Surat untuk kunjungan yang sama dengan jenis yang sama ditolak (lama `sudahAda`).
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_surat_duplikat(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-surat-gagal@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "SRU00000003").await?;
    let isi = json!({
        "pendaftaran_id": pendaftaran.id,
        "jenis": "sakit",
        "detail": { "mulai": "2026-12-11", "jumlah_hari": 1, "diagnosis": "Tifus" },
    });

    app.post("/pelayanan/surat")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_ok();
    app.post("/pelayanan/surat")
        .acting_as(&pengguna)
        .json(isi)
        .await
        .assert_status(422)
        .assert_json(json!({ "success": false }));
    assert_eq!(dukungan::hitung("surats").await?, 1);

    Ok(())
}

/// Surat sakit dengan jumlah hari nol ditolak sebelum barisnya dibuat.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_surat_hari_nol(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-surat-peringatan@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "SRU00000004").await?;

    // Aturan domainnya murni: hari nol dan negatif tidak sah.
    app.post("/pelayanan/surat")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "jenis": "sakit",
            "detail": { "mulai": "2026-12-11", "jumlah_hari": 0, "diagnosis": "Demam" },
        }))
        .await
        .assert_status(422)
        .assert_json(json!({ "success": false }));
    assert_eq!(dukungan::hitung("surats").await?, 0);

    Ok(())
}
