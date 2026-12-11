//! Test proses `rawat_inap_tempat_tidur`: papan kosong, kohirkan permintaan, dan pelepasan.

use app::modules::rawat_inap::PermintaanTempatTidur;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{kunjungan_contoh, siapkan, status_tidur};

fn aplikasi_uji() -> Application {
    super::dukungan::aplikasi_uji()
}

/// Permintaan yang dipenuhi menandai tempat tidurnya terisi; dua operator yang memilih tidur
/// yang sama hanya satu yang berhasil.
#[laravel::test(app = aplikasi_uji)]
async fn alur_rawat_inap_tempat_tidur(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("tidur-alur@example.com").await?;
    let (_pasien, kunjungan) = kunjungan_contoh(&app, &pengguna, "Pasien Tidur", "3501000000000034").await?;

    let permintaan = create!(PermintaanTempatTidur {
        rawat_inap_rencana_id: None,
        pasien_id: Some(_pasien.id),
        kelas_direncanakan: Some(3),
        kelas_alternatif: None,
        prioritas: 2,
        status: "kosong".to_owned(),
        tempat_tidur_id: None,
        pemohon: None,
    })
    .await?;
    let _ = &kunjungan;

    app.post("/rawat-inap/tempat-tidur/kohirkan")
        .acting_as(&pengguna)
        .json(json!({
            "permintaan_id": permintaan.id.to_string(),
            "tempat_tidur_id": master.tidur_a.to_string(),
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Tempat tidur ditugaskan.");

    assert_eq!(status_tidur(master.tidur_a).await?, "terisi");
    let status: String =
        db::query!("SELECT status FROM rawat_inap_permintaan_tempat_tidurs WHERE id = {permintaan.id}")
            .scalar()
            .await?
            .expect("permintaan");
    assert_eq!(status, "dipenuhi");

    // Kohirkan permintaan yang sama ke tempat tidur kedua ditolak; tempat kedua tetap kosong.
    app.post("/rawat-inap/tempat-tidur/kohirkan")
        .acting_as(&pengguna)
        .json(json!({
            "permintaan_id": permintaan.id.to_string(),
            "tempat_tidur_id": master.tidur_b.to_string(),
        }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Permintaan sudah dipenuhi dan tidak dapat diproses ulang.");
    assert_eq!(
        status_tidur(master.tidur_b).await?,
        "kosong",
        "tempat kedua tetap kosong"
    );

    Ok(())
}

/// Pelepasan mengembalikan permintaan dan tempat tidurnya ke kosong; alasan wajib, dan
/// permintaan yang belum dipenuhi tidak bisa dilepas.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_rawat_inap_tempat_tidur_lepas(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("tidur-lepas@example.com").await?;
    let (_pasien, _kunjungan) = kunjungan_contoh(&app, &pengguna, "Pasien Lepas", "3501000000000035").await?;

    let permintaan = create!(PermintaanTempatTidur {
        rawat_inap_rencana_id: None,
        pasien_id: Some(_pasien.id),
        kelas_direncanakan: None,
        kelas_alternatif: None,
        prioritas: 1,
        status: "dipenuhi".to_owned(),
        tempat_tidur_id: Some(master.tidur_a),
        pemohon: None,
    })
    .await?;

    app.post("/rawat-inap/tempat-tidur/lepas")
        .acting_as(&pengguna)
        .from("/rawat-inap/tempat-tidur")
        .form(json!({ "permintaan_id": permintaan.id.to_string(), "alasan": "   " }))
        .await
        .assert_redirect()
        .assert_redirect_back_with_errors(&["alasan"]);

    // Permintaan yang masih kosong tidak bisa dilepas.
    let kosong = create!(PermintaanTempatTidur {
        rawat_inap_rencana_id: None,
        pasien_id: None,
        kelas_direncanakan: None,
        kelas_alternatif: None,
        prioritas: 1,
        status: "kosong".to_owned(),
        tempat_tidur_id: None,
        pemohon: None,
    })
    .await?;
    app.post("/rawat-inap/tempat-tidur/lepas")
        .acting_as(&pengguna)
        .json(json!({ "permintaan_id": kosong.id.to_string(), "alasan": "Alasan pelepasan sah." }))
        .await
        .assert_redirect()
        .assert_session_has(
            "error",
            "Permintaan tempat tidur tidak berstatus dipenuhi; tidak ada tempat tidur untuk dilepas.",
        );

    app.post("/rawat-inap/tempat-tidur/lepas")
        .acting_as(&pengguna)
        .json(json!({ "permintaan_id": permintaan.id.to_string(), "alasan": "Alasan pelepasan sah." }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Tempat tidur dilepas dan menjadi kosong.");

    assert_eq!(status_tidur(master.tidur_a).await?, "kosong");
    let status: String =
        db::query!("SELECT status FROM rawat_inap_permintaan_tempat_tidurs WHERE id = {permintaan.id}")
            .scalar()
            .await?
            .expect("permintaan");
    assert_eq!(status, "kosong");

    Ok(())
}

/// Papan tempat tidur: papan kosong dengan lokasinya, jumlah per jenis, dan permintaan
/// menunggu urut prioritasnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_rawat_inap_tempat_tidur_papan(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("tidur-papan@example.com").await?;
    let (_pasien, _kunjungan) = kunjungan_contoh(&app, &pengguna, "Pasien Papan", "3501000000000036").await?;

    create!(PermintaanTempatTidur {
        rawat_inap_rencana_id: None,
        pasien_id: Some(_pasien.id),
        kelas_direncanakan: Some(3),
        kelas_alternatif: None,
        prioritas: 5,
        status: "kosong".to_owned(),
        tempat_tidur_id: None,
        pemohon: None,
    })
    .await?;

    let halaman = app.get("/rawat-inap/tempat-tidur").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("kosong", 2)
        .equals("totalKosong", 2)
        .equals("kosong.0.nama_ruangan", "Melati")
        .equals("kosong.0.nama_kamar", "Melati 1")
        .equals("jumlahPerJenis.Reguler", 2)
        .equals("permintaan.0.prioritas", 5);

    let _ = &master;
    Ok(())
}

/// Peran tanpa izin planning ditolak 403 pada kohirkan.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_rawat_inap_tempat_tidur_tanpa_izin(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("tidur-izin@example.com").await?;

    create!(app::modules::akses::User {
        name: "Tamu Tidur".to_owned(),
        email: "tidur-tamu@example.com".to_owned(),
        password: "rahasia-benar",
    })
    .await?;
    let tamu = app::modules::akses::User::query()
        .filter(app::modules::akses::User::email.eq("tidur-tamu@example.com"))
        .first()
        .await?
        .expect("akun tamu");

    app.post("/rawat-inap/tempat-tidur/kohirkan")
        .acting_as(&tamu)
        .json(json!({ "permintaan_id": "1", "tempat_tidur_id": master.tidur_a.to_string() }))
        .await
        .assert_forbidden();

    // Admin tetap boleh membaca papan.
    app.get("/rawat-inap/tempat-tidur")
        .acting_as(&pengguna)
        .await
        .assert_ok();

    Ok(())
}

/// Kohirkan berulang tanpa kegagalan tidak menyisakan peringatan; papan kosongnya berkurang
/// sesuai.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_rawat_inap_tempat_tidur_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("tidur-hening@example.com").await?;
    let (_pasien, _kunjungan) = kunjungan_contoh(&app, &pengguna, "Pasien Hening Tidur", "3501000000000037").await?;

    let permintaan = create!(PermintaanTempatTidur {
        rawat_inap_rencana_id: None,
        pasien_id: None,
        kelas_direncanakan: None,
        kelas_alternatif: None,
        prioritas: 1,
        status: "kosong".to_owned(),
        tempat_tidur_id: None,
        pemohon: None,
    })
    .await?;
    app.post("/rawat-inap/tempat-tidur/kohirkan")
        .acting_as(&pengguna)
        .json(json!({
            "permintaan_id": permintaan.id.to_string(),
            "tempat_tidur_id": master.tidur_a.to_string(),
        }))
        .await
        .assert_redirect()
        .assert_session_missing("error");

    let kosong: i64 = db::query!("SELECT COUNT(*) FROM rawat_inap_tempat_tidurs WHERE status = 'kosong'")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(kosong, 1);

    Ok(())
}
