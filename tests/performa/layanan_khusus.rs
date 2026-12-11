//! Suite performa proses modul `layanan_khusus`. Dijalankan terpisah di mode release:
//!
//! ```shell
//! cargo test --release --test performa -- --ignored --nocapture
//! ```
//!
//! Angka jumlah kueri di sini adalah **perkiraan, wajib diverifikasi saat eksekusi pertama**;
//! selisihnya diluruskan pada saat itu (aturan pemilik, catatan #011).

use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::hitung_query;
use app::testing::performa::{Anggaran, periksa};

#[path = "../layanan_khusus/dukungan.rs"]
mod dukungan;

/// Halaman daftar satu layanan operasional contoh: ruang layanan khusus.
#[ignore]
#[laravel::test]
async fn performa_layanan_khusus_ruang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-lk-ruang@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/layanan-khusus").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman ruang layanan khusus: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman ruang layanan khusus", Anggaran::Baca, || async {
        app.get("/layanan-khusus").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Menyimpan ruang baru: cek bentrok dan sisipan.
#[ignore]
#[laravel::test]
async fn performa_layanan_khusus_cssd(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-lk-cssd@example.com").await?;
    let isi = json!({ "nama_paket": "Set Ukur", "jenis": "bedah" });

    let hitung = hitung_query::mulai();
    app.post("/cssd")
        .acting_as(&pengguna)
        .from("/cssd")
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri simpan paket cssd: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 5 kueri.
    assert_eq!(jumlah, 5, "terukur pada eksekusi pertama 2026-12-11: 5 kueri");

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("simpan paket cssd", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["nama_paket"] = json!(format!("Set Ukur {n}"));
        async move {
            app.post("/cssd")
                .acting_as(pengguna)
                .from("/cssd")
                .form(&isi)
                .await
                .assert_redirect();
            Ok::<(), laravel::Error>(())
        }
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Menyimpan stok bank darah baru.
#[ignore]
#[laravel::test]
async fn performa_layanan_khusus_bank_darah(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-lk-darah@example.com").await?;
    let isi = json!({ "golongan": "O", "rhesus": "+", "komponen": "whole blood", "jumlah_kantong": "2" });

    let hitung = hitung_query::mulai();
    app.post("/bank-darah")
        .acting_as(&pengguna)
        .from("/bank-darah")
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri simpan stok bank darah: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 5 kueri.
    assert_eq!(jumlah, 5, "terukur pada eksekusi pertama 2026-12-11: 5 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("simpan stok bank darah", Anggaran::Tulis, move || {
        let isi = isi.clone();
        async move {
            app.post("/bank-darah")
                .acting_as(pengguna)
                .from("/bank-darah")
                .form(&isi)
                .await
                .assert_redirect();
            Ok::<(), laravel::Error>(())
        }
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Menyimpan penitipan jenazah dengan snapshot pasien.
#[ignore]
#[laravel::test]
async fn performa_layanan_khusus_jenazah(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-lk-jenazah@example.com").await?;
    // Pasien master wajib ada: handler menolak pasien_id yang tidak ditemukan, dan
    // database test yang terisolasi tidak membawa pasien bawaan (perkiraan lama
    // mengirim "0" dari unwrap_or(0) sehingga gagal "Pasien tidak ditemukan").
    let nomor: i64 = laravel::db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .unwrap_or(0);
    let pasien_id = laravel::model::create!(app::modules::pasien::Pasien {
        uuid: format!("uuid-jenazah-ukurlk-{nomor}"),
        no_rm: format!("{:06}", nomor + 1),
        nama: "Pasien Ukur".to_owned(),
        jenis_kelamin: Some("L".to_owned()),
        tanggal_lahir: Some(jiff::civil::Date::constant(1950, 1, 1)),
        kewarganegaraan: "wni".to_owned(),
    })
    .await?
    .id
    .to_string();
    let isi = json!({ "pasien_id": pasien_id, "nama": "Pasien Ukur", "tanggal_masuk": "2026-12-09" });

    let hitung = hitung_query::mulai();
    app.post("/jenazah")
        .acting_as(&pengguna)
        .from("/jenazah")
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri simpan penitipan jenazah: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 6 kueri.
    assert_eq!(jumlah, 6, "terukur pada eksekusi pertama 2026-12-11: 6 kueri");

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("simpan penitipan jenazah", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["nama"] = json!(format!("Pasien Ukur {n}"));
        async move {
            app.post("/jenazah")
                .acting_as(pengguna)
                .from("/jenazah")
                .form(&isi)
                .await
                .assert_redirect();
            Ok::<(), laravel::Error>(())
        }
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Menyimpan armada ambulance baru.
#[ignore]
#[laravel::test]
async fn performa_layanan_khusus_ambulance(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-lk-ambulance@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/ambulance").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman ambulance: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 9 kueri.
    assert_eq!(jumlah, 9, "terukur pada eksekusi pertama 2026-12-11: 9 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman ambulance", Anggaran::Baca, || async {
        app.get("/ambulance").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Menyimpan catatan laundry baru.
#[ignore]
#[laravel::test]
async fn performa_layanan_khusus_laundry(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-lk-laundry@example.com").await?;
    let isi = json!({ "jenis_linen": "Sprei Ukur", "qty_kotor": "5", "tanggal": "2026-12-09" });

    let hitung = hitung_query::mulai();
    app.post("/laundry")
        .acting_as(&pengguna)
        .from("/laundry")
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri simpan catatan laundry: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 5 kueri.
    assert_eq!(jumlah, 5, "terukur pada eksekusi pertama 2026-12-11: 5 kueri");

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("simpan catatan laundry", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["jenis_linen"] = json!(format!("Sprei Ukur {n}"));
        async move {
            app.post("/laundry")
                .acting_as(pengguna)
                .from("/laundry")
                .form(&isi)
                .await
                .assert_redirect();
            Ok::<(), laravel::Error>(())
        }
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Halaman penilaian ICU: daftar dan ruang intensifnya.
#[ignore]
#[laravel::test]
async fn performa_layanan_khusus_icu_hd(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-lk-icu@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/icu").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman penilaian icu: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 9 kueri.
    assert_eq!(jumlah, 9, "terukur pada eksekusi pertama 2026-12-11: 9 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman penilaian icu", Anggaran::Baca, || async {
        app.get("/icu").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Menjadwalkan fraksi radioterapi: cek berurutan dan sisipan.
#[ignore]
#[laravel::test]
async fn performa_layanan_khusus_radioterapi(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-lk-radio@example.com").await?;
    let pasien_id = app::modules::pasien::Pasien::query()
        .order_by(app::modules::pasien::Pasien::id.desc())
        .first()
        .await?
        .map(|p| p.id)
        .unwrap_or(0);
    let isi = json!({ "pasien_id": pasien_id.to_string(), "tanggal": "2026-12-09", "fraksi_ke": "1", "dosis_gray": "2", "jenis": "eksternal" });

    let hitung = hitung_query::mulai();
    app.post("/radioterapi")
        .acting_as(&pengguna)
        .from("/radioterapi")
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri jadwalkan fraksi radioterapi: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 7 kueri.
    assert_eq!(jumlah, 7, "terukur pada eksekusi pertama 2026-12-11: 7 kueri");

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("jadwalkan fraksi radioterapi", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["fraksi_ke"] = json!(n + 1);
        isi["pasien_id"] = json!(pasien_id);
        async move {
            app.post("/radioterapi")
                .acting_as(pengguna)
                .from("/radioterapi")
                .form(&isi)
                .await
                .assert_redirect();
            Ok::<(), laravel::Error>(())
        }
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Halaman visum forensik.
#[ignore]
#[laravel::test]
async fn performa_layanan_khusus_visum(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-lk-visum@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/forensik").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman visum: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman visum", Anggaran::Baca, || async {
        app.get("/forensik").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Halaman antrean transplantasi.
#[ignore]
#[laravel::test]
async fn performa_layanan_khusus_transplantasi(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-lk-trans@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/transplantasi").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman antrean transplantasi: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman antrean transplantasi", Anggaran::Baca, || async {
        app.get("/transplantasi").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}
