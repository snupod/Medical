//! Test proses `kasir_bayar` dan `kasir_daftar`: catat pembayaran faktur dengan integritas
//! rincian dan baca daftar transaksinya.

use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: pratinjau rincian faktur, catat pembayaran, baca daftar, halaman pembayaran.
#[laravel::test(app = aplikasi_uji)]
async fn alur_kasir_bayar(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("bayar-alur@example.com").await?;
    let tanggal = jiff::civil::date(2026, 12, 9);
    dukungan::faktur_dan_rincian("TND-20261209-0001", "000001", tanggal).await?;

    let pratinjau = app
        .post("/api/kasir/previewData")
        .acting_as(&pengguna)
        .json(json!({ "kode_faktur": "TND-20261209-0001" }))
        .await;
    pratinjau.assert_ok();

    let bayar = app
        .post("/kasir/add")
        .acting_as(&pengguna)
        .json(json!({
            "kode_faktur": "TND-20261209-0001",
            "no_rm": "000001",
            "nama": "Pasien Uji Kasir",
            "poli": "Poli Umum",
            "jenis_perawatan": "Rawat Jalan",
            "penjamin": "Umum",
            "data": json!({
                "tindakan": [
                    { "jenis_tindakan": "Tindakan A", "harga": 25000, "total": 25000 },
                    { "jenis_tindakan": "Tindakan B", "harga": 25000, "total": 25000 }
                ]
            }).to_string(),
            "total": 50000,
            "payment_method_1": "cash",
            "payment_nominal_1": 60000,
        }))
        .await;
    bayar.assert_ok();

    let halaman = app.get("/kasir").acting_as(&pengguna).await;
    halaman.assert_ok().assert_inertia().has("kasirData").has("filters");
    let detail = app
        .get("/kasir/pembayaran/TND-20261209-0001")
        .acting_as(&pengguna)
        .await;
    detail.assert_ok().assert_inertia().has("tindakanTabel").has("penjamin");

    app.assert_database_count("kasirs", 1).await;
    app.assert_database_count("kasir_details", 2).await;

    Ok(())
}

/// Kembalian dihitung server dan faktur ganda ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_kasir_bayar_kembalian(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("bayar-kembalian@example.com").await?;
    let tanggal = jiff::civil::date(2026, 12, 9);
    dukungan::faktur_dan_rincian("TND-20261209-0002", "000002", tanggal).await?;

    app.post("/kasir/add")
        .acting_as(&pengguna)
        .json(json!({
            "kode_faktur": "TND-20261209-0002",
            "no_rm": "000002",
            "nama": "Pasien Uji Kasir",
            "poli": "Poli Umum",
            "jenis_perawatan": "Rawat Jalan",
            "penjamin": "Umum",
            "data": json!({ "tindakan": [ { "harga": 50000, "total": 50000 } ] }).to_string(),
            "total": 50000,
            "payment_method_1": "cash",
            "payment_nominal_1": 55000,
        }))
        .await
        .assert_ok();

    let kasir = app::modules::kasir::Kasir::query()
        .filter(app::modules::kasir::Kasir::kode_faktur.eq("TND-20261209-0002"))
        .first()
        .await?
        .expect("faktur ada");
    assert_eq!(kasir.kembalian.to_f64(), Some(5000.0));

    // Faktur yang sudah dibayar tidak dapat dibayar lagi.
    app.post("/kasir/add")
        .acting_as(&pengguna)
        .json(json!({
            "kode_faktur": "TND-20261209-0002",
            "no_rm": "000002",
            "nama": "Pasien Uji Kasir",
            "poli": "Poli Umum",
            "jenis_perawatan": "Rawat Jalan",
            "penjamin": "Umum",
            "data": json!({ "tindakan": [ { "harga": 50000, "total": 50000 } ] }).to_string(),
            "total": 50000,
            "payment_method_1": "cash",
            "payment_nominal_1": 50000,
        }))
        .await
        .assert_status(409);

    Ok(())
}

/// Total klien yang tidak cocok dengan rincian ditolak 409; pembayaran kurang ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_kasir_bayar_total_tidak_cocok(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("bayar-salah@example.com").await?;
    let tanggal = jiff::civil::date(2026, 12, 9);
    dukungan::faktur_dan_rincian("TND-20261209-0003", "000003", tanggal).await?;

    app.post("/kasir/add")
        .acting_as(&pengguna)
        .json(json!({
            "kode_faktur": "TND-20261209-0003",
            "no_rm": "000003",
            "nama": "Pasien Uji Kasir",
            "poli": "Poli Umum",
            "jenis_perawatan": "Rawat Jalan",
            "penjamin": "Umum",
            "data": json!({ "tindakan": [ { "harga": 50000, "total": 50000 } ] }).to_string(),
            "total": 90000,
            "payment_method_1": "cash",
            "payment_nominal_1": 90000,
        }))
        .await
        .assert_status(409);

    // Pembayaran kurang dari tagihan ditolak dengan pesan kekurangannya.
    let kurang = app
        .post("/kasir/add")
        .acting_as(&pengguna)
        .json(json!({
            "kode_faktur": "TND-20261209-0003",
            "no_rm": "000003",
            "nama": "Pasien Uji Kasir",
            "poli": "Poli Umum",
            "jenis_perawatan": "Rawat Jalan",
            "penjamin": "Umum",
            "data": json!({ "tindakan": [ { "harga": 50000, "total": 50000 } ] }).to_string(),
            "total": 50000,
            "payment_method_1": "cash",
            "payment_nominal_1": 10000,
        }))
        .await;
    kurang.assert_status(422);

    Ok(())
}

/// Tanpa izin transaksi, pencatatan ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_kasir_bayar_tanpa_izin(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::tanpa_peran("bayar-tanpa-izin@example.com").await?;

    app.post("/kasir/add")
        .acting_as(&pengguna)
        .json(json!({
            "kode_faktur": "TND-20261209-0004",
            "no_rm": "000004",
            "nama": "Pasien Uji Kasir",
            "poli": "Poli Umum",
            "jenis_perawatan": "Rawat Jalan",
            "penjamin": "Umum",
            "data": "{}",
            "total": 0,
            "payment_method_1": "cash",
            "payment_nominal_1": 0,
        }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Alur dengan kait lintas modul: faktur apotek berstatus kasir dan rincian tindakan kunjungan
/// berubah setelah pembayaran tercatat; halaman pembayaran memuat master tindakan tambahan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_kasir_bayar_kait_terbayar(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("bayar-kait@example.com").await?;
    let tanggal = jiff::civil::date(2026, 12, 9);
    let nomor_register = "2026/12/09/000005";
    dukungan::faktur_dan_rincian("RSP-20261209-0005", "000005", tanggal).await?;
    let _faktur_apotek = dukungan::faktur_apotek("RSP-20261209-0005", "000005", tanggal).await?;
    let tindakan = dukungan::tindakan_soap(nomor_register, "Tindakan A").await?;
    assert_eq!(tindakan.status_kasir, "0", "sebelum dibayar masih menunggu kasir");

    let bayar = app
        .post("/kasir/add")
        .acting_as(&pengguna)
        .json(json!({
            "kode_faktur": "RSP-20261209-0005",
            "no_rawat": nomor_register,
            "no_rm": "000005",
            "nama": "Pasien Uji Kasir",
            "poli": "Poli Umum",
            "jenis_perawatan": "Rawat Jalan",
            "penjamin": "Umum",
            "data": json!({ "tindakan": [ { "harga": 25000, "total": 25000 } ] }).to_string(),
            "total": 25000,
            "payment_method_1": "cash",
            "payment_nominal_1": 30000,
        }))
        .await;
    bayar.assert_ok();

    let status = app::modules::apotek::status_kasir::status_kasir("RSP-20261209-0005").await?;
    assert_eq!(status, Some(1), "faktur apotek ditandai terbayar oleh kait kasir");
    let rincian = app::modules::pelayanan::SoapDokterTindakan::find(tindakan.id)
        .await?
        .expect("rincian tindakan ada");
    assert_eq!(
        rincian.status_kasir, "1",
        "rincian tindakan kunjungan ditandai terbayar"
    );

    // Pembayaran ulang yang ditolak tidak mengubah apa pun lagi; kaitnya idempoten.
    app.post("/kasir/add")
        .acting_as(&pengguna)
        .json(json!({
            "kode_faktur": "RSP-20261209-0005",
            "no_rawat": nomor_register,
            "no_rm": "000005",
            "nama": "Pasien Uji Kasir",
            "poli": "Poli Umum",
            "jenis_perawatan": "Rawat Jalan",
            "penjamin": "Umum",
            "data": json!({ "tindakan": [ { "harga": 25000, "total": 25000 } ] }).to_string(),
            "total": 25000,
            "payment_method_1": "cash",
            "payment_nominal_1": 25000,
        }))
        .await
        .assert_status(409);

    Ok(())
}

/// Halaman pembayaran memuat prop `tindakanTambahan` dari master: kategori dan tindakannya
/// beserta tarif per peran, bentuk sama dengan halaman lama.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_kasir_daftar_tindakan_tambahan(app: Application) -> laravel::Result<()> {
    use app::modules::master::{KategoriTindakan, Tindakan};

    let pengguna = dukungan::kasir("bayar-tambahan@example.com").await?;
    let kategori = create!(KategoriTindakan {
        nama: "Tindakan Bedah".to_owned()
    })
    .await?;
    create!(Tindakan {
        kode: "TD-01".to_owned(),
        nama: "Incisi Abses".to_owned(),
        kategori_id: Some(kategori.id),
        tarif_dokter: laravel::numeric::Decimal::from(150_000),
        tarif_perawat: laravel::numeric::Decimal::from(100_000),
        tarif_total: laravel::numeric::Decimal::from(250_000),
    })
    .await?;

    app.get("/kasir/pembayaran/TND-TANPA-FAKTUR")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("tindakanTambahan.perawatan_kategori", 1)
        .equals("tindakanTambahan.perawatan_kategori.0.nama", "Tindakan Bedah")
        .has_count("tindakanTambahan.perawatan_tindakan", 1)
        .equals("tindakanTambahan.perawatan_tindakan.0.kategori", kategori.id)
        .equals("tindakanTambahan.perawatan_tindakan.0.tarif_dokter", 150_000.0);

    Ok(())
}
