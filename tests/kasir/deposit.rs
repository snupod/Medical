//! Test proses `kasir_deposit`: setor, tarik, saldo tidak boleh negatif, dan bayar tagihan.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: setor, tarik, dan saldo deposit mengikuti.
#[laravel::test(app = aplikasi_uji)]
async fn alur_kasir_deposit(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("deposit-alur@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;

    app.post("/dana/deposit/setor")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id, "nominal": 300000, "referensi": "Setoran awal" }))
        .await
        .assert_redirect();
    app.post("/dana/deposit/tarik")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id, "nominal": 120000 }))
        .await
        .assert_redirect();

    let saldo = app::modules::kasir::dana::saldo_deposit(pasien.id).await?;
    assert_eq!(saldo, 180_000.0);

    let kartu = app::modules::kasir::Deposit::query()
        .filter(app::modules::kasir::Deposit::pasien_id.eq(pasien.id))
        .order_by(app::modules::kasir::Deposit::id.desc())
        .first()
        .await?
        .expect("kartu deposit ada");
    assert_eq!(kartu.jenis, "tarik");
    assert_eq!(kartu.saldo.to_f64(), Some(180_000.0));

    Ok(())
}

/// Penarikan yang melebihi saldo ditolak dengan pesan lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_kasir_deposit_saldo_tidak_cukup(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("deposit-gagal@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;

    app.post("/dana/deposit/tarik")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id, "nominal": 1000 }))
        .await
        .assert_status(422);

    app.post("/dana/deposit/setor")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id, "nominal": 50000 }))
        .await
        .assert_redirect();
    app.post("/dana/deposit/tarik")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id, "nominal": 60000 }))
        .await
        .assert_status(422);

    Ok(())
}

/// Tagihan dibayar dengan deposit: tarik dengan referensi nomor tagihan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_kasir_deposit_bayar_tagihan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("deposit-tagihan@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    dukungan::deposit("261209-0001", pasien.id, 200_000.0).await?;
    let tagihan = dukungan::tagihan("261209-0100", true, 150_000.0).await?;

    app.post(format!("/dana/deposit/bayar-tagihan/{}", tagihan.id))
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id, "nominal": 150000 }))
        .await
        .assert_redirect();

    let kartu = app::modules::kasir::Deposit::query()
        .order_by(app::modules::kasir::Deposit::id.desc())
        .first()
        .await?
        .expect("kartu deposit ada");
    assert_eq!(kartu.saldo.to_f64(), Some(50_000.0));
    assert!(kartu.referensi.as_deref().is_some_and(|r| r.contains(&tagihan.nomor)));

    Ok(())
}

/// Pembayaran deposit melebihi nilai tagihan ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_kasir_deposit_melebihi_tagihan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("deposit-melebihi@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    dukungan::deposit("261209-0002", pasien.id, 500_000.0).await?;
    let tagihan = dukungan::tagihan("261209-0101", true, 150_000.0).await?;

    app.post(format!("/dana/deposit/bayar-tagihan/{}", tagihan.id))
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id, "nominal": 200000 }))
        .await
        .assert_status(422);

    Ok(())
}
