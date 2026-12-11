//! Test proses `kasir_va`: terbit, terbayar, kedaluwarsa, dan batal.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: terbit VA untuk tagihan terkunci, tandai terbayar, dan baca halaman dana.
#[laravel::test(app = aplikasi_uji)]
async fn alur_kasir_va(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("va-alur@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    let tagihan = dukungan::tagihan("261209-0200", true, 250_000.0).await?;

    app.post("/dana/va/terbit")
        .acting_as(&pengguna)
        .json(json!({
            "pembayaran_tagihan_id": tagihan.id,
            "akun": "8881001",
            "bank": "BCA",
            "pasien_id": pasien.id,
        }))
        .await
        .assert_redirect();

    let va = app::modules::kasir::VirtualAccount::query()
        .filter(app::modules::kasir::VirtualAccount::pembayaran_tagihan_id.eq(tagihan.id))
        .first()
        .await?
        .expect("VA ada");
    // Nominal VA mengikuti total tagihan terkunci.
    assert_eq!(va.nominal.to_f64(), Some(250_000.0));
    assert_eq!(va.status, "terbit");

    app.post(format!("/dana/va/{}/terbayar", va.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect();

    let lunas = app::modules::kasir::VirtualAccount::query()
        .filter(app::modules::kasir::VirtualAccount::id.eq(va.id))
        .first()
        .await?
        .expect("VA ada");
    assert_eq!(lunas.status, "dibayar");
    assert_eq!(lunas.dibayar_nominal.and_then(|v| v.to_f64()), Some(250_000.0));

    let halaman = app.get("/dana").acting_as(&pengguna).await;
    halaman.assert_ok().assert_inertia().has("va").has("tagihansTerkunci");

    Ok(())
}

/// VA yang masih terbit dapat dibatalkan; statusnya menjadi batal.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_kasir_va_batal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("va-batal-sukses@example.com").await?;
    let tagihan = dukungan::tagihan("261209-0203", true, 175_000.0).await?;

    app.post("/dana/va/terbit")
        .acting_as(&pengguna)
        .json(json!({ "pembayaran_tagihan_id": tagihan.id, "akun": "8882001" }))
        .await
        .assert_redirect();
    let va = app::modules::kasir::VirtualAccount::query()
        .filter(app::modules::kasir::VirtualAccount::pembayaran_tagihan_id.eq(tagihan.id))
        .first()
        .await?
        .expect("VA ada");
    assert_eq!(va.status, "terbit");

    app.post(format!("/dana/va/{}/batal", va.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect();

    let batal = app::modules::kasir::VirtualAccount::query()
        .filter(app::modules::kasir::VirtualAccount::id.eq(va.id))
        .first()
        .await?
        .expect("VA ada");
    assert_eq!(batal.status, "batal");

    Ok(())
}

/// Nominal terbayar yang tidak cocok ditolak dengan pesan lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_kasir_va_nominal_tidak_cocok(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("va-gagal@example.com").await?;
    let tagihan = dukungan::tagihan("261209-0201", true, 250_000.0).await?;

    app.post("/dana/va/terbit")
        .acting_as(&pengguna)
        .json(json!({ "pembayaran_tagihan_id": tagihan.id, "akun": "8881002" }))
        .await
        .assert_redirect();
    let va = app::modules::kasir::VirtualAccount::query()
        .first()
        .await?
        .expect("VA ada");

    app.post(format!("/dana/va/{}/terbayar", va.id))
        .acting_as(&pengguna)
        .json(json!({ "nominal": 200000 }))
        .await
        .assert_status(422);

    Ok(())
}

/// VA kedaluwarsa tidak menerima pembayaran; batal hanya untuk VA terbit.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_kasir_va_sudah_tidak_terbit(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("va-peringatan@example.com").await?;
    let tagihan = dukungan::tagihan("261209-0202", true, 100_000.0).await?;

    app.post("/dana/va/terbit")
        .acting_as(&pengguna)
        .json(json!({ "pembayaran_tagihan_id": tagihan.id, "akun": "8881003" }))
        .await
        .assert_redirect();
    let va = app::modules::kasir::VirtualAccount::query()
        .first()
        .await?
        .expect("VA ada");

    app.post(format!("/dana/va/{}/kadaluwarsa", va.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect();

    app.post(format!("/dana/va/{}/terbayar", va.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_status(422);
    app.post(format!("/dana/va/{}/batal", va.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_status(422);

    Ok(())
}
