//! Test proses `pelayanan_permintaan`: simpan/perbarui permintaan dan data cetaknya.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{self, base64};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: permintaan radiologi membawa dokter ke setengah selesai (3), surat sakit ke
/// selesai (4), dan data cetak menampilkan permintaannya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pelayanan_permintaan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-permintaan-alur@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    app.post("/pelayanan/permintaan")
        .acting_as(&pengguna)
        .json(json!({
            "nomor_register": "KUNJ00000001",
            "jenis_permintaan": "radiologi",
            "detail_permintaan": { "pemeriksaan": "toraks" },
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Permintaan berhasil disimpan");
    let (_, _, dokter, _) = dukungan::status("KUNJ00000001").await?;
    assert_eq!(dokter, 3, "radiologi menunggu konfirmasi (3)");

    app.post("/pelayanan/permintaan")
        .acting_as(&pengguna)
        .form(json!({ "nomor_register": "KUNJ00000001", "jenis_permintaan": "surat_sakit" }))
        .await
        .assert_redirect();
    let (_, _, dokter, _) = dukungan::status("KUNJ00000001").await?;
    assert_eq!(dokter, 4, "surat menandai selesai");

    let cetak = app
        .get(format!("/api/pelayanan/cetak-data/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    cetak.assert_ok().assert_json(json!({
        "success": true,
        "data": [
            { "jenis_permintaan": "surat_sakit" },
            { "jenis_permintaan": "radiologi" },
        ],
    }));

    Ok(())
}

/// Permintaan diperbarui: jenis berubah dan status medik dihitung ulang; jejak cetak ditandai
/// printed lalu dihapus.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_permintaan_perbarui_dan_cetak(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-permintaan-perbarui@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    app.post("/pelayanan/permintaan")
        .acting_as(&pengguna)
        .form(json!({ "nomor_register": "KUNJ00000001", "jenis_permintaan": "laboratorium" }))
        .await
        .assert_redirect();
    app.put(format!("/pelayanan/permintaan/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .form(json!({ "jenis_permintaan": "skdp" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Permintaan berhasil diperbarui");
    let (_, _, dokter, _) = dukungan::status("KUNJ00000001").await?;
    assert_eq!(dokter, 4, "skdp menandai selesai");

    let cetak = app
        .post("/api/pelayanan/permintaan/store")
        .acting_as(&pengguna)
        .json(json!({ "nomor_register": "KUNJ00000001", "jenis_permintaan": "radiologi" }))
        .await;
    cetak
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Permintaan berhasil disimpan" }));

    Ok(())
}

/// Jenis permintaan di luar daftar ditolak validasi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_permintaan_jenis_tak_dikenal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-permintaan-gagal@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    app.post("/pelayanan/permintaan")
        .acting_as(&pengguna)
        .form(json!({ "nomor_register": "KUNJ00000001", "jenis_permintaan": "jenis_lain" }))
        .await
        .assert_invalid(&["jenis_permintaan"]);
    assert_eq!(dukungan::hitung("pelayanan_permintaans").await?, 0);

    Ok(())
}

/// Status yang sudah di tujuan tidak dikirim ulang ke titik kait antrean: permintaan kedua
/// dengan jenis berbeda yang tujuannya sama tidak mengubah status lagi.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_permintaan_status_tetap(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-permintaan-peringatan@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    app.post("/pelayanan/permintaan")
        .acting_as(&pengguna)
        .form(json!({ "nomor_register": "KUNJ00000001", "jenis_permintaan": "surat_sehat" }))
        .await
        .assert_redirect();
    let (_, _, dokter, bidan) = dukungan::status("KUNJ00000001").await?;
    assert_eq!((dokter, bidan), (4, 0));

    app.post("/pelayanan/permintaan")
        .acting_as(&pengguna)
        .form(json!({ "nomor_register": "KUNJ00000001", "jenis_permintaan": "surat_kematian" }))
        .await
        .assert_redirect();
    let (_, _, dokter, bidan) = dukungan::status("KUNJ00000001").await?;
    assert_eq!((dokter, bidan), (4, 0), "status tidak berubah lagi");

    Ok(())
}
