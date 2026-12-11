//! Test proses `apotek_faktur_prabayar`: faktur, baris prabayar, dan potongan stok FEFO.

use app::modules::apotek::{Apotek, ApotekPrebayar, StokApotek};
use jiff::civil::Date;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{buat_pasien, siapkan, stok_batch};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

fn form(pasien_id: i64, no_rm: &str, faktur: &str, baris: serde_json::Value) -> serde_json::Value {
    json!({
        "no_rm": no_rm,
        "pasien_id": pasien_id.to_string(),
        "nama": "Pasien Faktur",
        "resep": "resep",
        "faktur_apotek": faktur,
        "penjamin": "UMUM",
        "sub_total_hidden": "20",
        "total_hidden": "20",
        "tabel_apotek_harga_hidden": baris.to_string(),
    })
}

/// Faktur tersimpan, baris prabayarnya ikut, dan stok terpotong FEFO (kedaluwarsa terdekat dulu).
#[laravel::test(app = aplikasi_uji)]
async fn alur_apotek_faktur_prabayar(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-faktur@example.com").await?;
    let pasien_id = buat_pasien("Pasien Faktur", "L", Date::constant(1990, 1, 1)).await?;
    let no_rm = "000001";
    let jauh = stok_batch("OBT-01", "Obat Contoh", 10.0, Date::constant(2027, 12, 31)).await?;
    let dekat = stok_batch("OBT-01", "Obat Contoh", 10.0, Date::constant(2027, 1, 31)).await?;

    app.post("/apotek/add")
        .acting_as(&pengguna)
        .from("/apotek")
        .form(form(
            pasien_id,
            no_rm,
            "RSP-20261209-00001",
            json!([{ "kode": "OBT-01", "nama": "Obat Contoh", "harga": 10.0, "qty": 3.0, "total": 30.0 }]),
        ))
        .await
        .assert_redirect()
        .assert_session_has(
            "success",
            "Data berhasil disimpan. Silakan verifikasi di kasir sebelum pengambilan obat.",
        );

    let faktur = Apotek::query()
        .order_by(Apotek::id.desc())
        .first()
        .await?
        .expect("faktur ada");
    assert_eq!(faktur.kode_faktur, "RSP-20261209-00001");
    assert_eq!(faktur.status_kasir, 0, "pembayarannya milik kasir");
    let prabayar = ApotekPrebayar::query()
        .filter(ApotekPrebayar::kode_faktur.eq("RSP-20261209-00001"))
        .first()
        .await?
        .expect("baris prabayar ada");
    assert_eq!(prabayar.kode_obat_alkes, "OBT-01");

    // FEFO: batch paling dekat kedaluwarsa dipakai lebih dulu.
    let dekat = StokApotek::find(dekat).await?.expect("batch dekat ada");
    let jauh = StokApotek::find(jauh).await?.expect("batch jauh ada");
    assert_eq!(dekat.qty.to_f64(), Some(7.0));
    assert_eq!(jauh.qty.to_f64(), Some(10.0));
    Ok(())
}

/// API nomor faktur dan pasien beli bebas mengembalikan nomor berurutan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_apotek_faktur_prabayar_nomor_berurutan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-faktur-nomor@example.com").await?;
    let kode: serde_json::Value = app
        .post("/api/apotek/kodeFaktur")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .json();
    assert!(kode["kode"].as_str().expect("kode teks").starts_with("RSP-"));
    let bebas: serde_json::Value = app
        .get("/api/apotek/BeliBebas")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .json();
    assert_eq!(bebas["no_rm"].as_str(), Some("BBS-0001"));
    Ok(())
}

/// Faktur dengan nomor yang sama ditolak; stok kurang menolak seluruh transaksinya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_faktur_prabayar_ganda_dan_stok_kurang(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-faktur-ganda@example.com").await?;
    let pasien_id = buat_pasien("Pasien Ganda", "L", Date::constant(1990, 1, 1)).await?;
    stok_batch("OBT-01", "Obat Contoh", 1.0, Date::constant(2027, 1, 31)).await?;

    app.post("/apotek/add")
        .acting_as(&pengguna)
        .from("/apotek")
        .form(form(
            pasien_id,
            "000001",
            "RSP-20261209-00001",
            json!([{ "kode": "OBT-01", "qty": 1.0 }]),
        ))
        .await
        .assert_redirect();
    app.post("/apotek/add")
        .acting_as(&pengguna)
        .from("/apotek")
        .form(form(
            pasien_id,
            "000001",
            "RSP-20261209-00001",
            json!([{"kode": "OBT-01", "qty": 1.0}]),
        ))
        .await
        .assert_redirect()
        .assert_session_has("error", "faktur_apotek: Transaksi sudah pernah dilakukan.");

    app.post("/apotek/add")
        .acting_as(&pengguna)
        .from("/apotek")
        .form(form(
            pasien_id,
            "000001",
            "RSP-20261209-00002",
            json!([{ "kode": "OBT-01", "qty": 5.0 }]),
        ))
        .await
        .assert_redirect()
        .assert_session_has("error", "Stok OBT-01 tidak cukup. Diminta 5, tersedia 0.");

    // Faktur yang gagal stok tidak menyisakan faktur maupun baris prabayar.
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM apoteks").scalar().await?.expect("ada");
    assert_eq!(jumlah, 1);
    let prabayar: i64 = db::query!("SELECT COUNT(*) FROM apotek_prebayars")
        .scalar()
        .await?
        .expect("ada");
    assert_eq!(prabayar, 1);
    Ok(())
}

/// Tanpa izin `apotek.resep_create` faktur tidak dapat diterbitkan.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_faktur_prabayar_tanpa_izin(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("apotek-faktur-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "apotek-faktur-perawat@example.com").await?;
    app.post("/apotek/add")
        .acting_as(&perawat)
        .form(form(1, "000001", "RSP-20261209-00001", json!([])))
        .await
        .assert_forbidden();
    Ok(())
}

/// Tanpa peringatan pada faktur yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_apotek_faktur_prabayar_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-faktur-hening@example.com").await?;
    let pasien_id = buat_pasien("Pasien Hening", "L", Date::constant(1990, 1, 1)).await?;
    app.post("/apotek/add")
        .acting_as(&pengguna)
        .from("/apotek")
        .form(form(pasien_id, "000001", "RSP-20261209-00001", json!([])))
        .await
        .assert_redirect();
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM apoteks").scalar().await?.expect("ada");
    assert_eq!(jumlah, 1);
    Ok(())
}
