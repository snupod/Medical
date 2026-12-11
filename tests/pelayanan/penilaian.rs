//! Test proses `pelayanan_penilaian`: komponen dari klien, skor Morse dihitung server, satu
//! baris per kunjungan per jenis skala.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: Morse tercatat dengan skor server (25 + 15 + 15 + 20 + 10 + 0 = 85), lalu
/// disimpan ulang tanpa menduplikasi barisnya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pelayanan_penilaian(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-penilaian-alur@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "PNL00000001").await?;
    let isi = json!({
        "pendaftaran_id": pendaftaran.id,
        "jenis_skala": "MORSE",
        "komponen": { "riwayat_jatuh": 1, "diagnosis": 1, "alat_bantu": 1, "heparin": 1, "gaya_berjalan": 1, "kesadaran": 0 },
    });

    app.post("/pelayanan/penilaian")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }));
    let pertama = app::modules::pelayanan::Penilaian::query()
        .filter(app::modules::pelayanan::Penilaian::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("penilaian pertama");
    assert_eq!(pertama.skor, Some(85));
    app.post("/pelayanan/penilaian")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "jenis_skala": "MORSE",
            "komponen": { "riwayat_jatuh": 0, "diagnosis": 0, "alat_bantu": 0, "heparin": 0, "gaya_berjalan": 0, "kesadaran": 0 },
        }))
        .await
        .assert_ok();

    let baris = app::modules::pelayanan::Penilaian::query()
        .filter(app::modules::pelayanan::Penilaian::pendaftaran_id.eq(pendaftaran.id))
        .get()
        .await?;
    assert_eq!(baris.len(), 1, "titik yang sama ditimpa");
    assert_eq!(baris[0].skor, Some(0));

    Ok(())
}

/// Skala tanpa aturan skor (mis. BARTHEL) tersimpan dengan skor kosong.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_penilaian_skala_tanpa_aturan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-penilaian-sukses@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "PNL00000002").await?;

    app.post("/pelayanan/penilaian")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "jenis_skala": "BARTHEL",
            "komponen": { "makan": 5, "mandi": 5 },
            "kesimpulan": "ketergantungan ringan",
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "message": "Penilaian BARTHEL disimpan (skala ini belum punya aturan skor otomatis).",
        }));

    let baris = app::modules::pelayanan::Penilaian::query()
        .filter(app::modules::pelayanan::Penilaian::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("penilaian tersimpan");
    assert_eq!(baris.skor, None);
    assert_eq!(baris.kesimpulan.as_deref(), Some("ketergantungan ringan"));

    Ok(())
}

/// Komponen Morse yang tidak lengkap ditolak tanpa menulis baris.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_penilaian_komponen_kurang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-penilaian-gagal@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "PNL00000003").await?;

    app.post("/pelayanan/penilaian")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "jenis_skala": "MORSE",
            "komponen": { "riwayat_jatuh": 1 },
        }))
        .await
        .assert_status(422)
        .assert_json(json!({ "success": false }));
    assert_eq!(dukungan::hitung("pelayanan_penilaians").await?, 0);

    Ok(())
}

/// Peringatan: jenis skala yang tidak punya aturan disimpan apa adanya tanpa skor server —
/// dan daftar satu kunjungan menampilkannya.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_penilaian_jenis_asing(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-penilaian-peringatan@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "PNL00000004").await?;

    app.post("/pelayanan/penilaian")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": pendaftaran.id,
            "jenis_skala": "GRACE",
            "komponen": { "usia": 70, "tekanan": 120 },
        }))
        .await
        .assert_ok();

    let daftar = app::modules::pelayanan::penilaian::daftar(pendaftaran.id).await?;
    assert_eq!(daftar[0]["jenis_skala"], "GRACE");
    assert!(daftar[0]["skor"].is_null());

    Ok(())
}
