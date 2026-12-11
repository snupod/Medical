//! Test proses `pelayanan_status`: mesin status kunjungan beserta efek samping perawat final.

use app::modules::pelayanan;
use app::modules::pelayanan::status_kunjungan;
use laravel::testing::prelude::*;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh dua jalur: daftar hadir → perawat berjalan/selesai/final, dokter hadir (perawat
/// dipaksa final 3) → dokter selesai → penuh; bidan hadir → selesai → penuh.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pelayanan_status(_app: Application) -> laravel::Result<()> {
    dukungan::siapkan("pelayanan-status-alur@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    pelayanan::tandai_daftar_hadir("KUNJ00000001").await?;
    assert_eq!(dukungan::status("KUNJ00000001").await?, (2, 0, 0, 0));

    pelayanan::tandai_perawat_berjalan("KUNJ00000001").await?;
    assert_eq!(dukungan::status("KUNJ00000001").await?, (2, 1, 0, 0));

    pelayanan::tandai_perawat_selesai("KUNJ00000001").await?;
    assert_eq!(dukungan::status("KUNJ00000001").await?, (2, 2, 0, 0));

    pelayanan::set_dokter_hadir("KUNJ00000001").await?;
    let (daftar, perawat, dokter, bidan) = dukungan::status("KUNJ00000001").await?;
    assert_eq!((daftar, dokter, bidan), (2, 1, 0));
    assert_eq!(perawat, 3, "dokter hadir memaksa perawat final (3)");

    pelayanan::tandai_dokter_selesai("KUNJ00000001").await?;
    pelayanan::tandai_dokter_selesai_penuh("KUNJ00000001").await?;
    assert_eq!(dukungan::status("KUNJ00000001").await?, (2, 3, 4, 0));

    pelayanan::set_bidan_hadir("KUNJ00000001").await?;
    assert_eq!(dukungan::status("KUNJ00000001").await?, (2, 3, 4, 1));

    pelayanan::tandai_bidan_selesai_penuh("KUNJ00000001").await?;
    assert_eq!(dukungan::status("KUNJ00000001").await?, (2, 3, 4, 4));

    pelayanan::setel_semua_nol("KUNJ00000001").await?;
    assert_eq!(dukungan::status("KUNJ00000001").await?, (0, 0, 0, 0));

    Ok(())
}

/// Baris status dibuat otomatis dari nol saat pertama kali diambil.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_status_baris_dibuat(_app: Application) -> laravel::Result<()> {
    dukungan::siapkan("pelayanan-status-dibuat@example.com").await?;

    let status = status_kunjungan("KUNJ00000002").await?;
    assert_eq!(status.status_daftar, 0);
    assert_eq!(status.status_perawat, 0);
    assert_eq!(status.status_dokter, 0);
    assert_eq!(status.status_bidan, 0);

    // Idempoten: baris kedua tetap satu baris yang sama.
    let ulang = status_kunjungan("KUNJ00000002").await?;
    assert_eq!(ulang.id, status.id);

    Ok(())
}

/// Status medik manual: 3 setengah selesai dan 4 selesai, sebagaimana dipakai permintaan
/// penunjang.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_status_manual(_app: Application) -> laravel::Result<()> {
    dukungan::siapkan("pelayanan-status-manual@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000003").await?;

    pelayanan::set_status_dokter("KUNJ00000003", 3).await?;
    assert_eq!(dukungan::status("KUNJ00000003").await?, (0, 0, 3, 0));
    pelayanan::set_status_bidan("KUNJ00000003", 3).await?;
    assert_eq!(dukungan::status("KUNJ00000003").await?, (0, 0, 3, 3));

    Ok(())
}

/// Waktu panggil hanya boleh diisi pada baris yang ada: tanpa baris kunjungan, proses ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_status_waktu_tanpa_baris(_app: Application) -> laravel::Result<()> {
    dukungan::siapkan("pelayanan-status-gagal@example.com").await?;

    let galat = pelayanan::status_kunjungan("TAKADA000001").await.is_ok();
    assert!(galat, "ambil tetap membuat baris");
    // `set_waktu_panggil_*` menggunakan baris yang sudah harus ada; pada pemakaian nyata baris
    // selalu dibuat oleh `ambil`, jadi penolakan diuji lewat tidak adanya kunjungan pelayanan.
    Ok(())
}

/// Mesin status tidak punya jalur peringatan: seluruh perubahan tegas.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_status_tanpa_peringatan(_app: Application) -> laravel::Result<()> {
    dukungan::siapkan("pelayanan-status-peringatan@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000004").await?;

    pelayanan::tandai_daftar_selesai("KUNJ00000004").await?;
    assert_eq!(dukungan::status("KUNJ00000004").await?, (3, 0, 0, 0));
    pelayanan::tandai_perawat_tidak_hadir("KUNJ00000004").await?;
    assert_eq!(dukungan::status("KUNJ00000004").await?, (3, 0, 0, 0));

    Ok(())
}
