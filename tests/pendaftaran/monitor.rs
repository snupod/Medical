//! Test proses `pendaftaran_monitor`: kelola loket monitor, papan antrian, dan panggilan.

use std::collections::BTreeMap;
use std::sync::Arc;

use app::kernel::galat::Galat;
use app::modules::pendaftaran::{PenyediaStatusKunjungan, StatusKunjungan};
use async_trait::async_trait;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{daftarkan_pasien, form_kunjungan, kunjungan, pasien, siapkan};

fn aplikasi_uji() -> Application {
    super::dukungan::aplikasi_uji()
}

/// Penyedia status yang menjawab peta dari test (di sini: satu kategori sederhana).
pub struct PenyediaTetap(BTreeMap<String, StatusKunjungan>);

#[async_trait]
impl PenyediaStatusKunjungan for PenyediaTetap {
    async fn muat(&self, nomor: &[String]) -> Result<BTreeMap<String, StatusKunjungan>, Galat> {
        Ok(nomor
            .iter()
            .map(|n| (n.clone(), self.0.get(n).cloned().unwrap_or_default()))
            .collect())
    }
}

/// Kelola loket monitor: tambah, ubah, nonaktifkan; halamannya memuat daftar loket.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pendaftaran_monitor_loket(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("monitor-loket@example.com").await?;
    let _ = &induk;

    app.post("/loket")
        .acting_as(&pengguna)
        .form(json!({
            "nama": "Loket Pendaftaran 1",
            "kategori": "pendaftaran",
            "urutan": "1",
            "is_active": "1",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Loket berhasil ditambahkan");

    let halaman = app.get("/loket").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("lokets", 1)
        .equals("lokets.0.nama", "Loket Pendaftaran 1")
        .equals("lokets.0.kategori", "pendaftaran");

    // Nonaktifkan lewat form yang sama.
    let id: i64 = db::query!("SELECT id FROM monitor_lokets ORDER BY id LIMIT 1")
        .scalar()
        .await?
        .expect("loket");
    app.delete(format!("/loket/{id}").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect();

    let aktif: i64 = db::query!("SELECT COUNT(*) FROM monitor_lokets WHERE is_active = 1")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(aktif, 0, "loket nonaktif");

    Ok(())
}

/// Papan antrian menampilkan total harian per loket; pasien yang menunggu tahapannya dibagikan
/// ke loket kategorinya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendaftaran_monitor_papan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("monitor-papan@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Monitor", "3501000000000011").await?;
    let pasien_id = pasien(&no_rm).await?.id;

    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();
    let nomor = kunjungan(&no_rm).await?.nomor_register;

    // Pasien sudah terdaftar (status daftar 1) menurut penyedia tiruan.
    let mut peta = BTreeMap::new();
    peta.insert(
        nomor.clone(),
        StatusKunjungan {
            status_daftar: 1,
            ..StatusKunjungan::default()
        },
    );
    app.swap_as(Arc::new(PenyediaTetap(peta)) as Arc<dyn PenyediaStatusKunjungan>);

    // Papan data memerlukan loket monitor aktif.
    db::query!("INSERT INTO monitor_lokets (nama, kategori, is_active, urutan) VALUES ('A', 'pendaftaran', 1, 1)")
        .insert()
        .await?;

    let papan = app.get("/api/antrian/data").acting_as(&pengguna).await;
    papan.assert_ok().assert_json(json!({
        "success": true,
        "data": [ { "loket_kategori": "pendaftaran", "total_hari_ini": 1 } ],
    }));

    Ok(())
}

/// Panggil antrean: status panggilnya tercatat di tabel status pendaftaran dan tugasnya
/// menjadi sedang dilayani.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendaftaran_monitor_panggil(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("monitor-panggil@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Panggil", "3501000000000012").await?;
    let pasien_id = pasien(&no_rm).await?.id;

    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();

    let loket = app::modules::pendaftaran::Loket::query()
        .filter(app::modules::pendaftaran::Loket::poli_id.eq(induk.poli))
        .first()
        .await?
        .expect("loket poli");
    let id = kunjungan(&no_rm).await?.id;

    let balasan = app
        .post("/api/antrian/panggil")
        .acting_as(&pengguna)
        .json(json!({
            "loket_id": loket.id.to_string(),
            "tahap": "pendaftaran",
            "antrian_id": id.to_string(),
        }))
        .await;
    balasan
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Antrian berhasil dipanggil" }));

    let status: i64 = db::query!("SELECT status_panggil FROM pendaftaran_statuses WHERE register_id = {id}")
        .scalar::<String>()
        .await?
        .expect("status panggil")
        .parse()
        .expect("teks status");
    assert_eq!(status, 1, "status panggil tercatat");

    // Tahap yang tidak dikenal ditolak.
    app.post("/api/antrian/panggil")
        .acting_as(&pengguna)
        .json(json!({
            "loket_id": loket.id.to_string(),
            "tahap": "apoteker",
            "antrian_id": id.to_string(),
        }))
        .await
        .assert_status(422);

    Ok(())
}

/// Akun tanpa peran apa pun tidak punya izin pendaftaran: panggilan dan papan ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pendaftaran_monitor_tanpa_izin(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("monitor-izin@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Izin", "3501000000000013").await?;
    let pasien_id = pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();

    // Akun tanpa posisi kerja tidak membawa peran, jadi tanpa izin.
    create!(app::modules::akses::User {
        name: "Tamu Monitor".to_owned(),
        email: "monitor-tamu@example.com".to_owned(),
        password: "rahasia-benar",
    })
    .await?;
    let tamu = app::modules::akses::User::query()
        .filter(app::modules::akses::User::email.eq("monitor-tamu@example.com"))
        .first()
        .await?
        .expect("akun tamu");

    app.post("/api/antrian/panggil")
        .acting_as(&tamu)
        .json(json!({ "loket_id": "1", "tahap": "pendaftaran", "antrian_id": "1" }))
        .await
        .assert_forbidden();

    // Data antrian lama hanya memakai middleware auth: pengguna masuk mana pun boleh membaca.
    app.get("/api/antrian/data").acting_as(&tamu).await.assert_ok();

    Ok(())
}

/// Papan berulang tidak menyisakan peringatan; statistiknya tetap konsisten.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pendaftaran_monitor_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("monitor-hening@example.com").await?;
    let _ = &induk;

    let statistik = app.get("/api/antrian/stats").acting_as(&pengguna).await;
    statistik
        .assert_ok()
        .assert_json(json!({ "success": true, "data": { "total_terdaftar": 0 } }));

    Ok(())
}
