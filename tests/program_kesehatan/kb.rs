//! Test proses `program_kesehatan_kb`: peserta KB dan kontrol ulangnya.

use app::modules::program_kesehatan::KbPeserta;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{pasien, siapkan};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Peserta KB tersalin dari master pasien dan kontrol ulang dijadwalkan.
#[laravel::test(app = aplikasi_uji)]
async fn alur_program_kesehatan_kb(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-kb@example.com").await?;
    let pasien_id = pasien("Peserta KB").await?.to_string();
    app.post("/prog/kb")
        .acting_as(&pengguna)
        .from("/prog/kb")
        .form(json!({ "pasien_id": pasien_id, "metode": "IUD", "tanggal_pasang": "2026-11-01" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Peserta KB berhasil didaftarkan.");
    let peserta = KbPeserta::query().first().await?.expect("peserta ada");
    assert_eq!(peserta.nama_pasien.as_deref(), Some("Peserta KB"));
    assert_eq!(peserta.status, "aktif");

    app.get("/prog/kb")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();

    app.post(format!("/prog/kb/{}/kontrol", peserta.id))
        .acting_as(&pengguna)
        .from("/prog/kb")
        .form(json!({ "tanggal": "2027-02-01" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Kontrol ulang KB berhasil dijadwalkan.");
    assert_eq!(
        KbPeserta::find(peserta.id)
            .await?
            .expect("peserta ada")
            .kontrol_berikutnya
            .map(|d| d.to_string()),
        Some("2027-02-01".to_owned())
    );
    Ok(())
}

/// Peserta metode implant terjadwal kontrol sesudah tanggal pasang.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_program_kesehatan_kb_implant(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-kb-sukses@example.com").await?;
    let pasien_id = pasien("Peserta Sukses").await?.to_string();
    app.post("/prog/kb")
        .acting_as(&pengguna)
        .from("/prog/kb")
        .form(json!({ "pasien_id": pasien_id, "metode": "implant", "tanggal_pasang": "2026-12-01" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Peserta KB berhasil didaftarkan.");
    let peserta = KbPeserta::query()
        .filter(KbPeserta::nama_pasien.eq("Peserta Sukses"))
        .first()
        .await?
        .expect("peserta ada");
    assert_eq!(peserta.metode, "implant");

    app.post(format!("/prog/kb/{}/kontrol", peserta.id))
        .acting_as(&pengguna)
        .from("/prog/kb")
        .form(json!({ "tanggal": "2027-03-01" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Kontrol ulang KB berhasil dijadwalkan.");
    assert_eq!(
        KbPeserta::find(peserta.id)
            .await?
            .expect("peserta ada")
            .kontrol_berikutnya
            .map(|d| d.to_string()),
        Some("2027-03-01".to_owned())
    );
    Ok(())
}

/// Tanggal kontrol sebelum tanggal pasang ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_program_kesehatan_kb_kontrol_mundur(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-kb-mundur@example.com").await?;
    let pasien_id = pasien("Peserta Mundur").await?;
    let mut form = json!({ "metode": "suntik", "tanggal_pasang": "2026-12-01" });
    form["pasien_id"] = pasien_id.to_string().into();
    app.post("/prog/kb")
        .acting_as(&pengguna)
        .from("/prog/kb")
        .form(form)
        .await
        .assert_redirect();
    let id = KbPeserta::query().first().await?.expect("peserta ada").id;
    app.post(format!("/prog/kb/{id}/kontrol"))
        .acting_as(&pengguna)
        .from("/prog/kb")
        .form(json!({ "tanggal": "2026-11-30" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Tanggal kontrol harus setelah tanggal pasang.");
    Ok(())
}

/// Metode di luar daftar ditolak; kontrol tanpa tanggal ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_program_kesehatan_kb_masukan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-kb-gagal@example.com").await?;
    let pasien_id = pasien("Peserta Metode").await?.to_string();
    app.post("/prog/kb")
        .acting_as(&pengguna)
        .from("/prog/kb")
        .form(json!({ "pasien_id": pasien_id, "metode": "gelang", "tanggal_pasang": "2026-12-01" }))
        .await
        .assert_redirect_back_with_errors(&["metode"]);
    app.post("/prog/kb")
        .acting_as(&pengguna)
        .from("/prog/kb")
        .form(json!({ "pasien_id": pasien_id, "metode": "pil", "tanggal_pasang": "2026-12-01" }))
        .await
        .assert_redirect();
    let id = KbPeserta::query().first().await?.expect("peserta ada").id;
    app.post(format!("/prog/kb/{id}/kontrol"))
        .acting_as(&pengguna)
        .from("/prog/kb")
        .form(json!({}))
        .await
        .assert_redirect_back_with_errors(&["tanggal"]);
    Ok(())
}

/// Tanpa izin `kb.create` ditolak 403; tanpa peringatan pada alur yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_program_kesehatan_kb_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("prog-kb-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "prog-kb-perawat@example.com").await?;
    app.post("/prog/kb")
        .acting_as(&perawat)
        .form(json!({ "pasien_id": "1", "metode": "pil", "tanggal_pasang": "2026-12-01" }))
        .await
        .assert_forbidden();

    let pengguna = siapkan("prog-kb-hening@example.com").await?;
    let pasien_id = pasien("Peserta Hening").await?.to_string();
    app.post("/prog/kb")
        .acting_as(&pengguna)
        .from("/prog/kb")
        .form(json!({ "pasien_id": pasien_id, "metode": "kondom", "tanggal_pasang": "2026-12-01" }))
        .await
        .assert_redirect();
    assert_eq!(KbPeserta::query().count().await?, 1);
    Ok(())
}
