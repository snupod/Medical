//! Suite performa proses modul `apotek`. Dijalankan terpisah di mode release:
//!
//! ```shell
//! cargo test --release --test performa -- --ignored --nocapture
//! ```
//!
//! Angka jumlah kueri di sini adalah **perkiraan, wajib diverifikasi saat eksekusi pertama**;
//! selisihnya diluruskan pada saat itu (aturan pemilik, catatan #011).

use jiff::civil::Date;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::hitung_query;
use app::testing::performa::{Anggaran, periksa};

#[path = "../apotek/dukungan.rs"]
pub(crate) mod dukungan;

/// Halaman daftar resep: baca berpaginasi.
#[ignore]
#[laravel::test]
async fn performa_apotek_resep(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-apotek-resep@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/apotek/resep").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman daftar resep: {jumlah}");
    // perkiraan, wajib diverifikasi saat eksekusi pertama: izin (2), modul aktif (2), resep
    // berpaginasi (2), jumlah item (1), pasien (1).
    assert_eq!(jumlah, 8, "perkiraan, wajib diverifikasi saat eksekusi pertama");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman daftar resep", Anggaran::Baca, || async {
        app.get("/apotek/resep").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Menyimpan resep draf: transaksi resep dan itemnya.
#[ignore]
#[laravel::test]
async fn performa_apotek_gerbang_keselamatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-apotek-gerbang@example.com").await?;
    let pasien_id = dukungan::buat_pasien("Pasien Ukur", "L", Date::constant(1990, 1, 1)).await?;
    let isi = dukungan::form_resep(pasien_id, "OBT-UKUR", "Obat Ukur", 1.0);

    let hitung = hitung_query::mulai();
    app.post("/apotek/resep")
        .acting_as(&pengguna)
        .from("/apotek/resep")
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri simpan resep draf: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 15 kueri.
    assert_eq!(jumlah, 15, "terukur pada eksekusi pertama 2026-12-11: 15 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    let mut n = 0;
    periksa("simpan resep draf", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        // Kontrak form lama memakai kunci datar items[0][...] (lihat form_resep di
        // dukungan apotek); array bersarang membuat serializer form menolak
        // ("unsupported value") sebelum permintaan terkirim.
        isi["items[0][kode_barang]"] = json!(format!("OBT-{n}"));
        isi["items[0][nama_barang]"] = json!("Obat Ukur");
        isi["items[0][qty]"] = json!("1");
        isi["items[0][asal_resep]"] = json!("P");
        async move {
            app.post("/apotek/resep")
                .acting_as(pengguna)
                .from("/apotek/resep")
                .form(isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Pembatalan resep: satu update dan pemeriksaan ledger.
#[ignore]
#[laravel::test]
async fn performa_apotek_pengembalian(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-apotek-balik@example.com").await?;
    let pasien_id = dukungan::buat_pasien("Pasien Ukur Batal", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = dukungan::buat_resep(&app, &pengguna, pasien_id).await?;
    let isi = json!({ "catatan": "pembatalan yang diukur latensinya" });

    let hitung = hitung_query::mulai();
    app.post(format!("/apotek/resep/{resep_id}/batal"))
        .acting_as(&pengguna)
        .from(&format!("/apotek/resep/{resep_id}"))
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri pembatalan resep: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 7 kueri.
    assert_eq!(jumlah, 7, "terukur pada eksekusi pertama 2026-12-11: 7 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    periksa("pembatalan resep", Anggaran::Tulis, move || {
        let isi = isi.clone();
        async move {
            let resep_id = app::modules::apotek::Resep::query()
                .order_by(app::modules::apotek::Resep::id.desc())
                .first()
                .await?
                .map(|r| r.id)
                .unwrap_or(1);
            app.post(format!("/apotek/resep/{resep_id}/batal"))
                .acting_as(pengguna)
                .form(&isi)
                .await
                .assert_redirect();
            Ok::<(), laravel::Error>(())
        }
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Terbitkan faktur: header, prabayar, dan potongan stok FEFO.
#[ignore]
#[laravel::test]
async fn performa_apotek_faktur_prabayar(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-apotek-faktur@example.com").await?;
    let pasien_id = dukungan::buat_pasien("Pasien Ukur Faktur", "L", Date::constant(1990, 1, 1)).await?;
    dukungan::stok_batch("OBT-UKUR", "Obat Ukur", 50.0, Date::constant(2027, 6, 30)).await?;
    let isi = json!({
        "no_rm": "000001", "pasien_id": pasien_id.to_string(), "nama": "Pasien Ukur Faktur",
        "resep": "resep", "faktur_apotek": "RSP-UKUR-1", "penjamin": "UMUM",
        "sub_total_hidden": "10", "total_hidden": "10",
        "tabel_apotek_harga_hidden": "[{\"kode\":\"OBT-UKUR\",\"nama\":\"Obat Ukur\",\"harga\":10,\"qty\":2,\"total\":20}]",
    });

    let hitung = hitung_query::mulai();
    app.post("/apotek/add")
        .acting_as(&pengguna)
        .from("/apotek")
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri terbitkan faktur: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 9 kueri.
    assert_eq!(jumlah, 9, "terukur pada eksekusi pertama 2026-12-11: 9 kueri");

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("terbitkan faktur", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["faktur_apotek"] = json!(format!("RSP-UKUR-{n}"));
        async move {
            app.post("/apotek/add")
                .acting_as(pengguna)
                .from("/apotek")
                .form(&isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Halaman stok apotek: baca batch dan ledger.
#[ignore]
#[laravel::test]
async fn performa_apotek_stok(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-apotek-stok@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/apotek/stok-apotek").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman stok apotek: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 9 kueri.
    assert_eq!(jumlah, 9, "terukur pada eksekusi pertama 2026-12-11: 9 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman stok apotek", Anggaran::Baca, || async {
        app.get("/apotek/stok-apotek").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Atur pasien aktif monitor: satu baris tunggal.
#[ignore]
#[laravel::test]
async fn performa_apotek_monitor(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-apotek-monitor@example.com").await?;
    let pasien_id = dukungan::buat_pasien("Pasien Ukur Monitor", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = dukungan::buat_resep(&app, &pengguna, pasien_id).await?;

    let hitung = hitung_query::mulai();
    app.post("/apotek/set-active-patient")
        .acting_as(&pengguna)
        .form(json!({ "no_rawat": resep_id.to_string() }))
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri atur pasien aktif monitor: {jumlah}");
    // perkiraan, wajib diverifikasi saat eksekusi pertama: transaksi (1) + baca baris (1) + tulis (1).
    assert_eq!(jumlah, 3, "perkiraan, wajib diverifikasi saat eksekusi pertama");

    let (app, pengguna) = (&app, &pengguna);
    periksa("atur pasien aktif monitor", Anggaran::Tulis, || async {
        app.post("/apotek/set-active-patient")
            .acting_as(pengguna)
            .form(json!({ "no_rawat": "" }))
            .await
            .assert_ok();
    })
    .await;
    Ok::<(), laravel::Error>(())
}

/// Halaman depo: baca depo dan stoknya.
#[ignore]
#[laravel::test]
async fn performa_apotek_depo(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("ukur-apotek-depo@example.com").await?;
    dukungan::depo("UKR").await?;

    let hitung = hitung_query::mulai();
    app.get("/depo").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman depo: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 9 kueri.
    assert_eq!(jumlah, 9, "terukur pada eksekusi pertama 2026-12-11: 9 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman depo", Anggaran::Baca, || async {
        app.get("/depo").acting_as(pengguna).await.assert_ok();
    })
    .await;
    let _ = db::query!("SELECT COUNT(*) FROM depo_farmasis").scalar::<i64>().await?;
    Ok::<(), laravel::Error>(())
}
