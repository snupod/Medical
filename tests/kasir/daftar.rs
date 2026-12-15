//! Test proses `kasir_daftar`: baca daftar transaksi kasir dengan saringnya dan rincian
//! satu faktur pada halaman pembayaran.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: catat pembayaran, daftar tersaring nomor rekam medis memuatnya, dan halaman
/// pembayaran satu faktur menampilkan rinciannya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_kasir_daftar(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("daftar-alur@example.com").await?;

    app.post("/kasir/add")
        .acting_as(&pengguna)
        .json(json!({
            "kode_faktur": "TND-DAF-0001",
            "no_rm": "D74001",
            "nama": "Pasien Daftar Kasir",
            "poli": "Poli Umum",
            "jenis_perawatan": "Rawat Jalan",
            "penjamin": "Umum",
            "data": json!({ "tindakan": [ { "jenis_tindakan": "Tindakan Daftar", "harga": 50000, "total": 50000 } ] }).to_string(),
            "total": 50000,
            "payment_method_1": "cash",
            "payment_nominal_1": 50000,
        }))
        .await
        .assert_ok();

    let halaman = app
        .get("/kasir?search_rm=D74001&per_page=10")
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has("kasirData")
        .has("filters")
        .equals("kasirData.total", 1)
        .equals("kasirData.data.0.kode_faktur", "TND-DAF-0001")
        .equals("kasirData.data.0.no_rm", "D74001")
        .equals("kasirData.data.0.nama", "Pasien Daftar Kasir")
        .equals("filters.search_rm", "D74001")
        .equals("filters.per_page", 10);

    let detail = app.get("/kasir/pembayaran/TND-DAF-0001").acting_as(&pengguna).await;
    detail
        .assert_ok()
        .assert_inertia()
        .has("tindakanTabel")
        .has("penjamin")
        .equals("kode_faktur", "TND-DAF-0001")
        .equals("tindakanTabel.0.nama_obat_tindakan", "Tindakan Daftar");

    Ok(())
}

/// Tanpa izin `kasir.view`, daftar dan halaman pembayaran ditolak 403; tanggal saring yang
/// tak sah diabaikan seperti saring lain (bukan galat).
#[laravel::test(app = aplikasi_uji)]
async fn gagal_kasir_daftar_tanpa_izin(app: Application) -> laravel::Result<()> {
    let tanpa_izin = dukungan::tanpa_peran("daftar-tanpa-izin@example.com").await?;
    app.get("/kasir").acting_as(&tanpa_izin).await.assert_forbidden();
    app.get("/kasir/pembayaran/TND-DAF-0001")
        .acting_as(&tanpa_izin)
        .await
        .assert_forbidden();

    let pengguna = dukungan::kasir("daftar-saring@example.com").await?;
    app.get("/kasir?start_date=bukan-tanggal&per_page=abc")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .has("kasirData");

    Ok(())
}

/// Membaca daftar berulang dengan saringan yang tak bertransaksi menampilkan daftar kosong
/// tanpa peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_kasir_daftar_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("daftar-hening@example.com").await?;

    for _ in 0..2 {
        app.get("/kasir?search_rm=RM-TAK-ADA-74009")
            .acting_as(&pengguna)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("kasirData.total", 0)
            .has_count("kasirData.data", 0)
            .equals("filters.search_rm", "RM-TAK-ADA-74009");
    }

    Ok(())
}

/// Halaman cetak bill menampilkan faktur terbayar dan rincian lunasnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_kasir_daftar_cetak_bill(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("daftar-cetak@example.com").await?;

    app.post("/kasir/add")
        .acting_as(&pengguna)
        .json(json!({
            "kode_faktur": "TND-CTK-0001",
            "no_rm": "D74002",
            "nama": "Pasien Cetak Kasir",
            "poli": "Poli Umum",
            "jenis_perawatan": "Rawat Jalan",
            "penjamin": "Umum",
            "data": json!({ "tindakan": [ { "jenis_tindakan": "Tindakan Cetak", "harga": 50000, "total": 50000 } ] }).to_string(),
            "total": 50000,
            "payment_method_1": "cash",
            "payment_nominal_1": 50000,
        }))
        .await
        .assert_ok();

    app.get("/kasir/TND-CTK-0001/cetak")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .component("module/kasir/cetak")
        .equals("cetak.kasir.kode_faktur", "TND-CTK-0001")
        .equals("cetak.kasir.nama", "Pasien Cetak Kasir")
        .equals("cetak.details.0.nama_obat_tindakan", "Tindakan Cetak");

    Ok(())
}

/// Kode faktur yang tidak dikenal menjawab 404 pada cetakan bill.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_kasir_daftar_cetak_bill_tak_ada(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("daftar-cetak-salah@example.com").await?;

    app.get("/kasir/TND-TAK-ADA-CTK/cetak")
        .acting_as(&pengguna)
        .await
        .assert_status(404);

    Ok(())
}
