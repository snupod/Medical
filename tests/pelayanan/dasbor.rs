//! Test proses `pelayanan_dasbor`: dasbor kunjungan, panggilan dokter, pembatalan kunjungan,
//! dan linimasa CPPT.

use app::modules::pelayanan::{self, StatusKunjungan};
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{self, base64};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: dua kunjungan tampil di dasbor hari ini, dokter dipanggil (status dokter 1 dan
/// perawat final), linimasa CPPT berisi riwayat pasien, dan pembatalan menghapus semuanya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_pelayanan_dasbor(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-dasbor-alur@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;
    dukungan::buat_kunjungan("KUNJ00000002").await?;

    let halaman = app.get("/pelayanan").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("pelayananData.data", 2)
        .equals("pelayananData.data.0.nomor_register", "KUNJ00000002")
        .equals("filters.search", "");

    let panggil = app
        .get(format!("/api/pelayanan/hadir-dokter/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    panggil.assert_ok().assert_json(json!({
        "success": true,
        "message": "Pasien dipanggil untuk pemeriksaan dokter",
    }));
    let (_, perawat, dokter, _) = dukungan::status("KUNJ00000001").await?;
    assert_eq!(dokter, 1);
    assert_eq!(perawat, 3, "dokter hadir memaksa perawat final");

    // Riwayat pasien dari modul pasien tampil sebagai linimasa CPPT.
    app::modules::pasien::catat_riwayat(
        None,
        "000001",
        "Budi Santoso",
        &json!({
            "type": "soap_dokter_tambah",
            "no_rawat": "KUNJ00000001",
            "dokter_name": "dr. Uji",
            "klinik_name": "Klinik Uji",
            "data": { "anamnesa": "nyeri kepala", "tensi": "120/80" },
        }),
    )
    .await?;
    let timeline = app
        .get("/api/pelayanan/cppt/timeline/000001")
        .acting_as(&pengguna)
        .await;
    timeline.assert_ok().assert_json(json!({
        "success": true,
        "entries": [{ "profesi": "dokter", "nomor_register": "KUNJ00000001" }],
    }));

    let batal = app
        .delete(format!("/pelayanan/api/batal/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    batal.assert_ok().assert_json(json!({
        "success": true,
        "message": "Data pelayanan berhasil dibatalkan dan dihapus",
    }));
    assert_eq!(dukungan::hitung("pelayanans").await?, 1, "satu kunjungan tersisa");
    let sisa = StatusKunjungan::query()
        .filter(StatusKunjungan::nomor_register.eq("KUNJ00000001"))
        .first()
        .await?
        .expect("status tersisa");
    assert_eq!(
        (
            sisa.status_daftar,
            sisa.status_perawat,
            sisa.status_dokter,
            sisa.status_bidan
        ),
        (0, 0, 0, 0)
    );

    Ok(())
}

/// Pencarian dasbor menemukan kunjungan lewat nomor rekam medis maupun nomor register.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_dasbor_pencarian(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-dasbor-cari@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;
    dukungan::buat_kunjungan("KUNJ00000002").await?;

    let cari = app.get("/pelayanan?search=KUNJ00000002").acting_as(&pengguna).await;
    cari.assert_ok()
        .assert_inertia()
        .has_count("pelayananData.data", 1)
        .equals("pelayananData.data.0.nomor_register", "KUNJ00000002");

    Ok(())
}

/// Pembatalan kunjungan menuntut izin `pelayanan.kunjungan_batal_final`: peran Pendaftaran
/// (tanpa izin itu) ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_dasbor_batal_tanpa_izin(app: Application) -> laravel::Result<()> {
    dukungan::siapkan("pelayanan-dasbor-gagal@example.com").await?;
    let pendaftaran = dukungan::pengguna_peran("Pendaftaran", "pelayanan-dasbor-terbatas@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    app.delete(format!("/pelayanan/api/batal/{}", base64("KUNJ00000001")))
        .acting_as(&pendaftaran)
        .await
        .assert_forbidden();

    Ok(())
}

/// Pembatalan kunjungan tanpa riwayat pasien tetap bersih: linimasa kosong, tidak ada jejak
/// yang nyangkut.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_dasbor_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-dasbor-peringatan@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;
    pelayanan::tandai_perawat_selesai("KUNJ00000001").await?;

    let timeline = app
        .get("/api/pelayanan/cppt/timeline/000001")
        .acting_as(&pengguna)
        .await;
    timeline
        .assert_ok()
        .assert_json(json!({ "success": true, "entries": [] }));

    let batal = app
        .delete(format!("/pelayanan/api/batal/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    batal.assert_ok().assert_json(json!({ "success": true }));
    assert_eq!(dukungan::hitung("pelayanans").await?, 0);

    Ok(())
}
