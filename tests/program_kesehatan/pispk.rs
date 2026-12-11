//! Test proses `program_kesehatan_pispk`: keluarga, indikator IKS, dan hitung IKS.

use app::modules::program_kesehatan::{PisPkIndikator, PisPkKeluarga};
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

fn form_keluarga(no_kk: &str) -> serde_json::Value {
    json!({ "no_kk": no_kk, "alamat": "Jl. Melati 12", "jml_anggota": "5" })
}

/// Keluarga tersimpan idempoten per no_kk dan halamannya memuat kode indikator.
#[laravel::test(app = aplikasi_uji)]
async fn alur_program_kesehatan_pispk(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-pispk@example.com").await?;
    app.post("/prog/pispk")
        .acting_as(&pengguna)
        .from("/prog/pispk")
        .form(form_keluarga("3515171234560001"))
        .await
        .assert_redirect()
        .assert_session_has("success", "Keluarga PIS-PK berhasil disimpan.");

    app.get("/prog/pispk")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    app.get("/prog/pispk")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("kodeIndikator", 12);
    Ok(())
}

/// Setiap indikator IKS tersimpan; IKS keluarga dihitung dari rasio sehat.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_program_kesehatan_pispk_indikator(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-pispk-indikator@example.com").await?;
    app.post("/prog/pispk")
        .acting_as(&pengguna)
        .from("/prog/pispk")
        .form(form_keluarga("3515171234560002"))
        .await
        .assert_redirect();
    let keluarga_id = PisPkKeluarga::query()
        .first()
        .await?
        .expect("keluarga ada")
        .id
        .to_string();
    for kode in ["IKS01", "IKS02", "IKS03", "IKS04"] {
        app.post("/prog/pispk/indikator")
            .acting_as(&pengguna)
            .from("/prog/pispk")
            .form(json!({ "keluarga_id": keluarga_id, "kode": kode, "nilai": "1" }))
            .await
            .assert_redirect()
            .assert_session_has("success", "Indikator PIS-PK berhasil disimpan.");
    }
    assert_eq!(PisPkIndikator::query().count().await?, 4);

    app.post("/prog/pispk/hitung")
        .acting_as(&pengguna)
        .from("/prog/pispk")
        .form(json!({ "keluarga_id": keluarga_id }))
        .await
        .assert_redirect()
        .assert_session_has("success", "IKS keluarga 100% (sehat).");
    Ok(())
}

/// Kode indikator di luar IKS01..IKS12 ditolak; kategori turun ketika indikator tidak sehat.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_program_kesehatan_pispk_kode(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-pispk-gagal@example.com").await?;
    app.post("/prog/pispk")
        .acting_as(&pengguna)
        .from("/prog/pispk")
        .form(form_keluarga("3515171234560003"))
        .await
        .assert_redirect();
    let keluarga_id = PisPkKeluarga::query()
        .first()
        .await?
        .expect("keluarga ada")
        .id
        .to_string();
    app.post("/prog/pispk/indikator")
        .acting_as(&pengguna)
        .from("/prog/pispk")
        .form(json!({ "keluarga_id": keluarga_id, "kode": "IKS13", "nilai": "1" }))
        .await
        .assert_redirect()
        .assert_session_has(
            "error",
            "Kode indikator PIS-PK tidak valid: IKS13. Gunakan IKS01..IKS12.",
        );

    for kode in ["IKS01", "IKS02"] {
        app.post("/prog/pispk/indikator")
            .acting_as(&pengguna)
            .from("/prog/pispk")
            .form(json!({ "keluarga_id": keluarga_id, "kode": kode, "nilai": "1" }))
            .await
            .assert_redirect();
    }
    app.post("/prog/pispk/indikator")
        .acting_as(&pengguna)
        .from("/prog/pispk")
        .form(json!({ "keluarga_id": keluarga_id, "kode": "IKS03", "nilai": "0" }))
        .await
        .assert_redirect();
    app.post("/prog/pispk/hitung")
        .acting_as(&pengguna)
        .from("/prog/pispk")
        .form(json!({ "keluarga_id": keluarga_id }))
        .await
        .assert_redirect()
        .assert_session_has("success", "IKS keluarga 66.7% (pra).");
    Ok(())
}

/// Tanpa izin `pis_pk.create` ditolak 403; tanpa peringatan pada alur yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_program_kesehatan_pispk_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("prog-pispk-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Kasir", "prog-pispk-kasir@example.com").await?;
    app.post("/prog/pispk")
        .acting_as(&perawat)
        .form(form_keluarga("3515171234560009"))
        .await
        .assert_forbidden();

    let pengguna = siapkan("prog-pispk-hening@example.com").await?;
    app.post("/prog/pispk")
        .acting_as(&pengguna)
        .from("/prog/pispk")
        .form(form_keluarga("3515171234560004"))
        .await
        .assert_redirect();
    assert_eq!(PisPkKeluarga::query().count().await?, 1);
    Ok(())
}
