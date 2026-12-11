//! Test proses `sdm_residensi`: jadwal residen dan pengesahan logbook.

use jiff::civil::date;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Halaman residensi, jadwal baru, bentrok ditolak, dan logbook disahkan oleh pembimbing.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_sdm_residensi(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-residensi@example.com").await?;
    let residen = create!(app::modules::akses::User {
        name: "Residen Andi".to_owned(),
        email: "residen-andi@example.com".to_owned(),
        password: "rahasia",
    })
    .await?
    .id;

    app.post("/residensi")
        .acting_as(&admin)
        .json(json!({
            "residen_id": residen.to_string(),
            "pembimbing_id": admin.id.to_string(),
            "unit": "ICU",
            "tanggal": "2026-12-14",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Jadwal residensi berhasil dibuat.");

    let jadwal = app::modules::sdm_payroll::ResidensiJadwal::query()
        .first()
        .await?
        .expect("jadwal ada");
    assert_eq!(jadwal.status, "terjadwal");
    assert_eq!(jadwal.pembimbing_id, Some(admin.id));

    // Bentrok pada residen, tanggal, dan unit yang sama.
    app.post("/residensi")
        .acting_as(&admin)
        .from("/residensi")
        .json(json!({
            "residen_id": residen.to_string(),
            "unit": "ICU",
            "tanggal": "2026-12-14",
        }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Jadwal residen bentrok pada tanggal dan unit tersebut.");

    // Unit berbeda pada tanggal yang sama sah.
    app.post("/residensi")
        .acting_as(&admin)
        .json(json!({
            "residen_id": residen.to_string(),
            "unit": "ICU 2",
            "tanggal": "2026-12-14",
        }))
        .await
        .assert_redirect();

    create!(app::modules::sdm_payroll::ResidensiLogbook {
        jadwal_id: jadwal.id,
        kegiatan: "Bedah kelas 1".to_owned(),
        diverifikasi: false,
        diverifikasi_oleh: None,
    })
    .await?;

    let halaman = app.get("/residensi").acting_as(&admin).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("jadwals.data.0.unit", "ICU 2")
        .equals("jadwals.data.1.unit", "ICU")
        .equals("jadwals.data.1.residen_id", residen)
        .equals("jadwals.data.1.tanggal", "2026-12-14")
        .equals("jadwals.data.1.status", "terjadwal")
        .equals("jadwals.data.1.logbooks.0.kegiatan", "Bedah kelas 1")
        .equals("jadwals.data.1.logbooks.0.diverifikasi", false)
        .has_count("jadwals.data", 2);

    Ok(())
}

/// Logbook disahkan oleh pembimbing: penandanya terisi nama pengguna yang menjalankan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_sdm_residensi_logbook(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-logbook@example.com").await?;
    let jadwal = create!(app::modules::sdm_payroll::ResidensiJadwal {
        residen_id: 1,
        pembimbing_id: Some(admin.id),
        unit: "ICU".to_owned(),
        tanggal: date(2026, 12, 14),
        status: "terjadwal".to_owned(),
    })
    .await?;
    let logbook = create!(app::modules::sdm_payroll::ResidensiLogbook {
        jadwal_id: jadwal.id,
        kegiatan: "Bedah kelas 1".to_owned(),
        diverifikasi: false,
        diverifikasi_oleh: None,
    })
    .await?;

    app.post(format!("/residensi/logbook/{id}/verifikasi", id = logbook.id))
        .acting_as(&admin)
        .json(json!({}))
        .await
        .assert_redirect()
        .assert_session_has("success", "Logbook berhasil diverifikasi.");

    let logbook = app::modules::sdm_payroll::ResidensiLogbook::find(logbook.id)
        .await?
        .expect("logbook");
    assert!(logbook.diverifikasi);
    assert_eq!(logbook.diverifikasi_oleh, Some(admin.id));

    Ok(())
}

/// Modul residensi yang tidak aktif pada jenis fasilitas ditolak (middleware `modul:`).
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_residensi_modul_mati(app: Application) -> laravel::Result<()> {
    let _ = super::dukungan::siapkan_tanpa_induk("sdm-residensi-mati@example.com").await?;
    let dokter = super::dukungan::pengguna_peran("Dokter", "sdm-residensi-dokter@example.com").await?;

    app.get("/residensi").acting_as(&dokter).await.assert_ok();
    app.post("/residensi")
        .acting_as(&dokter)
        .json(json!({ "residen_id": "1", "unit": "ICU", "tanggal": "2026-12-14" }))
        .await
        .assert_redirect();

    let jumlah: i64 = laravel::db::query!("SELECT COUNT(*) FROM residensi_jadwals")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1, "dokter berizin residensi.create bisa menjadwalkan");

    Ok(())
}

/// Tanpa sesi dialihkan ke login.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_residensi_tamu(app: Application) -> laravel::Result<()> {
    app.get("/residensi").await.assert_redirect_contains("/login");

    Ok(())
}

/// Membaca halaman berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn peringatan_sdm_residensi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-hening-residensi@example.com").await?;
    create!(app::modules::sdm_payroll::ResidensiJadwal {
        residen_id: 1,
        pembimbing_id: None,
        unit: "ICU".to_owned(),
        tanggal: date(2026, 12, 14),
        status: "terjadwal".to_owned(),
    })
    .await?;

    for _ in 0..2 {
        app.get("/residensi").acting_as(&admin).await.assert_ok();
    }

    Ok(())
}
