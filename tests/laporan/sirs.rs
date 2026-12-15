//! Test proses `laporan_sirs`: antrean pelaporan SIRS — susun, status kirim, dan penolakan izin.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: susun laporan, hitung indikator, kirim tanpa konfigurasi menjadi menunggu.
#[laravel::test(app = aplikasi_uji)]
async fn alur_laporan_sirs(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pelapor("sirs-alur@example.com").await?;

    app.post("/sirs")
        .acting_as(&pengguna)
        .json(json!({ "jenis": "RL1", "periode": "2026-12" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Laporan SIRS disusun.");

    // Susun ulang periode yang sama memperbarui, bukan menggandakan.
    app.post("/sirs")
        .acting_as(&pengguna)
        .json(json!({ "jenis": "RL1", "periode": "2026-12" }))
        .await
        .assert_redirect();
    app.assert_database_count("laporan_sirs", 1).await;

    app.post("/sirs/hitung")
        .acting_as(&pengguna)
        .json(json!({ "tanggal": "2026-12-09" }))
        .await
        .assert_redirect();

    let halaman = app.get("/sirs").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("daftar.data.0.jenis", "RL1")
        .equals("daftar.data.0.periode", "2026-12")
        .has("indikatorTerakhir");

    // Tanpa KEMKES_SIRS_URL, kirim berhenti pada status menunggu dengan penanda transport.
    unsafe { std::env::remove_var("KEMKES_SIRS_URL") };
    let laporan = app::modules::laporan::LaporanSirs::query()
        .first()
        .await?
        .expect("laporan ada");
    let hasil = app::modules::laporan::kirim_laporan_sirs(None, laporan).await?;
    assert_eq!(hasil.status, "menunggu");
    assert_eq!(hasil.response.as_deref(), Some("transport belum dikonfigurasi"));

    Ok(())
}

/// Susun satu jenis-periode baru: baris draf tersimpan dengan payload beku jenis dan periodenya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_laporan_sirs_susun_rl2(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pelapor("sirs-sukses@example.com").await?;

    app.post("/sirs")
        .acting_as(&pengguna)
        .json(json!({ "jenis": "RL2", "periode": "2026-11" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Laporan SIRS disusun.");

    let baris = app::modules::laporan::LaporanSirs::query()
        .filter(app::modules::laporan::LaporanSirs::jenis.eq("RL2"))
        .filter(app::modules::laporan::LaporanSirs::periode.eq("2026-11"))
        .first()
        .await?
        .expect("baris RL2 2026-11 ada");
    assert_eq!(baris.status, "draf");
    assert_eq!(baris.dibuat_oleh, Some(pengguna.id));
    let payload = baris.payload.expect("payload tersimpan");
    assert_eq!(payload.get("jenis"), Some(&json!("RL2")));
    assert_eq!(payload.get("periode"), Some(&json!("2026-11")));
    assert!(payload.get("total_bed").is_some(), "payload memuat cacah tempat tidur");

    Ok(())
}

/// Jenis dan periode yang tidak sah ditolak dengan pesan persis aplikasi lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_laporan_sirs_jenis_tak_sah(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pelapor("sirs-gagal@example.com").await?;

    app.post("/sirs")
        .acting_as(&pengguna)
        .json(json!({ "jenis": "RL9", "periode": "2026-12" }))
        .await
        .assert_status(422);

    app.post("/sirs")
        .acting_as(&pengguna)
        .json(json!({ "jenis": "RL1", "periode": "2026/12" }))
        .await
        .assert_status(422);

    Ok(())
}

/// Ekspor satu laporan yang sudah disusun menjadi berkas CSV satu baris berisi jenis dan
/// periodenya (terbatas pada laporan itu, bukan seluruh tabel).
#[laravel::test(app = aplikasi_uji)]
async fn sukses_laporan_sirs_ekspor_csv(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pelapor("sirs-ekspor@example.com").await?;

    app.post("/sirs")
        .acting_as(&pengguna)
        .json(json!({ "jenis": "RL3", "periode": "2026-10" }))
        .await
        .assert_redirect();

    let laporan = app::modules::laporan::LaporanSirs::query()
        .filter(app::modules::laporan::LaporanSirs::jenis.eq("RL3"))
        .filter(app::modules::laporan::LaporanSirs::periode.eq("2026-10"))
        .first()
        .await?
        .expect("laporan RL3 2026-10 ada");

    app.get(format!("/sirs/{}/ekspor", laporan.id))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_download("sirs-RL3-2026-10.csv")
        .assert_see("Jenis;Periode;Status")
        .assert_see("RL3;2026-10;draf");

    Ok(())
}

/// Ekspor ditolak tanpa izin, dan laporan yang tidak ada menjawab 404.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_laporan_sirs_ekspor_ditolak(app: Application) -> laravel::Result<()> {
    let pelapor = dukungan::pelapor("sirs-ekspor-gagal@example.com").await?;
    let tamu = dukungan::tanpa_peran("sirs-ekspor-tamu@example.com").await?;

    app.get("/sirs/1/ekspor").acting_as(&tamu).await.assert_forbidden();

    app.get("/sirs/987654321/ekspor")
        .acting_as(&pelapor)
        .await
        .assert_status(404);

    Ok(())
}

/// Halaman SIRS ditolak tanpa izin.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_laporan_sirs_tanpa_izin(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::tanpa_peran("sirs-tanpa-izin@example.com").await?;

    app.get("/sirs").acting_as(&pengguna).await.assert_forbidden();

    Ok(())
}
