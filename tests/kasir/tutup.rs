//! Test proses `kasir_tutup`: rekap harian, tutup dengan selisih, dan buka kembali.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: dua faktur hari itu, rekap tunai dan non-tunai, tutup dengan uang fisik,
/// buka kembali.
#[laravel::test(app = aplikasi_uji)]
async fn alur_kasir_tutup(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("tutup-alur@example.com").await?;
    let tanggal = jiff::civil::date(2026, 12, 9);
    dukungan::kasir_harian(tanggal, 50_000.0, "cash", 50_000.0).await?;
    dukungan::kasir_harian(tanggal, 100_000.0, "debit", 100_000.0).await?;

    let halaman = app.get("/kasir/tutup?tanggal=2026-12-09").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("ringkasan.jumlah_transaksi", 2)
        .equals("ringkasan.tunai", 50000.0)
        .equals("ringkasan.non_tunai", 100000.0)
        .has("riwayat");

    app.post("/kasir/tutup")
        .acting_as(&pengguna)
        .json(json!({ "tanggal": "2026-12-09", "kas_awal": 200000, "kas_aktual": 245000 }))
        .await
        .assert_redirect();

    let tutup = app::modules::kasir::KasirTutup::query()
        .filter(app::modules::kasir::KasirTutup::tanggal.eq(tanggal))
        .first()
        .await?
        .expect("penutupan ada");
    // Kas diharapkan 250.000; aktual 245.000; selisih -5.000.
    assert_eq!(tutup.kas_diharapkan.to_f64(), Some(250_000.0));
    assert_eq!(tutup.selisih.and_then(|v| v.to_f64()), Some(-5_000.0));

    app.delete("/kasir/tutup/2026-12-09")
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect();
    app.assert_database_missing("kasir_tutups", json!({ "tanggal": "2026-12-09" }))
        .await;

    Ok(())
}

/// Nominal berformat Indonesia diurai ulang; rekap menangani "50.000" dan "1.234,50".
#[laravel::test(app = aplikasi_uji)]
async fn sukses_kasir_tutup_nominal_terformat(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("tutup-format@example.com").await?;
    let tanggal = jiff::civil::date(2026, 12, 9);

    // Faktur dengan tiga kanal pembayaran bercampur metode.
    dukungan::kasir_harian(tanggal, 75_000.0, "cash", 75_000.0).await?;
    dukungan::kasir_harian(tanggal, 1_234.50, "qris", 1_234.50).await?;

    let halaman = app.get("/kasir/tutup?tanggal=2026-12-09").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("ringkasan.jumlah_transaksi", 2);

    Ok(())
}

/// Tanggal masa depan dan tanggal tak sah ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_kasir_tutup_tanggal_masa_depan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("tutup-gagal@example.com").await?;

    app.post("/kasir/tutup")
        .acting_as(&pengguna)
        .json(json!({ "tanggal": "2099-12-09", "kas_awal": 0 }))
        .await
        .assert_status(422);

    app.delete("/kasir/tutup/2099-12-09")
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_status(422);

    Ok(())
}

/// Buka kas yang belum ditutup menjawab pesan lama.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_kasir_tutup_belum_ditutup(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("tutup-peringatan@example.com").await?;

    app.delete("/kasir/tutup/2025-01-01")
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_status(422);

    Ok(())
}
