//! Suite performa proses modul `laporan`. Dijalankan terpisah di mode release:
//!
//! ```shell
//! cargo test --release --test performa -- --ignored --nocapture
//! ```
//!
//! Angka jumlah kueri di sini adalah **perkiraan, wajib diverifikasi saat eksekusi pertama**;
//! selisihnya diluruskan pada saat itu (aturan pemilik, catatan #011).

use laravel::testing::prelude::*;
use serde_json::json;

use app::modules::laporan::RlGolonganPenyakit;
use app::testing::hitung_query;
use app::testing::performa::{Anggaran, periksa};

#[path = "../laporan/dukungan.rs"]
#[allow(dead_code)]
mod dukungan;

/// Susun laporan SIRS: validasi, cacah tempat tidur, dan pembaruan baris yang sama.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_laporan_sirs(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pelapor("ukur-laporan-sirs@example.com").await?;
    let isi = json!({ "jenis": "RL1", "periode": "2026-12" });

    let hitung = hitung_query::mulai();
    app.post("/sirs")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali menyusun laporan SIRS: {jumlah}");
    assert_eq!(jumlah, 7, "terukur pada eksekusi pertama 2026-12-11: 7 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("menyusun laporan SIRS", Anggaran::Tulis, || async {
        app.post("/sirs")
            .acting_as(pengguna)
            .json(isi.clone())
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Halaman antrean SIRS halaman pertama.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_laporan_halaman(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pelapor("ukur-laporan-halaman@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/sirs").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali halaman SIRS: {jumlah}");
    assert_eq!(jumlah, 9, "terukur pada eksekusi pertama 2026-12-11: 9 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman SIRS", Anggaran::Laporan, || async {
        app.get("/sirs").acting_as(pengguna).await.assert_ok();
    })
    .await;

    Ok(())
}

/// Hitung indikator hunian satu tanggal: cacah tempat tidur dan episode admisi.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_laporan_indikator(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pelapor("ukur-laporan-indikator@example.com").await?;

    let hitung = hitung_query::mulai();
    app.post("/sirs/hitung")
        .acting_as(&pengguna)
        .json(json!({ "tanggal": "2026-12-09" }))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali hitung indikator: {jumlah}");
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("hitung indikator", Anggaran::Laporan, || async {
        app.post("/sirs/hitung")
            .acting_as(pengguna)
            .json(json!({ "tanggal": "2026-12-09" }))
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Katalog RL satu formulir: satu kueri daftar urut nomornya, berapa pun baris katalognya.
#[ignore]
#[laravel::test]
async fn performa_laporan_katalog_rl(_app: Application) -> laravel::Result<()> {
    dukungan::baris_katalog("RL4A-UKUR", 1, "Infeksius dan parasiter", "A00-A09").await?;
    dukungan::baris_katalog("RL4A-UKUR", 2, "Penyakit darah", "B15-B19").await?;
    dukungan::baris_katalog("RL4A-UKUR", 3, "Endokrin", "E00-E89").await?;

    let hitung = hitung_query::mulai();
    let baris = RlGolonganPenyakit::query()
        .filter(RlGolonganPenyakit::form.eq("RL4A-UKUR"))
        .order_by(RlGolonganPenyakit::urut)
        .limit(200)
        .get()
        .await?;
    let jumlah = hitung.total();
    eprintln!("kueri satu kali baca katalog RL: {jumlah}");
    assert_eq!(baris.len(), 3);
    assert_eq!(jumlah, 1, "terukur pada eksekusi pertama 2026-12-11: 1 kueri");

    periksa("katalog RL", Anggaran::Laporan, || async {
        let baris = RlGolonganPenyakit::query()
            .filter(RlGolonganPenyakit::form.eq("RL4A-UKUR"))
            .order_by(RlGolonganPenyakit::urut)
            .limit(200)
            .get()
            .await;
        assert!(
            matches!(&baris, Ok(b) if b.len() == 3),
            "katalog RL4A-UKUR terbaca 3 baris"
        );
    })
    .await;

    Ok(())
}
