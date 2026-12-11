//! Test proses `rawat_inap_admisi`: menempatkan pasien, memulangkan, dan membatalkan
//! pemulangan.

use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{admisi, kunjungan_contoh, siapkan, status_tidur};

fn aplikasi_uji() -> Application {
    super::dukungan::aplikasi_uji()
}

/// Admisi menempati tempat tidur kosong dan menandainya terisi; tempat tidur yang sama hanya
/// bisa ditempati satu admisi berstatus dirawat.
#[laravel::test(app = aplikasi_uji)]
async fn alur_rawat_inap_admisi(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("admisi-alur@example.com").await?;
    let (_pasien, kunjungan) = kunjungan_contoh(&app, &pengguna, "Pasien Admisi", "3501000000000030").await?;

    app.post("/rawat-inap/admisi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "tempat_tidur_id": master.tidur_a.to_string(),
        }))
        .await
        .assert_redirect()
        .assert_session_where("success", |pesan: String| {
            pesan.starts_with("Pasien ditempatkan di tempat tidur (admisi #")
        });

    assert_eq!(
        status_tidur(master.tidur_a).await?,
        "terisi",
        "tempat tidur menjadi terisi"
    );

    // Tempat tidur yang sudah terisi menolak admisi kedua dengan pesan persisnya.
    app.post("/rawat-inap/admisi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "tempat_tidur_id": master.tidur_a.to_string(),
        }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Tempat tidur sudah tidak kosong. Cari tempat lain.");

    // Tempat tidur kedua masih bisa ditempati.
    app.post("/rawat-inap/admisi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "tempat_tidur_id": master.tidur_b.to_string(),
        }))
        .await
        .assert_redirect()
        .assert_session_present("success");

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM rawat_inap_admisis WHERE status = 'dirawat'")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 2);

    Ok(())
}

/// Pemulangan mencatat cara keluar dan membebaskan tempat tidur; pembatalan pemulangan
/// menempati kembali tempat tidur yang sama.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_rawat_inap_admisi_pulang_dan_batal(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("admisi-pulang@example.com").await?;
    let (_pasien, kunjungan) = kunjungan_contoh(&app, &pengguna, "Pasien Pulang", "3501000000000031").await?;

    app.post("/rawat-inap/admisi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "tempat_tidur_id": master.tidur_a.to_string(),
        }))
        .await
        .assert_redirect();
    let id: i64 = db::query!("SELECT id FROM rawat_inap_admisis ORDER BY id LIMIT 1")
        .scalar()
        .await?
        .expect("admisi");

    // Cara keluar yang tidak dikenal ditolak.
    app.post(format!("/rawat-inap/admisi/{id}/pulang").as_str())
        .acting_as(&pengguna)
        .json(json!({ "cara_keluar": "hantu" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Cara keluar tidak dikenal.");

    app.post(format!("/rawat-inap/admisi/{id}/pulang").as_str())
        .acting_as(&pengguna)
        .json(json!({ "cara_keluar": "sembuh", "kondisi_keluar": "Baik" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Pasien dipulangkan dan tempat tidur dibebaskan.");

    assert_eq!(status_tidur(master.tidur_a).await?, "kosong", "tempat tidur dibebaskan");
    let baris = admisi(id).await?;
    assert_eq!(baris.cara_keluar.as_deref(), Some("sembuh"));
    assert_eq!(baris.status, "pulang");

    // Memulangkan kembali ditolak.
    app.post(format!("/rawat-inap/admisi/{id}/pulang").as_str())
        .acting_as(&pengguna)
        .json(json!({ "cara_keluar": "sembuh" }))
        .await
        .assert_redirect()
        .assert_session_has(
            "error",
            "Pasien sudah dipulangkan; admisi ini tidak dapat dipulangkan kembali.",
        );

    // Pembatalan pemulangan menempati kembali tempat tidurnya.
    app.post(format!("/rawat-inap/admisi/{id}/batal-pulang").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Pemulangan dibatalkan; pasien kembali dirawat.");
    assert_eq!(status_tidur(master.tidur_a).await?, "terisi");

    let baris = admisi(id).await?;
    assert_eq!(baris.status, "dirawat");
    assert_eq!(baris.cara_keluar, None);

    // Pembatalan pada admisi yang masih berjalan ditolak.
    app.post(format!("/rawat-inap/admisi/{id}/batal-pulang").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has(
            "error",
            "Admisi ini masih berjalan; tidak ada pemulangan untuk dibatalkan.",
        );

    Ok(())
}

/// Halaman admisi memuat yang dirawat, riwayat, papan kosong, kunjungan yang belum diadmisi,
/// dan daftar cara keluar.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_rawat_inap_admisi_halaman(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("admisi-halaman@example.com").await?;
    let (_pasien, kunjungan) = kunjungan_contoh(&app, &pengguna, "Pasien Halaman", "3501000000000032").await?;
    app.post("/rawat-inap/admisi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "tempat_tidur_id": master.tidur_a.to_string(),
        }))
        .await
        .assert_redirect();

    let halaman = app.get("/rawat-inap/admisi").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("dirawat", 1)
        .has_count("riwayat", 0)
        .has_count("kosong", 1)
        // Kunjungan yang sudah diadmisi tidak diulang pada pilihannya.
        .has_count("kunjungans", 0)
        .equals("caraKeluar.0.value", "sembuh")
        .equals("caraKeluar.5.label", "Meninggal");

    Ok(())
}

/// Peran tanpa izin admisi ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_rawat_inap_admisi_tanpa_izin(app: Application) -> laravel::Result<()> {
    let (master, _pengguna) = siapkan("admisi-izin@example.com").await?;
    let _ = master;

    create!(app::modules::akses::User {
        name: "Tamu Admisi".to_owned(),
        email: "admisi-tamu@example.com".to_owned(),
        password: "rahasia-benar",
    })
    .await?;
    let tamu = app::modules::akses::User::query()
        .filter(app::modules::akses::User::email.eq("admisi-tamu@example.com"))
        .first()
        .await?
        .expect("akun tamu");

    app.get("/rawat-inap/admisi").acting_as(&tamu).await.assert_forbidden();
    app.post("/rawat-inap/admisi")
        .acting_as(&tamu)
        .json(json!({ "pendaftaran_id": "1", "tempat_tidur_id": "1" }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Admisi berulang tanpa kegagalan tidak menyisakan peringatan; papan kosongnya konsisten.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_rawat_inap_admisi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("admisi-hening@example.com").await?;
    let (_pasien, kunjungan) = kunjungan_contoh(&app, &pengguna, "Pasien Hening", "3501000000000033").await?;

    app.post("/rawat-inap/admisi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "tempat_tidur_id": master.tidur_a.to_string(),
        }))
        .await
        .assert_redirect()
        .assert_session_missing("error");

    let kosong: i64 = db::query!("SELECT COUNT(*) FROM rawat_inap_tempat_tidurs WHERE status = 'kosong'")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(kosong, 1, "satu tempat tidur tersisa kosong");

    Ok(())
}
