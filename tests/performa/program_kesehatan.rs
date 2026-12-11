//! Suite performa proses modul `program_kesehatan`. Dijalankan terpisah di mode release:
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

#[path = "../program_kesehatan/dukungan.rs"]
mod dukungan;

/// Halaman register KIA: daftar dan hitungan kunjungannya.
#[ignore]
#[laravel::test]
async fn performa_program_kesehatan_kia(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-prog-kia@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/prog/kia").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman register kia: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman register kia", Anggaran::Baca, || async {
        app.get("/prog/kia").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Halaman peserta KB.
#[ignore]
#[laravel::test]
async fn performa_program_kesehatan_kb(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-prog-kb@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/prog/kb").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman peserta kb: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman peserta kb", Anggaran::Baca, || async {
        app.get("/prog/kb").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Mendaftarkan peserta KB: snapshot pasien dan sisipan.
#[ignore]
#[laravel::test]
async fn performa_program_kesehatan_imunisasi(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-prog-imunisasi@example.com").await?;
    let pasien_id = dukungan::pasien("Anak Ukur Imunisasi").await?;
    let isi = json!({ "pasien_id": pasien_id.to_string(), "vaksin": "HB-0", "dosis_ke": "1", "tanggal": "2026-12-09" });

    let hitung = hitung_query::mulai();
    app.post("/prog/imunisasi")
        .acting_as(&pengguna)
        .from("/prog/imunisasi")
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri catat riwayat imunisasi: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 7 kueri.
    assert_eq!(jumlah, 7, "terukur pada eksekusi pertama 2026-12-11: 7 kueri");

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("catat riwayat imunisasi", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["vaksin"] = json!(format!("V{n}"));
        async move {
            app.post("/prog/imunisasi")
                .acting_as(pengguna)
                .from("/prog/imunisasi")
                .form(&isi)
                .await
                .assert_redirect();
            Ok::<(), laravel::Error>(())
        }
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Halaman pemeriksaan kesling.
#[ignore]
#[laravel::test]
async fn performa_program_kesehatan_kesling(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-prog-kesling@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/prog/kesling").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman kesling: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 9 kueri.
    assert_eq!(jumlah, 9, "terukur pada eksekusi pertama 2026-12-11: 9 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman kesling", Anggaran::Baca, || async {
        app.get("/prog/kesling").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Halaman surveilans: master penyakit, laporan, dan alert.
#[ignore]
#[laravel::test]
async fn performa_program_kesehatan_surveilans(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-prog-survei@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/prog/surveilans").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman surveilans: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 10 kueri.
    assert_eq!(jumlah, 10, "terukur pada eksekusi pertama 2026-12-11: 10 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman surveilans", Anggaran::Laporan, || async {
        app.get("/prog/surveilans").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Menyusun capaian SPM: cari baris lalu tulis.
#[ignore]
#[laravel::test]
async fn performa_program_kesehatan_spm(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-prog-spm@example.com").await?;
    let isi = json!({ "indikator": "Ukur SPM", "target": "100", "capaian": "50", "periode": "2026-12" });

    let hitung = hitung_query::mulai();
    app.post("/prog/spm")
        .acting_as(&pengguna)
        .from("/prog/spm")
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri susun capaian spm: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 6 kueri.
    assert_eq!(jumlah, 6, "terukur pada eksekusi pertama 2026-12-11: 6 kueri");

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("susun capaian spm", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["indikator"] = json!(format!("Ukur SPM {n}"));
        async move {
            app.post("/prog/spm")
                .acting_as(pengguna)
                .from("/prog/spm")
                .form(&isi)
                .await
                .assert_redirect();
            Ok::<(), laravel::Error>(())
        }
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Halaman keluarga PIS-PK beserta indikatornya.
#[ignore]
#[laravel::test]
async fn performa_program_kesehatan_pispk(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-prog-pispk@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/prog/pispk").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman pispk: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman pispk", Anggaran::Baca, || async {
        app.get("/prog/pispk").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}
