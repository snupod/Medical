//! Test proses `gudang_barang_bhp`: master barang gudang, mutasi ledger, dan
//! pengeluaran BHP dengan FEFO.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Simpan dan ubah master barang gudang; kodenya wajib unik.
#[laravel::test(app = aplikasi_uji)]
async fn alur_gudang_barang_bhp(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-bhp@example.com").await?;

    app.post("/gudang/barang")
        .acting_as(&pengguna)
        .from("/gudang/barang")
        .form(json!({ "kode": "BHP-01", "nama": "Sarung Tangan", "satuan": "pasang", "aktif": "1" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Barang gudang berhasil disimpan.");

    let id: i64 = db::query!("SELECT id FROM gudang_barangs")
        .scalar()
        .await?
        .expect("barang");
    let aktif: i64 = db::query!("SELECT aktif FROM gudang_barangs WHERE id = {id}")
        .scalar()
        .await?
        .expect("aktif");
    assert_eq!(aktif, 1, "bawaan aktif");

    app.put(format!("/gudang/barang/{id}"))
        .acting_as(&pengguna)
        .from("/gudang/barang")
        .form(json!({ "kode": "BHP-01", "nama": "Sarung Tangan Latex", "aktif": "0" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Barang gudang diperbarui.");

    let nama: String = db::query!("SELECT nama FROM gudang_barangs WHERE id = {id}")
        .scalar()
        .await?
        .expect("nama");
    assert_eq!(nama, "Sarung Tangan Latex");

    let halaman = app.get("/gudang/barang?cari=latex").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("daftar.data.0.nama", "Sarung Tangan Latex")
        .equals("filters.cari", "latex");

    Ok(())
}

/// Pengeluaran BHP memakai FEFO: batch berlaku terdekat habis dulu, mutasi ledger
/// tercatat dengan sebelum dan sesudahnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_barang_bhp_fefo(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-bhp-fefo@example.com").await?;
    dukungan::barang_gudang("BHP-01", "Sarung Tangan").await?;

    app.post("/gudang/barang/keluarkan")
        .acting_as(&pengguna)
        .from("/gudang/barang")
        .json(json!({
            "items": [{ "kode": "BHP-01", "qty": 6 }],
            "ruang": "IGD",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Barang keluar: 2 mutasi ledger.");

    let stok: Vec<(String, String)> = db::query!("SELECT batch, CAST(stok AS CHAR) FROM gudang_stoks ORDER BY id")
        .select_as()
        .await?;
    let sisa: Vec<i64> = stok
        .iter()
        .map(|(_, nilai)| nilai.parse::<f64>().map(|v| v as i64).unwrap_or(-1))
        .collect();
    assert_eq!(sisa, vec![0, 6], "FEFO: batch terdekat habis dulu");

    let mutasi: Vec<(i64, String)> =
        db::query!("SELECT CAST(qty AS SIGNED), tipe FROM gudang_mutasi_stoks ORDER BY id")
            .select_as()
            .await?;
    assert_eq!(
        mutasi,
        vec![(5, "keluar".to_owned()), (1, "keluar".to_owned())],
        "batch terdekat dikeluarkan dulu"
    );

    let halaman = app
        .get(format!("/gudang/barang/{}/mutasi", id_barang().await?))
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("mutasi.data.0.qty_sesudah", 6.0);

    Ok(())
}

/// Pengeluaran melebihi stok ditolak dan tidak menyisakan mutasi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_barang_bhp_stok_kurang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-bhp-salah@example.com").await?;
    dukungan::barang_gudang("BHP-01", "Sarung Tangan").await?;

    app.post("/gudang/barang/keluarkan")
        .acting_as(&pengguna)
        .from("/gudang/barang")
        .json(json!({ "items": [{ "kode": "BHP-01", "qty": 100 }] }))
        .await
        .assert_redirect()
        .assert_session_present("error");

    assert_eq!(
        db::table("gudang_mutasi_stoks").count().await?,
        0,
        "tidak ada mutasi parsial"
    );
    let stok: Vec<String> = db::query!("SELECT CAST(stok AS CHAR) FROM gudang_stoks")
        .select_as()
        .await?;
    assert!(
        stok.iter().all(|s| s.parse::<f64>().unwrap_or(-1.0) > 0.0),
        "stok tidak berubah"
    );

    Ok(())
}

/// Kode barang gudang yang sudah dipakai ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_barang_bhp_kode_ganda(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-bhp-ganda@example.com").await?;

    app.post("/gudang/barang")
        .acting_as(&pengguna)
        .from("/gudang/barang")
        .form(json!({ "kode": "BHP-01", "nama": "Pertama" }))
        .await
        .assert_redirect();

    app.post("/gudang/barang")
        .acting_as(&pengguna)
        .from("/gudang/barang")
        .form(json!({ "kode": "BHP-01", "nama": "Kedua" }))
        .await
        .assert_status(422);

    Ok(())
}

/// Pemakaian berulang sampai habis tidak menyisakan stok negatif.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_gudang_barang_bhp_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-bhp-hening@example.com").await?;
    dukungan::barang_gudang("BHP-01", "Sarung Tangan").await?;

    for _ in 0..2 {
        app.post("/gudang/barang/keluarkan")
            .acting_as(&pengguna)
            .from("/gudang/barang")
            .json(json!({ "items": [{ "kode": "BHP-01", "qty": 6 }] }))
            .await
            .assert_redirect();
    }

    let mutasi: Vec<i64> = db::query!("SELECT COUNT(*) FROM gudang_mutasi_stoks")
        .select_as()
        .await?;
    assert_eq!(mutasi, vec![3], "pemakaian kedua menghabiskan sisa tanpa negatif");
    let negatif: i64 = db::query!("SELECT COUNT(*) FROM gudang_stoks WHERE stok < 0")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(negatif, 0);

    Ok(())
}

/// Id barang gudang pertama.
async fn id_barang() -> laravel::Result<i64> {
    db::query!("SELECT id FROM gudang_barangs LIMIT 1")
        .scalar()
        .await?
        .ok_or_else(|| laravel::Error::msg("barang tidak ada"))
}
