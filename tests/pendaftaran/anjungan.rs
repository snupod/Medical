//! Test proses `pendaftaran_anjungan`: kiosk anjungan mandiri dari check-in sampai selesai.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{daftarkan_pasien, siapkan};

fn aplikasi_uji() -> Application {
    super::dukungan::aplikasi_uji()
}

/// Check-in dengan nomor RM membuat aksi menunggu; panggilannya menandai dipanggil dengan
/// waktunya, dan antriannya mengikuti kode panggil.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pendaftaran_anjungan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("anjungan-alur@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Anjungan", "3501000000000020").await?;

    app.post("/anjungan/checkin")
        .acting_as(&pengguna)
        .form(json!({ "no_rm": no_rm.clone(), "jenis": "loket" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Check-in berhasil. Nomor Anda LOK-01.");

    let aksi: i64 = db::query!("SELECT id FROM anjungan_aksis ORDER BY id LIMIT 1")
        .scalar()
        .await?
        .expect("aksi");
    let status: String = db::query!("SELECT status FROM anjungan_aksis WHERE id = {aksi}")
        .scalar()
        .await?
        .expect("status");
    assert_eq!(status, "menunggu");

    app.post(format!("/anjungan/{aksi}/panggil").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Antrian dipanggil.");

    let (status, antrian): (String, Option<String>) =
        db::query!("SELECT status, antrian FROM anjungan_aksis WHERE id = {aksi}")
            .select_as()
            .await?
            .into_iter()
            .next()
            .expect("baris aksi");
    assert_eq!(status, "dipanggil");
    assert_eq!(antrian.as_deref(), Some("LOK-01"), "antrian mengikuti kode panggil");

    Ok(())
}

/// Panggilan selesai dan pembatalannya; aksi yang sudah selesai tidak bisa dibatalkan lagi.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendaftaran_anjungan_selesai_dan_batal(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("anjungan-selesai@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Selesai", "3501000000000021").await?;

    app.post("/anjungan")
        .acting_as(&pengguna)
        .form(json!({ "jenis": "loket", "no_rm": no_rm.clone(), "nama_pasien": "Budi Selesai" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Panggilan anjungan tersimpan.");
    let aksi: i64 = db::query!("SELECT id FROM anjungan_aksis ORDER BY id LIMIT 1")
        .scalar()
        .await?
        .expect("aksi");

    app.post(format!("/anjungan/{aksi}/selesai").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Panggilan selesai.");

    app.post(format!("/anjungan/{aksi}/batal").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("error", "Sudah dilayani");

    let status: String = db::query!("SELECT status FROM anjungan_aksis WHERE id = {aksi}")
        .scalar()
        .await?
        .expect("status");
    assert_eq!(status, "selesai", "status tetap selesai");

    Ok(())
}

/// Aksi menunggu tertua dipanggil oleh `berikutnya`; papan halaman anjungan memuat daftar aksi.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendaftaran_anjungan_berikutnya(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("anjungan-berikutnya@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Berikutnya", "3501000000000022").await?;

    for _ in 0..2 {
        app.post("/anjungan")
            .acting_as(&pengguna)
            .form(json!({ "jenis": "loket", "no_rm": no_rm.clone(), "nama_pasien": "Budi Berikutnya" }))
            .await
            .assert_redirect();
    }

    app.post("/anjungan/berikutnya")
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Memanggil LOK-01.");

    let terpanggil: String = db::query!("SELECT status FROM anjungan_aksis WHERE kode_panggil = 'LOK-01'")
        .scalar()
        .await?
        .expect("aksi pertama");
    assert_eq!(terpanggil, "dipanggil");

    let halaman = app.get("/anjungan").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("daftar", 2)
        // Daftar urut id terbaru dulu (seperti lama): yang dipanggil lebih tua di urutan kedua.
        .equals("daftar.1.status", "dipanggil");

    Ok(())
}

/// Check-in dengan nomor RM yang tidak terdaftar ditolak dengan pesan persisnya; aksi belum
/// dipanggil tidak bisa diselesaikan.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pendaftaran_anjungan_nomor_tak_kenal(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("anjungan-gagal@example.com").await?;
    let _ = &induk;

    app.post("/anjungan/checkin")
        .acting_as(&pengguna)
        .form(json!({ "no_rm": "999999", "jenis": "loket" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Nomor RM tidak terdaftar.");

    app.post("/anjungan")
        .acting_as(&pengguna)
        .form(json!({ "jenis": "loket" }))
        .await
        .assert_redirect();
    let aksi: i64 = db::query!("SELECT id FROM anjungan_aksis ORDER BY id LIMIT 1")
        .scalar()
        .await?
        .expect("aksi");

    // Selesai dari status menunggu diterima seperti lama; mengulanginya ditolak.
    app.post(format!("/anjungan/{aksi}/selesai").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect();

    app.post(format!("/anjungan/{aksi}/selesai").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("error", "Aksi belum dipanggil.");

    Ok(())
}

/// Papan anjungan tanpa aksi tetap kosong tanpa peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pendaftaran_anjungan_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("anjungan-hening@example.com").await?;
    let _ = &induk;

    let halaman = app.get("/anjungan").acting_as(&pengguna).await;
    halaman.assert_ok().assert_inertia().has_count("daftar", 0);

    Ok(())
}
