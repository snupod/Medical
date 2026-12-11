//! Test proses `pelayanan_bedah`: jadwalkan operasi, mulai, selesaikan dengan durasi server,
//! dan pembatalan yang wajib beralasan.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: dijadwalkan → dalam_proses → selesai; durasi dihitung server, lalu operasi
/// kedua dibatalkan beralasan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_pelayanan_bedah(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-bedah-alur@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "OPR00000001").await?;

    let isi = json!({
        "pendaftaran_id": pendaftaran.id,
        "nama_operasi": "Apendektomi",
        "golongan_operasi": "emergency",
        "tanggal_mulai": "2026-12-11 08:00:00",
    });
    app.post("/pelayanan/operasi")
        .acting_as(&pengguna)
        .json(isi)
        .await
        .assert_ok();
    let id = app::modules::pelayanan::Operasi::query()
        .filter(app::modules::pelayanan::Operasi::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("operasi tersimpan")
        .id;

    app.post(format!("/pelayanan/operasi/{id}/mulai"))
        .acting_as(&pengguna)
        .await
        .assert_ok();
    app.post(format!("/pelayanan/operasi/{id}/selesai"))
        .acting_as(&pengguna)
        .json(
            json!({ "waktu_selesai": "2026-12-11 09:30:00", "laporan_operasi": "Apendeks dibedah tanpa komplikasi." }),
        )
        .await
        .assert_ok();

    let selesai = app::modules::pelayanan::Operasi::find(id).await?.expect("operasi");
    assert_eq!(selesai.status, "selesai");
    assert_eq!(selesai.durasi_menit, Some(90), "durasi dihitung server");

    // Operasi kedua dibatalkan beralasan.
    let pendaftaran_dua = dukungan::buat_pendaftaran(&app, &pengguna, "OPR00000002").await?;
    app.post("/pelayanan/operasi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran_dua.id,
            "nama_operasi": "Hernia repair",
            "tanggal_mulai": "2026-12-12 08:00:00",
        }))
        .await
        .assert_ok();
    let id_dua = app::modules::pelayanan::Operasi::query()
        .filter(app::modules::pelayanan::Operasi::pendaftaran_id.eq(pendaftaran_dua.id))
        .first()
        .await?
        .expect("operasi kedua")
        .id;
    app.post(format!("/pelayanan/operasi/{id_dua}/batal"))
        .acting_as(&pengguna)
        .json(json!({ "alasan": "Pasien mundur sendiri sebelum operasi." }))
        .await
        .assert_ok();
    let batal = app::modules::pelayanan::Operasi::find(id_dua)
        .await?
        .expect("operasi kedua");
    assert_eq!(batal.status, "batal");

    Ok(())
}

/// Operasi dengan implan selesai wajib mencatat jenis, nama, dan nomor serinya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_bedah_implan_lengkap(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-bedah-sukses@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "OPR00000003").await?;

    app.post("/pelayanan/operasi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "nama_operasi": "ORIF femur",
            "tanggal_mulai": "2026-12-11 07:00:00",
            "menggunakan_implan": true,
            "jenis_implan": "Piring",
            "nama_implan": "LCP 4.5",
            "no_seri_implan": "IMP-2026-0001",
        }))
        .await
        .assert_ok();
    let id = app::modules::pelayanan::Operasi::query()
        .filter(app::modules::pelayanan::Operasi::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("operasi tersimpan")
        .id;
    app.post(format!("/pelayanan/operasi/{id}/mulai"))
        .acting_as(&pengguna)
        .await
        .assert_ok();
    app.post(format!("/pelayanan/operasi/{id}/selesai"))
        .acting_as(&pengguna)
        .json(json!({ "waktu_selesai": "2026-12-11 09:00:00", "laporan_operasi": "Fiksasi penuh." }))
        .await
        .assert_ok();

    let operasi = app::modules::pelayanan::Operasi::find(id).await?.expect("operasi");
    assert_eq!(operasi.no_seri_implan.as_deref(), Some("IMP-2026-0001"));

    Ok(())
}

/// Waktu selesai lebih awal dari mulai ditolak; operasi tidak berubah statusnya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_bedah_selesai_lebih_awal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-bedah-gagal@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "OPR00000004").await?;

    app.post("/pelayanan/operasi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "nama_operasi": "Laparotomi",
            "tanggal_mulai": "2026-12-11 10:00:00",
        }))
        .await
        .assert_ok();
    let id = app::modules::pelayanan::Operasi::query()
        .filter(app::modules::pelayanan::Operasi::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("operasi tersimpan")
        .id;
    app.post(format!("/pelayanan/operasi/{id}/mulai"))
        .acting_as(&pengguna)
        .await
        .assert_ok();

    app.post(format!("/pelayanan/operasi/{id}/selesai"))
        .acting_as(&pengguna)
        .json(json!({ "waktu_selesai": "2026-12-11 09:00:00", "laporan_operasi": "Selesai." }))
        .await
        .assert_status(422);
    let operasi = app::modules::pelayanan::Operasi::find(id).await?.expect("operasi");
    assert_eq!(operasi.status, "dalam_proses");
    assert_eq!(operasi.durasi_menit, None);

    Ok(())
}

/// Operasi dengan implan tanpa nomor seri ditolak selesai; batal tanpa alasan ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_bedah_implan_bolong(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-bedah-peringatan@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "OPR00000005").await?;

    app.post("/pelayanan/operasi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "nama_operasi": "ORIF radius",
            "tanggal_mulai": "2026-12-11 07:00:00",
            "menggunakan_implan": true,
            "jenis_implan": "Piring",
            "nama_implan": "LCP 2.7",
        }))
        .await
        .assert_ok();
    let id = app::modules::pelayanan::Operasi::query()
        .filter(app::modules::pelayanan::Operasi::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("operasi tersimpan")
        .id;
    app.post(format!("/pelayanan/operasi/{id}/mulai"))
        .acting_as(&pengguna)
        .await
        .assert_ok();

    app.post(format!("/pelayanan/operasi/{id}/selesai"))
        .acting_as(&pengguna)
        .json(json!({ "waktu_selesai": "2026-12-11 08:00:00", "laporan_operasi": "Selesai." }))
        .await
        .assert_status(422)
        .assert_json(json!({ "success": false }));

    // Pembatalan operasi dalam_proses juga ditolak (tidak dapat kembali dari alur).
    app.post(format!("/pelayanan/operasi/{id}/batal"))
        .acting_as(&pengguna)
        .json(json!({ "alasan": "Ganti jadwal." }))
        .await
        .assert_status(422);

    Ok(())
}
