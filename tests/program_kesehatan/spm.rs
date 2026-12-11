//! Test proses `program_kesehatan_spm`: capaian per indikator dan periode bulanan.

use app::modules::program_kesehatan::SpmCapaian;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Capaian tersimpan idempoten per indikator dan periode, ringkasannya memuat persen.
#[laravel::test(app = aplikasi_uji)]
async fn alur_program_kesehatan_spm(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-spm@example.com").await?;
    app.post("/prog/spm")
        .acting_as(&pengguna)
        .from("/prog/spm")
        .form(json!({ "indikator": "Persen pelayanan K4", "target": "90", "capaian": "45", "periode": "2026-12" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Capaian SPM berhasil disusun.");
    let capaian = SpmCapaian::query().first().await?.expect("capaian ada");
    assert_eq!(capaian.periode, "2026-12");

    app.get("/prog/spm?periode=2026-12")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    app.get("/prog/spm?periode=2026-12")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("ringkasan.0.persen", 50.0);
    Ok(())
}

/// Penyusunan ulang memperbarui baris yang sama, bukan menambah.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_program_kesehatan_spm_idempoten(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-spm-idem@example.com").await?;
    let form = json!({ "indikator": "Persen neonatus", "target": "100", "capaian": "30", "periode": "2026-12" });
    app.post("/prog/spm")
        .acting_as(&pengguna)
        .from("/prog/spm")
        .form(form.clone())
        .await
        .assert_redirect();
    app.post("/prog/spm")
        .acting_as(&pengguna)
        .from("/prog/spm")
        .form(json!({ "indikator": "Persen neonatus", "target": "100", "capaian": "80", "periode": "2026-12" }))
        .await
        .assert_redirect();
    assert_eq!(SpmCapaian::query().count().await?, 1);
    assert_eq!(SpmCapaian::query().first().await?.expect("capaian ada").capaian, 80.0);
    Ok(())
}

/// Format periode di luar YYYY-MM ditolak; nilai negatif ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_program_kesehatan_spm_periode(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-spm-gagal@example.com").await?;
    app.post("/prog/spm")
        .acting_as(&pengguna)
        .from("/prog/spm")
        .form(json!({ "indikator": "I", "target": "1", "capaian": "1", "periode": "2026/12" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Periode SPM tidak valid. Gunakan format YYYY-MM.");
    app.post("/prog/spm")
        .acting_as(&pengguna)
        .from("/prog/spm")
        .form(json!({ "indikator": "I", "target": "-1", "capaian": "1", "periode": "2026-12" }))
        .await
        .assert_redirect_back_with_errors(&["target"]);
    assert!(SpmCapaian::query().first().await?.is_none());
    Ok(())
}

/// Tanpa izin `spm.susun` ditolak 403; tanpa peringatan pada alur yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_program_kesehatan_spm_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("prog-spm-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "prog-spm-perawat@example.com").await?;
    app.post("/prog/spm")
        .acting_as(&perawat)
        .form(json!({ "indikator": "I", "target": "1", "capaian": "1", "periode": "2026-12" }))
        .await
        .assert_forbidden();

    let pengguna = siapkan("prog-spm-hening@example.com").await?;
    app.post("/prog/spm")
        .acting_as(&pengguna)
        .from("/prog/spm")
        .form(json!({ "indikator": "Indikator Hening", "target": "10", "capaian": "10", "periode": "2026-12" }))
        .await
        .assert_redirect();
    assert_eq!(SpmCapaian::query().count().await?, 1);
    Ok(())
}
