//! Test proses `pelayanan_so_perawat`: daftar, pemeriksaan, simpan idempoten, perbarui, dan
//! konfirmasi hadir pasien.

use app::modules::pelayanan::SoPerawat;
use laravel::testing::prelude::*;

use super::dukungan::{self, base64, form_so};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: hadir (daftar 3, perawat 1), simpan SO (perawat 2), halaman pemeriksaan berisi
/// baris SO, lalu perbarui (riwayat edit tercatat).
#[laravel::test(app = aplikasi_uji)]
async fn alur_pelayanan_so_perawat(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-so-alur@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    let hadir = app
        .get(format!("/api/pelayanan/hadir/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    hadir
        .assert_ok()
        .assert_json_path("success", true)
        .assert_json_path("message", "Status pasien berhasil diupdate ke hadir perawat");
    assert_eq!(dukungan::status("KUNJ00000001").await?, (3, 1, 0, 0));

    app.post("/pelayanan/so-perawat")
        .acting_as(&pengguna)
        .form(form_so("KUNJ00000001"))
        .await
        .assert_redirect()
        .assert_session_has("success", "SO Perawat berhasil disimpan");
    assert_eq!(dukungan::status("KUNJ00000001").await?, (3, 2, 0, 0));
    assert_eq!(dukungan::hitung("pelayanan_so_perawats").await?, 1);

    let periksa = app
        .get(format!("/pelayanan/so-perawat/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    periksa
        .assert_ok()
        .assert_inertia()
        .equals("pelayanan.nomor_register", "KUNJ00000001")
        .equals("norawat", "KUNJ00000001")
        .equals("so_perawat.tensi", "120/80");

    app.put(format!("/pelayanan/so-perawat/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .form(form_so("KUNJ00000001"))
        .await
        .assert_redirect()
        .assert_session_has("success", "SO Perawat berhasil diperbarui");

    Ok(())
}

/// Simpan idempoten: kolom yang sudah terisi tidak ditimpa, kolom kosong tetap diisi.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_so_perawat_idempoten(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-so-idempoten@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    app.post("/pelayanan/so-perawat")
        .acting_as(&pengguna)
        .form(form_so("KUNJ00000001"))
        .await
        .assert_redirect();
    let so = SoPerawat::query()
        .filter(SoPerawat::no_rawat.eq("KUNJ00000001"))
        .first()
        .await?
        .expect("baris SO ada");

    // Simpan ulang dengan nilai berbeda: nilai lama yang sudah terisi tidak berubah.
    let mut isi = form_so("KUNJ00000001");
    isi["suhu"] = "39.0".into();
    app.post("/pelayanan/so-perawat")
        .acting_as(&pengguna)
        .form(isi)
        .await
        .assert_redirect();
    let ulang = SoPerawat::query()
        .filter(SoPerawat::no_rawat.eq("KUNJ00000001"))
        .first()
        .await?
        .expect("baris SO ada");
    assert_eq!(ulang.id, so.id, "tetap satu baris");
    assert_eq!(ulang.suhu.as_deref(), Some("36.7"), "nilai lama tidak ditimpa");

    Ok(())
}

/// Simpan tanpa `no_rawat` ditolak validasi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_so_perawat_tanpa_no_rawat(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-so-gagal@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    let mut isi = form_so("KUNJ00000001");
    isi["no_rawat"] = "".into();
    app.post("/pelayanan/so-perawat")
        .acting_as(&pengguna)
        .form(isi)
        .await
        .assert_invalid(&["no_rawat"]);

    assert_eq!(dukungan::hitung("pelayanan_so_perawats").await?, 0);

    Ok(())
}

/// Hadir pada kunjungan yang tidak ada dijawab gagal, dan status pendaftaran tidak naik.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_so_perawat_hadir_tanpa_kunjungan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-so-peringatan@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    let hadir = app
        .get(format!("/api/pelayanan/hadir/{}", base64("TAKADA000001")))
        .acting_as(&pengguna)
        .await;
    hadir
        .assert_json_path("success", false)
        .assert_json_path("message", "Data pelayanan tidak ditemukan");
    assert_eq!(
        dukungan::hitung("pelayanan_statuses").await?,
        1,
        "hanya baris kunjungan asli"
    );

    Ok(())
}
