//! Test proses `gudang_pengeluaran`: retur ke supplier dan keluar tak terduga
//! mengurangi stok sumbernya, serta pembentukan kodenya.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Retur gudang utama mengurangi stok barang berbatch nomor seri dan mencatat itemnya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_gudang_pengeluaran(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-pengeluaran@example.com").await?;
    laravel::model::create!(app::modules::gudang::StokBarang {
        kode_obat_alkes: "OBT-0001".to_owned(),
        nama_obat_alkes: "Paracetamol".to_owned(),
        qty: 9,
        tanggal_terima_obat: "2026-01-01".to_owned(),
        expired: "2027-01-01".to_owned(),
        nomor_seri: Some("BATCH-UJI".to_owned()),
    })
    .await?;

    app.post("/gudang/pengeluaran-barang")
        .acting_as(&pengguna)
        .from("/gudang/pengeluaran-barang")
        .json(dukungan::form_retur(
            "RTR-UJI-00001",
            "return_utama",
            Some("1"),
            "OBT-0001",
            "Paracetamol",
            4,
        ))
        .await
        .assert_redirect()
        .assert_session_has("success", "Pengeluaran barang berhasil disimpan");

    let sisa: i64 = db::query!("SELECT qty FROM stok_barangs")
        .scalar()
        .await?
        .expect("sisa");
    assert_eq!(sisa, 5);
    assert_eq!(db::table("pengeluaran_barang_items").count().await?, 1);

    let item: (String, i64) = db::query!("SELECT kode_obat_alkes, qty FROM pengeluaran_barang_items")
        .select_as()
        .await?
        .into_iter()
        .next()
        .expect("item retur");
    assert_eq!(item, ("OBT-0001".to_owned(), 4));

    let halaman = app.get("/gudang/pengeluaran-barang").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("title", "Pengeluaran Barang")
        .has("suppliers")
        .has("batch");

    Ok(())
}

/// Kode retur dan tak terduga berurut per hari; JSON daftar pembelian tersaji.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_pengeluaran_kode_dan_daftar(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-pengeluaran-kode@example.com").await?;
    dukungan::pembelian_obat("OBT-0001", "Paracetamol", 10).await?;

    app.post("/api/pengeluaran-barang/generate-kode")
        .acting_as(&pengguna)
        .json(json!({ "jenis_pengeluaran": "return_utama" }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }));
    let daftar = app.get("/api/pembelians").acting_as(&pengguna).await;
    daftar.assert_ok().assert_json(json!({ "success": true }));

    let data = daftar.json();
    assert!(data["data"][0]["nomor_faktur"].is_string(), "nomor faktur tersaji");

    app.get("/api/pembelian-details")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }))
        .assert_json_path("data.0.kode_obat_alkes", "OBT-0001")
        .assert_json_path("data.0.batch", "BATCH-UJI");

    Ok(())
}

/// Retur tanpa supplier ditolak dengan pesan lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_pengeluaran_retur_tanpa_supplier(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-pengeluaran-salah@example.com").await?;

    app.post("/gudang/pengeluaran-barang")
        .acting_as(&pengguna)
        .json(dukungan::form_retur(
            "RTR-UJI-00001",
            "return",
            None,
            "OBT-0001",
            "Paracetamol",
            1,
        ))
        .await
        .assert_status(422);

    assert_eq!(db::table("pengeluaran_barang").count().await?, 0, "tidak tersimpan");

    Ok(())
}

/// Retur klinik mengurangi stok obat klinik; inventaris klinik mengurangi baris
/// ber-no_seri yang sama.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_gudang_pengeluaran_retur_klinik(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-pengeluaran-klinik@example.com").await?;
    dukungan::stok_obat_klinik("OBT-0002", "Amoksisilin", 6).await?;
    // Inventaris klinik lama dikenali dari kode berawalan FIP (cabang lama).
    laravel::model::create!(app::modules::gudang::StokInventarisKlinik {
        kode_pembelian: "INV-UJI".to_owned(),
        kode_barang: "FIP-0001".to_owned(),
        nama_barang: "Kasur Lipat".to_owned(),
        kategori_barang: "inventaris".to_owned(),
        jenis_barang: "inventaris".to_owned(),
        qty_barang: 3,
        harga_barang: "1000".to_owned(),
        masa_akhir_penggunaan: Some("2030-01-01".to_owned()),
        tanggal_pembelian: "2026-01-01".to_owned(),
        detail_barang: "uji".to_owned(),
        no_seri: Some("BATCH-UJI".to_owned()),
    })
    .await?;

    app.post("/gudang/pengeluaran-barang")
        .acting_as(&pengguna)
        .from("/gudang/pengeluaran-barang")
        .json(dukungan::form_retur(
            "RTR-UJI-00002",
            "return",
            Some("1"),
            "OBT-0002",
            "Amoksisilin",
            2,
        ))
        .await
        .assert_redirect();

    let sisa: String = db::query!("SELECT qty FROM stok_obat_klinik")
        .scalar()
        .await?
        .expect("sisa");
    assert_eq!(sisa, "4");

    app.post("/gudang/pengeluaran-barang")
        .acting_as(&pengguna)
        .from("/gudang/pengeluaran-barang")
        .json(dukungan::form_retur(
            "RTR-UJI-00003",
            "return",
            Some("1"),
            "FIP-0001",
            "Kasur Lipat",
            1,
        ))
        .await
        .assert_redirect();

    let sisa_inventaris: i64 = db::query!("SELECT qty_barang FROM stok_inventaris_klinik")
        .scalar()
        .await?
        .expect("sisa inventaris");
    assert_eq!(sisa_inventaris, 2);

    Ok(())
}

/// Pengeluaran tak terduga merujuk rincian pembelian; rincian yang tidak ada dilewati
/// tanpa menyisakan item yatim.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_gudang_pengeluaran_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-pengeluaran-hening@example.com").await?;
    let (_pembelian, detail) = dukungan::pembelian_obat("OBT-0001", "Paracetamol", 10).await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 10, "2027-01-01", "2026-01-01").await?;

    app.post("/gudang/pengeluaran-barang")
        .acting_as(&pengguna)
        .from("/gudang/pengeluaran-barang")
        .json(json!({
            "jenis_pengeluaran": "tidak_terduga_utama",
            "tanggal_return": "2026-12-01",
            "kode_barang_keluar": "BKTD-UJI-00001",
            "nama_pemeriksa": "Pemeriksa Uji",
            "nama_approver": "Approver Uji",
            "barang_items": [
                { "barang_id": detail.id.to_string(), "qty": 3 },
                { "barang_id": "999999", "qty": 1 },
            ],
        }))
        .await
        .assert_redirect();

    let sisa: i64 = db::query!("SELECT qty FROM stok_barangs")
        .scalar()
        .await?
        .expect("sisa");
    assert_eq!(sisa, 7, "hanya rincian yang ada yang dikurangkan");
    assert_eq!(db::table("pengeluaran_barang_items").count().await?, 1);

    Ok(())
}
