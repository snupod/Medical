//! Suite performa proses modul `rawat_inap`. Dijalankan terpisah di mode release:
//!
//! ```shell
//! cargo test --release --test performa -- --ignored --nocapture
//! ```
//!
//! Angka jumlah kueri terukur pada eksekusi pertama 2026-12-11.

use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::hitung_query;
use app::testing::performa::{Anggaran, periksa};

#[path = "../rawat_inap/dukungan.rs"]
#[allow(dead_code)]
mod dukungan;

/// Admisi baru: tempat tidur diisi secara atomik lalu baris admisinya dibuat; papan kosongnya
/// dibaca berapa pun banyaknya tempat tidur dengan kueri tetap.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_rawat_inap_admisi(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = dukungan::siapkan("ukur-rawat-admisi@example.com").await?;
    let (_pasien, kunjungan) =
        dukungan::kunjungan_contoh(&app, &pengguna, "Pasien Ukur Admisi", "3501000000000060").await?;
    let isi = json!({
        "pendaftaran_id": kunjungan.id.to_string(),
        "tempat_tidur_id": master.tidur_a.to_string(),
    });

    let hitung = hitung_query::mulai();
    app.post("/rawat-inap/admisi")
        .acting_as(&pengguna)
        .json(isi)
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali admisi: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 10 kueri.
    assert_eq!(jumlah, 10, "terukur pada eksekusi pertama 2026-12-11: 10 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("admisi rawat inap", Anggaran::Tulis, || async move {
        // Permintaan berulang ditolak tempat tidurnya, tapi tetap mengukur jalurnya.
        app.post("/rawat-inap/admisi")
            .acting_as(pengguna)
            .json(json!({
                "pendaftaran_id": kunjungan.id.to_string(),
                "tempat_tidur_id": master.tidur_b.to_string(),
            }))
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Halaman admisi: yang dirawat, riwayat, papan kosong, dan kunjungan yang belum diadmisi;
/// kuerinya tetap berapa pun banyaknya admisi.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_rawat_inap_admisi_halaman(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = dukungan::siapkan("ukur-rawat-halaman@example.com").await?;
    let (_pasien, kunjungan) =
        dukungan::kunjungan_contoh(&app, &pengguna, "Pasien Ukur Layar", "3501000000000061").await?;
    app.post("/rawat-inap/admisi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "tempat_tidur_id": master.tidur_a.to_string(),
        }))
        .await
        .assert_redirect();

    let (app, pengguna) = (&app, &pengguna);
    let hitung = hitung_query::mulai();
    app.get("/rawat-inap/admisi").acting_as(pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman admisi: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 16 kueri.
    assert_eq!(jumlah, 16, "terukur pada eksekusi pertama 2026-12-11: 16 kueri");

    periksa("halaman admisi", Anggaran::Baca, || async move {
        app.get("/rawat-inap/admisi").acting_as(pengguna).await.assert_ok();
    })
    .await;

    Ok(())
}

/// Kohirkan permintaan tempat tidur: tempat tidurnya ditandai terisi secara atomik lalu
/// permintaan ditandai dipenuhi.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_rawat_inap_tempat_tidur(app: Application) -> laravel::Result<()> {
    use laravel::model::create;

    let (master, pengguna) = dukungan::siapkan("ukur-rawat-tidur@example.com").await?;
    let (pasien, _kunjungan) =
        dukungan::kunjungan_contoh(&app, &pengguna, "Pasien Ukur Tidur", "3501000000000062").await?;
    let permintaan = create!(app::modules::rawat_inap::PermintaanTempatTidur {
        rawat_inap_rencana_id: None,
        pasien_id: Some(pasien.id),
        kelas_direncanakan: Some(3),
        kelas_alternatif: None,
        prioritas: 1,
        status: "kosong".to_owned(),
        tempat_tidur_id: None,
        pemohon: None,
    })
    .await?;
    let isi = json!({
        "permintaan_id": permintaan.id.to_string(),
        "tempat_tidur_id": master.tidur_a.to_string(),
    });

    let hitung = hitung_query::mulai();
    app.post("/rawat-inap/tempat-tidur/kohirkan")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect()
        .assert_session_has("success", "Tempat tidur ditugaskan.");
    let jumlah = hitung.total();
    eprintln!("kueri satu kali kohirkan tempat tidur: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    periksa("kohirkan tempat tidur", Anggaran::Tulis, || async move {
        // Permintaan sudah dipenuhi: ditolak, tapi tetap mengukur jalurnya.
        app.post("/rawat-inap/tempat-tidur/kohirkan")
            .acting_as(pengguna)
            .json(isi.clone())
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Catat mutasi kamar: nama kamar asal dan tujuan diambil dari master lalu baris mutasinya
/// disimpan.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_rawat_inap_mutasi(app: Application) -> laravel::Result<()> {
    use laravel::model::create;

    let (master, pengguna) = dukungan::siapkan("ukur-rawat-mutasi@example.com").await?;
    let kamar_tujuan = create!(app::modules::rawat_inap::Kamar {
        rawat_inap_ruangan_id: master.ruangan,
        nama_kamar: "Melati Ukur Mutasi".to_owned(),
        kelas: 3,
    })
    .await?;
    let isi = json!({
        "kamar_asal_id": master.kamar.to_string(),
        "kamar_tujuan_id": kamar_tujuan.id.to_string(),
        "kelas_asal": "3",
        "kelas_tujuan": "3",
        "tanggal": "2026-12-17",
        "alasan": "Mutasi ukur performa",
    });

    let hitung = hitung_query::mulai();
    app.post("/rawat-inap/mutasi")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect()
        .assert_session_has("success", "Mutasi ruang tersimpan.");
    let jumlah = hitung.total();
    eprintln!("kueri satu kali mencatat mutasi: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 9 kueri.
    assert_eq!(jumlah, 9, "terukur pada eksekusi pertama 2026-12-11: 9 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    periksa("catat mutasi ruang", Anggaran::Tulis, || async move {
        app.post("/rawat-inap/mutasi")
            .acting_as(pengguna)
            .json(isi.clone())
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Simpan tarif kamar: nama ruang diisi dari master dan pasangan ruang-kelasnya disimpan
/// secara idempoten.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_rawat_inap_tarif_kamar(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = dukungan::siapkan("ukur-rawat-tarif@example.com").await?;
    let isi = json!({
        "ruang_id": master.ruangan.to_string(),
        "nama_ruang": "Melati",
        "kelas": "3",
        "tarif_per_hari": "150000",
        "aktif": "1",
    });

    let hitung = hitung_query::mulai();
    app.post("/rawat-inap/tarif-kamar")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect()
        .assert_session_has("success", "Tarif kamar tersimpan.");
    let jumlah = hitung.total();
    eprintln!("kueri satu kali menyimpan tarif kamar: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    periksa("simpan tarif kamar", Anggaran::Tulis, || async move {
        app.post("/rawat-inap/tarif-kamar")
            .acting_as(pengguna)
            .json(isi.clone())
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Rekonsiliasi obat satu titik: daftar obatnya dicatat lewat penyedia rekonsiliasi.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_rawat_inap_rekonsiliasi(app: Application) -> laravel::Result<()> {
    let (_master, pengguna) = dukungan::siapkan("ukur-rawat-rekonsiliasi@example.com").await?;
    let (_pasien, kunjungan) =
        dukungan::kunjungan_contoh(&app, &pengguna, "Pasien Ukur Rekonsiliasi", "3501000000000063").await?;
    dukungan::PerekamTiruan::pasang(&app).await?;
    let isi = json!({
        "pendaftaran_id": kunjungan.id.to_string(),
        "titik": "admisi",
        "daftar": [{ "name": "Paracetamol", "dosis": "500 mg", "rute": "oral" }],
        "catatan": "Rekonsiliasi ukur performa.",
    });

    let hitung = hitung_query::mulai();
    app.post("/rawat-inap/rekonsiliasi")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect()
        .assert_session_has("success", "Rekonsiliasi pada titik admisi tersimpan.");
    let jumlah = hitung.total();
    eprintln!("kueri satu kali mencatat rekonsiliasi: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 6 kueri.
    assert_eq!(jumlah, 6, "terukur pada eksekusi pertama 2026-12-11: 6 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    periksa("catat rekonsiliasi obat", Anggaran::Tulis, || async move {
        app.post("/rawat-inap/rekonsiliasi")
            .acting_as(pengguna)
            .json(isi.clone())
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}
