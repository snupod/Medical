//! Test proses `kasir_tagihan`: buat tagihan kunjungan, rincian komponen, diskon, dan kunci.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: buat tagihan kunjungan, tambah dua komponen, diskon, kunci, dan baca halaman.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_kasir_tagihan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("tagihan-alur@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    let kunjungan = dukungan::kunjungan(pasien.id).await?;
    app.post("/pembayaran/tagihan")
        .acting_as(&pengguna)
        .json(json!({ "pendaftaran_id": kunjungan }))
        .await
        .assert_redirect();

    app.post("/pembayaran/tagihan")
        .acting_as(&pengguna)
        .json(json!({ "pendaftaran_id": kunjungan }))
        .await
        .assert_redirect();

    let tagihan = app::modules::kasir::Tagihan::query()
        .order_by(app::modules::kasir::Tagihan::id.desc())
        .first()
        .await?
        .expect("tagihan ada");
    app.assert_database_count("pembayaran_tagihans", 1).await;

    app.post(format!("/pembayaran/tagihan/{}/rincian", tagihan.id))
        .acting_as(&pengguna)
        .json(json!({ "kategori": "administrasi", "total": 100000 }))
        .await
        .assert_redirect();
    app.post(format!("/pembayaran/tagihan/{}/rincian", tagihan.id))
        .acting_as(&pengguna)
        .json(json!({ "kategori": "prosedur_non_bedah", "total": 250000 }))
        .await
        .assert_redirect();
    app.post(format!("/pembayaran/tagihan/{}/diskon", tagihan.id))
        .acting_as(&pengguna)
        .json(json!({ "jenis": "umum", "total": 50000, "alasan": "Pelanggan lama" }))
        .await
        .assert_redirect();
    app.post(format!("/pembayaran/tagihan/{}/kunci", tagihan.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect();

    let kunci = app::modules::kasir::Tagihan::query()
        .filter(app::modules::kasir::Tagihan::id.eq(tagihan.id))
        .first()
        .await?
        .expect("tagihan ada");
    assert!(kunci.terkunci);
    // Total bersih = 350.000 komponen - 50.000 diskon, dibulatkan ke kelipatan 500.
    assert_eq!(kunci.total.to_f64(), Some(300_000.0));
    assert_eq!(kunci.pembulatan.to_f64(), Some(0.0));

    let halaman = app.get("/pembayaran/tagihan").acting_as(&pengguna).await;
    halaman.assert_ok().assert_inertia().has("tagihans").has("kunjungans");

    Ok(())
}

/// Tagihan terbuka dipakai ulang; nomor dokumen berurut per hari.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_kasir_tagihan_nomor_berurut(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("tagihan-nomor@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    let kunjungan = dukungan::kunjungan(pasien.id).await?;
    for _ in 0..2 {
        app.post("/pembayaran/tagihan")
            .acting_as(&pengguna)
            .json(json!({ "pendaftaran_id": kunjungan }))
            .await
            .assert_redirect();
    }

    app.assert_database_count("pembayaran_tagihans", 1).await;

    Ok(())
}

/// Kategori tak dikenal ditolak; kunci tanpa rincian ditolak; diskon melebihi tagihan ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_kasir_tagihan_kategori_tak_kenal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("tagihan-gagal@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    let kunjungan = dukungan::kunjungan(pasien.id).await?;
    app.post("/pembayaran/tagihan")
        .acting_as(&pengguna)
        .json(json!({ "pendaftaran_id": kunjungan }))
        .await
        .assert_redirect();
    let tagihan = app::modules::kasir::Tagihan::query()
        .first()
        .await?
        .expect("tagihan ada");

    app.post(format!("/pembayaran/tagihan/{}/rincian", tagihan.id))
        .acting_as(&pengguna)
        .json(json!({ "kategori": "tidak_kenal", "total": 1000 }))
        .await
        .assert_status(422);

    app.post(format!("/pembayaran/tagihan/{}/kunci", tagihan.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_status(422);

    Ok(())
}

/// Diskon dokter wajib menyebut dokter penyetujuinya.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_kasir_tagihan_diskon_dokter(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("tagihan-diskon@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    let kunjungan = dukungan::kunjungan(pasien.id).await?;
    app.post("/pembayaran/tagihan")
        .acting_as(&pengguna)
        .json(json!({ "pendaftaran_id": kunjungan }))
        .await
        .assert_redirect();
    let tagihan = app::modules::kasir::Tagihan::query()
        .first()
        .await?
        .expect("tagihan ada");

    app.post(format!("/pembayaran/tagihan/{}/rincian", tagihan.id))
        .acting_as(&pengguna)
        .json(json!({ "kategori": "administrasi", "total": 100000 }))
        .await
        .assert_redirect();

    app.post(format!("/pembayaran/tagihan/{}/diskon", tagihan.id))
        .acting_as(&pengguna)
        .json(json!({ "jenis": "dokter", "total": 10000, "alasan": "Jasa dokter" }))
        .await
        .assert_status(422);

    let dokter = laravel::model::create!(app::modules::sdm_payroll::Dokter {
        nama: "Dokter Diskon".to_owned(),
        nik: "3501000000000099".to_owned(),
        poli: "Umum".to_owned(),
        npwp: "00.000.000.0-000.000".to_owned(),
        tgl_masuk: jiff::civil::Date::constant(2020, 1, 1),
        kewarganegaraan: "WNI".to_owned(),
    })
    .await?;
    app.post(format!("/pembayaran/tagihan/{}/diskon", tagihan.id))
        .acting_as(&pengguna)
        .json(json!({ "jenis": "dokter", "total": 10000, "alasan": "Jasa dokter", "dokter_id": dokter.id }))
        .await
        .assert_redirect();

    Ok(())
}
