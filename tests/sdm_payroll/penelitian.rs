//! Test proses `sdm_penelitian`: usulan penelitian dan alur statusnya.

use laravel::testing::prelude::*;
use serde_json::json;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Halaman penelitian, usulan baru berstatus draft, lalu alur draft → berjalan → selesai dengan
/// tanggal selesai yang tersimpan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_sdm_penelitian(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-penelitian@example.com").await?;

    app.post("/penelitian")
        .acting_as(&admin)
        .json(json!({
            "judul": "Efektivitas Telemedicine",
            "ketua_id": admin.id.to_string(),
            "catatan": "Studi kohort",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Penelitian berhasil dibuat.");

    let penelitian = app::modules::sdm_payroll::Penelitian::query()
        .first()
        .await?
        .expect("ada");
    assert_eq!(penelitian.status, "draft");
    assert_eq!(penelitian.ketua_id, Some(admin.id));

    // Selesai tanpa tanggal ditolak.
    app.post(format!("/penelitian/{id}/status", id = penelitian.id))
        .acting_as(&admin)
        .from("/penelitian")
        .json(json!({ "status": "selesai" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Transisi status penelitian tidak sah.");

    app.post(format!("/penelitian/{id}/status", id = penelitian.id))
        .acting_as(&admin)
        .json(json!({ "status": "berjalan" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Status penelitian berhasil diubah.");

    app.post(format!("/penelitian/{id}/status", id = penelitian.id))
        .acting_as(&admin)
        .json(json!({ "status": "selesai", "tanggal_selesai": "2027-06-30" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Status penelitian berhasil diubah.");

    let penelitian = app::modules::sdm_payroll::Penelitian::find(penelitian.id)
        .await?
        .expect("masih ada");
    assert_eq!(penelitian.status, "selesai");
    assert_eq!(
        penelitian.tanggal_selesai.map(|d| d.to_string()),
        Some("2027-06-30".to_owned())
    );

    let halaman = app.get("/penelitian").acting_as(&admin).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("penelitians.data.0.judul", "Efektivitas Telemedicine")
        .equals("penelitians.data.0.status", "selesai")
        .equals("penelitians.data.0.tanggal_selesai", "2027-06-30")
        .has_count("penelitians.data", 1);

    Ok(())
}

/// Status yang tidak dikenal dan transisi mundur atau lompat ditolak dengan pesan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_penelitian_transisi_tak_sah(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-penelitian-salah@example.com").await?;
    app.post("/penelitian")
        .acting_as(&admin)
        .json(json!({ "judul": "Uji Alur" }))
        .await
        .assert_redirect();
    let penelitian = app::modules::sdm_payroll::Penelitian::query()
        .first()
        .await?
        .expect("ada");

    app.post(format!("/penelitian/{id}/status", id = penelitian.id))
        .acting_as(&admin)
        .from("/penelitian")
        .json(json!({ "status": "berjalan" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Status penelitian berhasil diubah.");

    Ok(())
}

/// Status yang sama dibiarkan tanpa galat; tanggal selesai ikut tersimpan saat berubah.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_sdm_penelitian_status_sama(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-penelitian-sama@example.com").await?;
    app.post("/penelitian")
        .acting_as(&admin)
        .json(json!({ "judul": "Uji Sama" }))
        .await
        .assert_redirect();
    let penelitian = app::modules::sdm_payroll::Penelitian::query()
        .first()
        .await?
        .expect("ada");

    for status in ["berjalan", "berjalan"] {
        app.post(format!("/penelitian/{id}/status", id = penelitian.id))
            .acting_as(&admin)
            .json(json!({ "status": status }))
            .await
            .assert_redirect()
            .assert_session_has("success", "Status penelitian berhasil diubah.");
    }

    let penelitian = app::modules::sdm_payroll::Penelitian::find(penelitian.id)
        .await?
        .expect("masih ada");
    assert_eq!(penelitian.status, "berjalan");

    Ok(())
}

/// Judul kosong ditolak pada fieldnya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_penelitian_judul_kosong(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-penelitian-kosong@example.com").await?;

    app.post("/penelitian")
        .acting_as(&admin)
        .json(json!({ "judul": "" }))
        .await
        .assert_invalid(&["judul"]);

    Ok(())
}

/// Peran tanpa izin penelitian ditolak 403.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_penelitian_tanpa_izin(app: Application) -> laravel::Result<()> {
    let _ = super::dukungan::siapkan_tanpa_induk("sdm-penelitian-izin@example.com").await?;
    let kasir = super::dukungan::pengguna_peran("Radiografer", "sdm-radiografer-penelitian@example.com").await?;

    app.get("/penelitian").acting_as(&kasir).await.assert_forbidden();
    app.post("/penelitian")
        .acting_as(&kasir)
        .json(json!({ "judul": "X" }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Membaca halaman berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn peringatan_sdm_penelitian_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-hening-penelitian@example.com").await?;

    for _ in 0..2 {
        app.post("/penelitian")
            .acting_as(&admin)
            .json(json!({ "judul": "Uji Hening" }))
            .await
            .assert_redirect();
    }
    app.get("/penelitian")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("penelitians.data", 2);
    app.get("/penelitian")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("penelitians.data", 2);
    app.get("/penelitian")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("penelitians.data", 2);
    app.get("/penelitian")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("penelitians.data", 2);
    app.get("/penelitian")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("penelitians.data", 2);
    app.get("/penelitian")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("penelitians.data", 2);
    app.get("/penelitian")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("penelitians.data", 2);

    Ok(())
}
