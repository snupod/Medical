//! Test proses `pelayanan_obstetri`: pemeriksaan kehamilan, persalinan dengan cara dari
//! enum, kelahiran bayi wajib lengkap, dan RL 4b membaca rentang tanggalnya.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: pemeriksaan kehamilan → persalinan sectio caesarea → kelahiran bayi, lalu
/// RL 4b menemukannya pada rentang tanggal persalinan.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pelayanan_obstetri(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-obstetri-alur@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "OBS00000001").await?;

    app.post("/pelayanan/obstetri/pemeriksaan")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "usia_gestasi_minggu": 38, "gravidah": 1, "paritas": 0, "posisi_janin": "kepala",
        }))
        .await
        .assert_ok();

    app.post("/pelayanan/obstetri/persalinan")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "cara": "sectio_caesarea",
            "tanggal_persalinan": "2026-12-10 09:30:00",
            "umur_gestasi_minggu": 38,
        }))
        .await
        .assert_ok();
    let persalinan = app::modules::pelayanan::Persalinan::query()
        .filter(app::modules::pelayanan::Persalinan::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("persalinan tersimpan");

    app.post("/pelayanan/obstetri/kelahiran")
        .acting_as(&pengguna)
        .json(json!({
            "persalinan_id": persalinan.id,
            "nama_bayi": "Bayi Uji",
            "jenis_kelamin": "P",
            "berat_gram": 3100, "panjang_cm": 49, "nama_ibu": "Ibu Uji",
        }))
        .await
        .assert_ok();

    let rl4 = app::modules::pelayanan::rl4_kelahiran("2026-12-01", "2026-12-31").await?;
    assert_eq!(rl4.as_array().map(Vec::len), Some(1));
    assert_eq!(rl4[0]["nama_bayi"], "Bayi Uji");
    // Rentang lain tidak menemukannya.
    let kosong = app::modules::pelayanan::rl4_kelahiran("2026-11-01", "2026-11-30").await?;
    assert_eq!(kosong.as_array().map(Vec::len), Some(0));

    Ok(())
}

/// Pemeriksaan kehamilan tersimpan dengan pasiennya dari kunjungan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_obstetri_pemeriksaan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-obstetri-sukses@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "OBS00000002").await?;

    app.post("/pelayanan/obstetri/pemeriksaan")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "usia_gestasi_minggu": 20, "detak_jantung_janin": 140, "catatan": "kehamilan pertama",
        }))
        .await
        .assert_ok();

    let pemeriksaan = app::modules::pelayanan::ObstetriPemeriksaan::query()
        .filter(app::modules::pelayanan::ObstetriPemeriksaan::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("pemeriksaan tersimpan");
    assert_eq!(pemeriksaan.pasien_id, pendaftaran.pasien_id);
    assert_eq!(pemeriksaan.usia_gestasi_minggu, Some(20));

    Ok(())
}

/// Umur gestasi di luar 20–42 minggu ditolak sebelum baris persalinan dibuat.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_obstetri_gestasi_diluar(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-obstetri-gagal@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "OBS00000003").await?;

    app.post("/pelayanan/obstetri/persalinan")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "cara": "spontan",
            "tanggal_persalinan": "2026-12-10 08:00:00",
            "umur_gestasi_minggu": 16,
        }))
        .await
        .assert_status(422)
        .assert_json(json!({ "success": false }));
    assert_eq!(dukungan::hitung("persalinans").await?, 0);

    Ok(())
}

/// Kelahiran tanpa nama bayi ditolak; cara persalinan yang asing ditolak di domain.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_obstetri_kelahiran_bolong(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-obstetri-peringatan@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "OBS00000004").await?;
    app.post("/pelayanan/obstetri/persalinan")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "cara": "spontan",
            "tanggal_persalinan": "2026-12-10 08:00:00",
            "umur_gestasi_minggu": 39,
        }))
        .await
        .assert_ok();
    let persalinan = app::modules::pelayanan::Persalinan::query()
        .filter(app::modules::pelayanan::Persalinan::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("persalinan tersimpan");

    app.post("/pelayanan/obstetri/kelahiran")
        .acting_as(&pengguna)
        .json(json!({
            "persalinan_id": persalinan.id,
            "nama_bayi": "",
            "jenis_kelamin": "L",
        }))
        .await
        .assert_status(422)
        .assert_json_path("errors.nama_bayi.0", "The nama bayi field is required.");
    assert_eq!(dukungan::hitung("kelahirans").await?, 0);

    // Cara persalinan di luar enum ditolak di domain (aturan murni, tanpa database).
    assert!(!app::modules::pelayanan::domain::cara_persalinan_sah("weddell"));

    Ok(())
}
