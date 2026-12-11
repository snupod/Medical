//! Test proses `apotek_depo`: depo farmasi, stoknya, dan distribusi keluar.

use app::modules::apotek::DepoStok;
use jiff::civil::Date;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{depo, pengguna_peran, siapkan};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Halaman depo menampilkan daftar depo beserta stok per depo.
#[laravel::test(app = aplikasi_uji)]
async fn alur_apotek_depo(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-depo@example.com").await?;
    let depo_id = depo("D1").await?;

    app.get("/depo").acting_as(&pengguna).await.assert_ok().assert_inertia();

    app.post("/depo")
        .acting_as(&pengguna)
        .from("/depo")
        .form(json!({ "kode": "D2", "nama": "Depo Rawat Inap" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Depo farmasi ditambahkan.");

    app.post(format!("/depo/{depo_id}/stok"))
        .acting_as(&pengguna)
        .from("/depo")
        .form(json!({ "kode_barang": "BRG-01", "qty": "5" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Stok depo ditambahkan.");
    let stok = DepoStok::query()
        .filter(DepoStok::depo_id.eq(depo_id) & DepoStok::kode_barang.eq("BRG-01"))
        .first()
        .await?
        .expect("stok ada");
    assert_eq!(
        stok.qty.to_f64(),
        Some(15.0),
        "penambahan menumpuk pada baris yang sama"
    );
    Ok(())
}

/// Distribusi mengurangi stok dan menyebut sisanya; barang belum tercatat ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_apotek_depo_distribusi(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-depo-distribusi@example.com").await?;
    let depo_id = depo("D3").await?;

    app.post(format!("/depo/{depo_id}/distribusi"))
        .acting_as(&pengguna)
        .from("/depo")
        .form(json!({ "kode_barang": "BRG-01", "qty": "4", "no_rawat": "RS/1" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Stok didistribusikan. Sisa: 6.");
    let stok = DepoStok::query()
        .filter(DepoStok::depo_id.eq(depo_id) & DepoStok::kode_barang.eq("BRG-01"))
        .first()
        .await?
        .expect("stok ada");
    assert_eq!(stok.qty.to_f64(), Some(6.0));

    app.post(format!("/depo/{depo_id}/distribusi"))
        .acting_as(&pengguna)
        .from("/depo")
        .form(json!({ "kode_barang": "BRG-99", "qty": "1" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Barang BRG-99 belum tercatat pada depo ini.");
    Ok(())
}

/// Stok kurang dan jumlah nol ditolak dengan pesan yang sama seperti lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_depo_stok_kurang(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-depo-kurang@example.com").await?;
    let depo_id = depo("D4").await?;

    app.post(format!("/depo/{depo_id}/distribusi"))
        .acting_as(&pengguna)
        .from("/depo")
        .form(json!({ "kode_barang": "BRG-01", "qty": "99" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Stok tidak mencukupi. Sisa tersedia: 10.");
    app.post(format!("/depo/{depo_id}/stok"))
        .acting_as(&pengguna)
        .from("/depo")
        .form(json!({ "kode_barang": "BRG-01", "qty": "0" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Jumlah harus lebih dari nol.");
    Ok(())
}

/// Tanpa izin kelola atau distribusi ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_depo_tanpa_izin(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("apotek-depo-izin@example.com").await?;
    let apoteker = pengguna_peran("Kasir", "apotek-depo-kasir@example.com").await?;
    app.post("/depo")
        .acting_as(&apoteker)
        .form(json!({ "kode": "DX", "nama": "Depo X" }))
        .await
        .assert_forbidden();
    app.post("/depo/1/distribusi")
        .acting_as(&apoteker)
        .form(json!({ "kode_barang": "BRG-01", "qty": "1" }))
        .await
        .assert_forbidden();
    Ok(())
}

/// Kode depo unik dan tanpa peringatan pada alur yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_apotek_depo_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-depo-hening@example.com").await?;
    let tanggal = Date::constant(2026, 12, 9);
    let _ = tanggal;
    app.post("/depo")
        .acting_as(&pengguna)
        .from("/depo")
        .form(json!({ "kode": "DH", "nama": "Depo Hening" }))
        .await
        .assert_redirect();
    app.post("/depo")
        .acting_as(&pengguna)
        .from("/depo")
        .form(json!({ "kode": "DH", "nama": "Depo Ganda" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Kode depo sudah dipakai.");
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM depo_farmasis")
        .scalar()
        .await?
        .expect("ada");
    assert_eq!(jumlah, 1);
    Ok(())
}
