//! Test proses `pelayanan_soap_bidan`: cermin SOAP dokter untuk poli KIA dan penyelesaian
//! kunjungan yang menandai pendaftaran selesai.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{self, base64, buat_kunjungan_poli, form_soap};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: kunjungan poli KIA tampil pada daftar bidan setelah perawat selesai, bidan
/// dipanggil (status bidan 1, perawat final), simpan SOAP, lalu selesai (status 4).
#[laravel::test(app = aplikasi_uji)]
async fn alur_pelayanan_soap_bidan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-soap-bidan-alur@example.com").await?;
    buat_kunjungan_poli("KUNJ00000001", "POLI-K", "BIDAN-1").await?;
    app::modules::pelayanan::tandai_daftar_hadir("KUNJ00000001").await?;

    let daftar = app.get("/pelayanan/soap-bidan").acting_as(&pengguna).await;
    daftar.assert_ok().assert_inertia().has_count("pelayananData.data", 0);

    app::modules::pelayanan::tandai_perawat_selesai("KUNJ00000001").await?;
    let daftar = app.get("/pelayanan/soap-bidan").acting_as(&pengguna).await;
    daftar
        .assert_ok()
        .assert_inertia()
        .has_count("pelayananData.data", 1)
        .equals("pelayananData.data.0.tindakan_button", "panggil");

    let hadir = app
        .get(format!("/api/pelayanan/hadir-bidan/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    hadir
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Pasien dipanggil untuk pemeriksaan bidan" }));
    let (_, perawat, _, bidan) = dukungan::status("KUNJ00000001").await?;
    assert_eq!(bidan, 1);
    assert_eq!(perawat, 3, "bidan hadir memaksa perawat final");

    app.post("/pelayanan/soap-bidan")
        .acting_as(&pengguna)
        .json(form_soap("KUNJ00000001", true))
        .await
        .assert_redirect()
        .assert_session_has("success", "SOAP Bidan berhasil disimpan");

    let selesai = app
        .post(format!("/api/pelayanan/selesai-bidan/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    selesai
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Pasien berhasil diselesaikan" }));
    let (_, _, _, bidan) = dukungan::status("KUNJ00000001").await?;
    assert_eq!(bidan, 4, "pelayanan bidan selesai penuh");

    Ok(())
}

/// Kunjungan di luar poli KIA tidak tampil pada daftar bidan, dan ICD bidan tersimpan satu
/// baris gabungan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_soap_bidan_daftar_poli_kia(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-soap-bidan-isi@example.com").await?;
    let poli_kia = laravel::model::create!(app::modules::master::Poli {
        nama: "Poli Anak KIA".to_owned(),
        kode: "K".to_owned(),
        jenis: "Umum".to_owned(),
    })
    .await?;
    let poli_umum = laravel::model::create!(app::modules::master::Poli {
        nama: "Poli Umum".to_owned(),
        kode: "U".to_owned(),
        jenis: "Umum".to_owned(),
    })
    .await?;
    buat_kunjungan_poli("KUNJ00000001", &poli_kia.id.to_string(), "BIDAN-1").await?;
    buat_kunjungan_poli("KUNJ00000002", &poli_umum.id.to_string(), "DOKTER-1").await?;
    app::modules::pelayanan::tandai_daftar_hadir("KUNJ00000001").await?;
    app::modules::pelayanan::tandai_perawat_selesai("KUNJ00000001").await?;
    app::modules::pelayanan::tandai_perawat_selesai("KUNJ00000002").await?;

    let daftar = app.get("/pelayanan/soap-bidan").acting_as(&pengguna).await;
    daftar
        .assert_ok()
        .assert_inertia()
        .has_count("pelayananData.data", 1)
        .equals("pelayananData.data.0.nomor_register", "KUNJ00000001");

    app.post("/pelayanan/soap-bidan")
        .acting_as(&pengguna)
        .json(form_soap("KUNJ00000001", true))
        .await
        .assert_redirect();
    assert_eq!(dukungan::hitung("pelayanan_soap_bidans").await?, 1);
    assert_eq!(dukungan::hitung("pelayanan_soap_bidan_icds").await?, 1);

    let periksa = app
        .get(format!("/pelayanan/soap-bidan/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    periksa
        .assert_ok()
        .assert_inertia()
        .has_count("saved_icd10", 1)
        .equals("saved_icd10.0.kode", "G44.1")
        .has_count("obat_saved", 1);

    Ok(())
}

/// Pemeriksaan bidan ditolak bila tahap pendaftaran/perawat belum selesai.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_soap_bidan_tahap_belum_selesai(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-soap-bidan-gagal@example.com").await?;
    buat_kunjungan_poli("KUNJ00000001", "POLI-K", "BIDAN-1").await?;

    let periksa = app
        .get(format!("/pelayanan/soap-bidan/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    periksa
        .assert_redirect()
        .assert_session_has("error", "Tahap pendaftaran/perawat belum selesai");

    Ok(())
}

/// Konfirmasi bidan di halaman yang sama: konfirmasi tersimpan dan selesai bidan tetap penuh.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_soap_bidan_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-soap-bidan-peringatan@example.com").await?;
    buat_kunjungan_poli("KUNJ00000001", "POLI-K", "BIDAN-1").await?;
    app::modules::pelayanan::tandai_perawat_selesai("KUNJ00000001").await?;

    let periksa = app
        .get(format!("/pelayanan/soap-bidan/konfirmasi/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    periksa.assert_ok().assert_inertia().equals("norawat", "KUNJ00000001");

    Ok(())
}

/// Master dropdown diet, HTT, dan penggunaan obat dari modul `master` tersaji pada halaman
/// pemeriksaan bidan seperti halaman dokter.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_soap_bidan_master_dropdown(app: Application) -> laravel::Result<()> {
    use laravel::db::values;

    let pengguna = dukungan::siapkan("pelayanan-soap-bidan-master@example.com").await?;
    buat_kunjungan_poli("KUNJ00000001", "POLI-K", "BIDAN-1").await?;
    app::modules::pelayanan::tandai_daftar_hadir("KUNJ00000001").await?;
    app::modules::pelayanan::tandai_perawat_selesai("KUNJ00000001").await?;

    laravel::db::table("jenis_diets")
        .insert(values! { nama: "Rendah garam" })
        .await?;
    laravel::db::table("makanans").insert(values! { nama: "Buah" }).await?;
    laravel::db::table("penggunaan_obats")
        .insert(values! { nama: "Sesudah makan" })
        .await?;
    laravel::db::table("htt_pemeriksaans")
        .insert(values! { nama_pemeriksaan: "HTT Bidan Uji" })
        .await?;

    let halaman = app
        .get(format!("/pelayanan/soap-bidan/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("jenis_diet.0.nama", "Rendah garam")
        .equals("makanan.0.nama", "Buah")
        .equals("penggunaan_obat.0.nama", "Sesudah makan")
        .equals("htt_pemeriksaan.0.nama_pemeriksaan", "HTT Bidan Uji");

    Ok(())
}
