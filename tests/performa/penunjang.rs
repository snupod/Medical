//! Suite performa proses modul `penunjang`. Dijalankan terpisah di mode release:
//!
//! ```shell
//! cargo test --release --test performa -- --ignored --nocapture
//! ```
//!
//! Angka jumlah kueri test yang gagal pada eksekusi pertama 2026-12-11 terukur pada testnya;
//! angka lain sudah pasti sejak semula.

use laravel::testing::prelude::*;
use serde_json::json;

use app::modules::penunjang::RadiologiOrder;
use app::testing::hitung_query;
use app::testing::performa::{Anggaran, periksa};

#[path = "../penunjang/dukungan.rs"]
pub(crate) mod dukungan;

/// Halaman daftar order laboratorium: baca berpaginasi.
#[ignore]
#[laravel::test]
async fn performa_penunjang_lab_order(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "ukur-lab-order@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/pelayanan-penunjang/laboratorium")
        .acting_as(&pengguna)
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman daftar order laboratorium: {jumlah}");
    // perkiraan, wajib diverifikasi saat eksekusi pertama: izin (2), modul aktif (2), order
    // berpaginasi (2), pasien (1), pendaftaran (1).
    assert_eq!(jumlah, 8, "perkiraan, wajib diverifikasi saat eksekusi pertama");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman daftar order laboratorium", Anggaran::Baca, || async move {
        app.get("/pelayanan-penunjang/laboratorium")
            .acting_as(pengguna)
            .await
            .assert_ok();
    })
    .await;

    Ok(())
}

/// Menyimpan hasil laboratorium: tulis hasil dan majukan status itemnya.
#[ignore]
#[laravel::test]
async fn performa_penunjang_lab_hasil(app: Application) -> laravel::Result<()> {
    // Samakan kontrak dengan test integrasi `penunjang_lab_hasil`: order dibuat lewat rute
    // untuk pasien nyata lalu dimajukan ke `dikirim`, bukan baris langsung berpasien pengguna.
    let pengguna = dukungan::siapkan("Lab", "ukur-lab-hasil@example.com").await?;
    let parameter = dukungan::parameter("GLU", "Glukosa", true).await?;
    dukungan::rentang(parameter.id, None, None, None, Some(70.0), Some(110.0), None, None).await?;
    let pasien = dukungan::pasien("260030", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;
    app.post("/pelayanan-penunjang/laboratorium")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/laboratorium/create")
        .json(dukungan::form_lab_order(pendaftaran, "Glukosa Darah", &[parameter.id]))
        .await
        .assert_redirect();
    let order = dukungan::order_lab_tunggal().await?;
    let item = dukungan::item_pertama(order.id).await?;
    app.put(format!("/pelayanan-penunjang/laboratorium/{}/status", order.id))
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
        .form([("status", "dikirim")])
        .await
        .assert_redirect();
    let isi = json!({ "lab_parameter_id": parameter.id.to_string(), "nilai": "90" });
    let alamat = format!("/pelayanan-penunjang/laboratorium/{}/item/{}/hasil", order.id, item.id);

    let hitung = hitung_query::mulai();
    app.post(alamat.clone())
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali simpan hasil laboratorium: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 16 kueri.
    assert_eq!(jumlah, 16, "terukur pada eksekusi pertama 2026-12-11: 16 kueri");

    let (app, pengguna, isi, alamat) = (&app, &pengguna, &isi, &alamat);
    periksa("simpan hasil laboratorium", Anggaran::Tulis, || async move {
        app.post(alamat.clone())
            .acting_as(pengguna)
            .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
            .form(isi.clone())
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Halaman master parameter laboratorium.
#[ignore]
#[laravel::test]
async fn performa_penunjang_lab_parameter(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "ukur-lab-master@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/pelayanan-penunjang/laboratorium-master")
        .acting_as(&pengguna)
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman master parameter: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman master parameter", Anggaran::Baca, || async move {
        app.get("/pelayanan-penunjang/laboratorium-master")
            .acting_as(pengguna)
            .await
            .assert_ok();
    })
    .await;

    Ok(())
}

/// Halaman daftar order radiologi.
#[ignore]
#[laravel::test]
async fn performa_penunjang_radiologi_order(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Radiografer", "ukur-radiologi@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/pelayanan-penunjang/radiologi")
        .acting_as(&pengguna)
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman daftar order radiologi: {jumlah}");
    // perkiraan, wajib diverifikasi saat eksekusi pertama: izin (2), modul aktif (2), order
    // berpaginasi (2), pasien (1), item (1), antrean terlambat (1).
    assert_eq!(jumlah, 9, "perkiraan, wajib diverifikasi saat eksekusi pertama");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman daftar order radiologi", Anggaran::Baca, || async move {
        app.get("/pelayanan-penunjang/radiologi")
            .acting_as(pengguna)
            .await
            .assert_ok();
    })
    .await;

    Ok(())
}

/// Menyimpan order radiologi sebagai draf.
#[ignore]
#[laravel::test]
async fn performa_penunjang_radiologi_order_simpan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Radiografer", "ukur-radiologi-simpan@example.com").await?;
    let pasien = dukungan::pasien("260000", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;
    let isi = dukungan::form_radiologi(pendaftaran, pasien.id, "rutin", "false");

    let hitung = hitung_query::mulai();
    // Kontrak integrasi memakai JSON: `items` bersarang tidak dapat diserialisasi sebagai form.
    app.post("/pelayanan-penunjang/radiologi")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/radiologi/create")
        .json(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali simpan order radiologi: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    periksa("simpan order radiologi", Anggaran::Tulis, || async move {
        app.post("/pelayanan-penunjang/radiologi")
            .acting_as(pengguna)
            .from("/pelayanan-penunjang/radiologi/create")
            .json(isi.clone())
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Menyimpan pesanan makan gizi.
#[ignore]
#[laravel::test]
async fn performa_penunjang_gizi_pesan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Administrasi_master_data", "ukur-gizi-pesan@example.com").await?;
    let pasien = dukungan::pasien("260010", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let isi = json!({
        "pasien_id": pasien.id.to_string(),
        "tanggal": dukungan::TANGGAL,
    });

    let hitung = hitung_query::mulai();
    app.post("/gizi")
        .acting_as(&pengguna)
        .from("/gizi")
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali simpan pesanan gizi: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 6 kueri.
    assert_eq!(jumlah, 6, "terukur pada eksekusi pertama 2026-12-11: 6 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    periksa("simpan pesanan gizi", Anggaran::Tulis, || async move {
        app.post("/gizi")
            .acting_as(pengguna)
            .from("/gizi")
            .form(isi.clone())
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Menyimpan penimbangan balita.
#[ignore]
#[laravel::test]
async fn performa_penunjang_gizi_timbang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Perawat", "ukur-gizi-timbang@example.com").await?;
    let pasien = dukungan::pasien("260020", "Adik Budi", "2025-01-17", Some("L")).await?;
    dukungan::acuan(23, 10.0, 9.5, 85.0, 84.0).await?;
    let isi = dukungan::form_timbang(pasien.id, "23", "L", "9");

    let hitung = hitung_query::mulai();
    app.post("/prog/gizi")
        .acting_as(&pengguna)
        .from("/prog/gizi")
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali simpan penimbangan: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    periksa("simpan penimbangan gizi", Anggaran::Tulis, || async move {
        app.post("/prog/gizi")
            .acting_as(pengguna)
            .from("/prog/gizi")
            .form(isi.clone())
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Alih status order laboratorium: baca order lalu perbarui statusnya.
#[ignore]
#[laravel::test]
#[allow(clippy::too_many_lines)]
async fn performa_penunjang_lab_status(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "ukur-lab-status@example.com").await?;
    let pasien = dukungan::pasien("260100", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;
    app.post("/pelayanan-penunjang/laboratorium")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/laboratorium/create")
        .json(dukungan::form_lab_order(pendaftaran, "Glukosa", &[]))
        .await
        .assert_redirect();
    let order = dukungan::order_lab_tunggal().await?;
    let alamat_status = format!("/pelayanan-penunjang/laboratorium/{}/status", order.id);

    let hitung = hitung_query::mulai();
    app.put(alamat_status.clone())
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
        .form([("status", "dikirim")])
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali alih status laboratorium: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: izin (2), modul aktif (2), baca order (1),
    // perbarui status (1).
    assert_eq!(jumlah, 6, "terukur pada eksekusi pertama 2026-12-11: 6 kueri");

    let dari = format!("/pelayanan-penunjang/laboratorium/{}", order.id);
    let (app, pengguna, alamat_status, dari) = (&app, &pengguna, &alamat_status, &dari);
    periksa("alih status order laboratorium", Anggaran::Tulis, || async move {
        // Status yang sama tetap sah menurut mesin status, jadi pengukuran dapat diulang.
        app.put(alamat_status.clone())
            .acting_as(pengguna)
            .from(dari)
            .form([("status", "dikirim")])
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Menyimpan bacaan radiolog: tulis hasil dan tutup order.
#[ignore]
#[laravel::test]
#[allow(clippy::too_many_lines)]
async fn performa_penunjang_radiologi_baca(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Radiografer", "ukur-radiologi-baca@example.com").await?;
    let pasien = dukungan::pasien("260110", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;
    app.post("/pelayanan-penunjang/radiologi")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/radiologi/create")
        .json(dukungan::form_radiologi(pendaftaran, pasien.id, "rutin", "false"))
        .await
        .assert_redirect();
    let order = dukungan::order_radiologi(pasien.id).await?;
    app.post(format!("/pelayanan-penunjang/radiologi/{}/verifikasi", order.id))
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .await
        .assert_redirect();
    let isi = json!({
        "temuan": "Paru-paru dalam batas normal.",
        "kesan": "Tidak ada infiltrat.",
        "abnormal": "false",
    });
    let alamat = format!("/pelayanan-penunjang/radiologi/{}/baca", order.id);
    let dari = format!("/pelayanan-penunjang/radiologi/{}", order.id);

    let hitung = hitung_query::mulai();
    app.post(alamat.clone())
        .acting_as(&pengguna)
        .from(&dari)
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali simpan bacaan radiologi: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: izin (2), modul aktif (2), baca order (1),
    // tulis hasil (1), perbarui order (1), baca hasil terakhir (1).
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let order_id = order.id;
    let (app, pengguna, isi, alamat, dari) = (&app, &pengguna, &isi, &alamat, &dari);
    periksa("simpan bacaan radiologi", Anggaran::Tulis, || async move {
        // Bacaan menutup order, jadi statusnya dikembalikan ke diverifikasi sebelum tiap
        // iterasi; pastikan bacaannya benar-benar tersimpan lewat pesan suksesnya.
        let mut order = RadiologiOrder::find(order_id).await?.expect("order radiologi");
        laravel::model::update!(order {
            status: "diverifikasi".to_owned()
        })
        .await?;
        app.post(alamat.clone())
            .acting_as(pengguna)
            .from(dari)
            .form(isi.clone())
            .await
            .assert_redirect()
            .assert_session_has("success", "Hasil radiologi tersimpan dan order ditutup.");
        Ok::<(), laravel::Error>(())
    })
    .await;

    Ok(())
}

/// Membatalkan order radiologi: baca order lalu perbarui status dan keterangannya.
#[ignore]
#[laravel::test]
#[allow(clippy::too_many_lines)]
async fn performa_penunjang_radiologi_batal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Radiografer", "ukur-radiologi-batal@example.com").await?;
    let pasien = dukungan::pasien("260120", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;
    app.post("/pelayanan-penunjang/radiologi")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/radiologi/create")
        .json(dukungan::form_radiologi(pendaftaran, pasien.id, "rutin", "false"))
        .await
        .assert_redirect();
    let order = dukungan::order_radiologi(pasien.id).await?;
    let isi = json!({ "catatan": "Pasien tidak jadi diperiksa hari ini." });
    let alamat = format!("/pelayanan-penunjang/radiologi/{}/batal", order.id);
    let dari = format!("/pelayanan-penunjang/radiologi/{}", order.id);

    let hitung = hitung_query::mulai();
    app.post(alamat.clone())
        .acting_as(&pengguna)
        .from(&dari)
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali batal order radiologi: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: izin (2), modul aktif (2), baca order (1),
    // perbarui order (1).
    assert_eq!(jumlah, 6, "terukur pada eksekusi pertama 2026-12-11: 6 kueri");

    let order_id = order.id;
    let (app, pengguna, isi, alamat, dari) = (&app, &pengguna, &isi, &alamat, &dari);
    periksa("batal order radiologi", Anggaran::Tulis, || async move {
        // Pembatalan bersifat final, jadi order dikembalikan ke draf sebelum tiap iterasi;
        // pastikan pembatalannya benar-benar terjadi lewat pesan suksesnya.
        let mut order = RadiologiOrder::find(order_id).await?.expect("order radiologi");
        laravel::model::update!(order {
            status: "draf".to_owned(),
            catatan: None,
        })
        .await?;
        app.post(alamat.clone())
            .acting_as(pengguna)
            .from(dari)
            .form(isi.clone())
            .await
            .assert_redirect()
            .assert_session_has("success", "Order radiologi dibatalkan.");
        Ok::<(), laravel::Error>(())
    })
    .await;

    Ok(())
}
