//! Test proses `pelayanan_soap_dokter`: daftar, pemeriksaan, simpan/perbarui dengan resep,
//! tindakan, ICD, odontogram, penyelesaian, dan konfirmasi berkas.

use laravel::testing::prelude::*;
use serde_json::{Value, json};

use super::dukungan::{self, base64, form_soap};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: daftar hanya kunjungan di luar poli KIA dengan perawat selesai, pemeriksaan
/// menandai dokter berjalan, simpan lengkap, lalu selesai (status 4).
#[laravel::test(app = aplikasi_uji)]
async fn alur_pelayanan_soap_dokter(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-soap-dokter-alur@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;
    app::modules::pelayanan::tandai_daftar_hadir("KUNJ00000001").await?;

    let daftar = app.get("/pelayanan/soap-dokter").acting_as(&pengguna).await;
    daftar.assert_ok().assert_inertia().has_count("pelayananData.data", 0);

    app::modules::pelayanan::tandai_perawat_selesai("KUNJ00000001").await?;
    let daftar = app.get("/pelayanan/soap-dokter").acting_as(&pengguna).await;
    daftar
        .assert_ok()
        .assert_inertia()
        .has_count("pelayananData.data", 1)
        .equals("pelayananData.data.0.tindakan_button", "panggil")
        .equals("pelayananData.data.0.can_call", true);

    let periksa = app
        .get(format!("/pelayanan/soap-dokter/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    periksa
        .assert_ok()
        .assert_inertia()
        .equals("norawat", "KUNJ00000001")
        .equals("soap_dokter", Value::Null);
    let (_, perawat, dokter, _) = dukungan::status("KUNJ00000001").await?;
    assert_eq!(dokter, 1, "membuka halaman menandai dokter berjalan");
    assert_eq!(perawat, 3, "perawat terkunci final");

    app.post("/pelayanan/soap-dokter")
        .acting_as(&pengguna)
        .json(form_soap("KUNJ00000001", true))
        .await
        .assert_redirect()
        .assert_session_has("success", "SOAP Dokter berhasil disimpan");

    let selesai = app
        .post(format!("/api/pelayanan/selesai-dokter/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    selesai
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Pasien berhasil diselesaikan" }));
    let (_, _, dokter, _) = dukungan::status("KUNJ00000001").await?;
    assert_eq!(dokter, 4, "pelayanan dokter selesai penuh");
    assert_eq!(
        dukungan::hitung("pelayanan_soap_dokter_tindakans").await?,
        1,
        "tanpa baris dummy"
    );

    Ok(())
}

/// Simpan lengkap: resep tersinkron, ICD satu baris gabungan, tindakan membawa jejak tarif
/// manual, dan odontogram tersimpan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_soap_dokter_isi_lengkap(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-soap-dokter-isi@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;
    app::modules::pelayanan::tandai_daftar_hadir("KUNJ00000001").await?;
    app::modules::pelayanan::tandai_perawat_selesai("KUNJ00000001").await?;

    app.post("/pelayanan/soap-dokter")
        .acting_as(&pengguna)
        .json(form_soap("KUNJ00000001", true))
        .await
        .assert_redirect();

    assert_eq!(dukungan::hitung("pelayanan_soap_dokter_obats").await?, 1);
    assert_eq!(dukungan::hitung("pelayanan_soap_dokter_icds").await?, 1);
    assert_eq!(dukungan::hitung("pelayanan_soap_dokter_tindakans").await?, 1);
    assert_eq!(dukungan::hitung("odontogram").await?, 1);

    let halaman = app
        .get(format!("/pelayanan/soap-dokter/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("obat_saved", 1)
        .equals("obat_saved.0.nama_obat", "Paracetamol")
        .has_count("tindakan_list_saved", 1)
        .equals("tindakan_list_saved.0.kode", "TND01")
        .has_count("existing_odontogram_data", 1)
        .equals("existing_odontogram_data.0.tooth_number", "11")
        .has_count("saved_icd10", 1)
        .equals("saved_icd10.0.kode", "G44.1");

    // Resep diganti: baris lama terhapus, baris baru masuk (sinkronisasi hapus-lalu-isi).
    let mut isi = form_soap("KUNJ00000001", true);
    isi["resep_data"] = json!([
        { "nama_obat": "Amoxicillin", "instruksi": "S.t.d", "signa": "3x1", "satuan_gudang": "kapsul" }
    ])
    .to_string()
    .into();
    app.put(format!("/pelayanan/soap-dokter/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .json(isi)
        .await
        .assert_redirect();
    assert_eq!(dukungan::hitung("pelayanan_soap_dokter_obats").await?, 1);

    Ok(())
}

/// Penyelesaian tanpa tindakan maupun obat membuat baris dummy agar kunjungan tetap masuk kasir
/// dan apotek.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_soap_dokter_selesai_dummy(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-soap-dokter-dummy@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    app.post(format!("/api/pelayanan/selesai-dokter/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }));

    assert_eq!(dukungan::hitung("pelayanan_soap_dokter_tindakans").await?, 1);
    assert_eq!(dukungan::hitung("pelayanan_soap_dokter_obats").await?, 1);

    Ok(())
}

/// Pemeriksaan ditolak bila tahap pendaftaran/perawat belum selesai.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_soap_dokter_tahap_belum_selesai(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-soap-dokter-gagal@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    let periksa = app
        .get(format!("/pelayanan/soap-dokter/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    periksa
        .assert_redirect()
        .assert_session_has("error", "Tahap sebelumnya belum selesai (pendaftaran/perawat)");

    Ok(())
}

/// Konfirmasi berkas tanpa lampiran: konfirmasi tersimpan dan daftar berkasnya kosong.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_soap_dokter_konfirmasi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-soap-dokter-konfirmasi@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    let konfirmasi = app
        .post(format!("/pelayanan/soap-dokter/konfirmasi/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .json(json!({
            "nomor_rm": "000001",
            "nama": "Budi Santoso",
            "keterangan": "hasil lab rujukan",
        }))
        .await;
    konfirmasi.assert_ok().assert_json(json!({
        "success": true,
        "message": "Konfirmasi berhasil disimpan",
    }));

    let berkas = app
        .get(format!("/pelayanan/soap-dokter/files/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    berkas.assert_ok().assert_json(json!({ "success": true, "data": [] }));

    Ok(())
}

/// Master dropdown diet, HTT beserta subpemeriksaannya, dan penggunaan obat dari modul
/// `master` tersaji pada halaman pemeriksaan dengan bentuk prop lama.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_soap_dokter_master_dropdown(app: Application) -> laravel::Result<()> {
    use laravel::db::{col, values};

    #[derive(laravel::db::FromRow)]
    struct BarisId {
        id: i64,
    }

    let pengguna = dukungan::siapkan("pelayanan-soap-dokter-master@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;
    app::modules::pelayanan::tandai_daftar_hadir("KUNJ00000001").await?;
    app::modules::pelayanan::tandai_perawat_selesai("KUNJ00000001").await?;

    laravel::db::table("jenis_diets")
        .insert(values! { nama: "Diabetes" })
        .await?;
    laravel::db::table("makanans")
        .insert(values! { nama: "Sayur rebus" })
        .await?;
    laravel::db::table("penggunaan_obats")
        .insert(values! { nama: "Sebelum makan" })
        .await?;
    laravel::db::table("htt_pemeriksaans")
        .insert(values! { nama_pemeriksaan: "Pemeriksaan HTT Uji" })
        .await?;
    let htt: BarisId = laravel::db::table("htt_pemeriksaans")
        .filter(col("nama_pemeriksaan").eq("Pemeriksaan HTT Uji"))
        .first()
        .await?
        .expect("htt uji");
    laravel::db::table("htt_subpemeriksaans")
        .insert(values! { nama: "Sub HTT Uji", htt_pemeriksaan_id: htt.id })
        .await?;

    let halaman = app
        .get(format!("/pelayanan/soap-dokter/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("jenis_diet.0.nama", "Diabetes")
        .equals("makanan.0.nama", "Sayur rebus")
        .equals("penggunaan_obat.0.nama", "Sebelum makan")
        .equals("htt_pemeriksaan.0.nama_pemeriksaan", "Pemeriksaan HTT Uji")
        .equals("htt_pemeriksaan.0.htt_subpemeriksaans.0.nama", "Sub HTT Uji");

    Ok(())
}
