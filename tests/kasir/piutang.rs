//! Test proses `kasir_piutang`: buat piutang, angsur sampai lunas, dan batalkan.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: buat piutang, angsur dua kali sampai lunas, dan baca halaman dana.
#[laravel::test(app = aplikasi_uji)]
async fn alur_kasir_piutang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("piutang-alur@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;

    app.post("/dana/piutang")
        .acting_as(&pengguna)
        .json(json!({
            "pasien_id": pasien.id,
            "total": 400000,
            "keterangan": "Penjaminan korporat",
        }))
        .await
        .assert_redirect();

    let piutang = app::modules::kasir::Piutang::query()
        .filter(app::modules::kasir::Piutang::pasien_id.eq(pasien.id))
        .first()
        .await?
        .expect("piutang ada");
    assert_eq!(piutang.status, "terbuka");

    app.post(format!("/dana/piutang/{}/angsur", piutang.id))
        .acting_as(&pengguna)
        .json(json!({ "nominal": 150000 }))
        .await
        .assert_redirect();
    app.post(format!("/dana/piutang/{}/angsur", piutang.id))
        .acting_as(&pengguna)
        .json(json!({ "nominal": 250000 }))
        .await
        .assert_redirect();

    let lunas = app::modules::kasir::Piutang::query()
        .filter(app::modules::kasir::Piutang::id.eq(piutang.id))
        .first()
        .await?
        .expect("piutang ada");
    assert_eq!(lunas.terbayar.to_f64(), Some(400_000.0));
    assert_eq!(lunas.status, "selesai");

    let halaman = app.get("/dana").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has("piutangs")
        .has("deposits")
        .has("va");

    Ok(())
}

/// Nomor piutang dua kali pembuatan berurut tanpa ganda.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_kasir_piutang_nomor_berurut(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("piutang-nomor@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;

    for _ in 0..2 {
        app.post("/dana/piutang")
            .acting_as(&pengguna)
            .json(json!({ "pasien_id": pasien.id, "total": 100000 }))
            .await
            .assert_redirect();
    }

    let mut nomor: Vec<String> = app::modules::kasir::Piutang::query()
        .get()
        .await?
        .into_iter()
        .map(|p| p.nomor)
        .collect();
    nomor.sort();
    assert_eq!(nomor.len(), 2);
    assert_ne!(nomor[0], nomor[1]);

    Ok(())
}

/// Angsuran melebihi sisa ditolak; nominal nol ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_kasir_piutang_angsuran_melebihi_sisa(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("piutang-gagal@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;

    app.post("/dana/piutang")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id, "total": 100000 }))
        .await
        .assert_redirect();
    let piutang = app::modules::kasir::Piutang::query()
        .first()
        .await?
        .expect("piutang ada");

    app.post(format!("/dana/piutang/{}/angsur", piutang.id))
        .acting_as(&pengguna)
        .json(json!({ "nominal": 150000 }))
        .await
        .assert_status(422);
    app.post(format!("/dana/piutang/{}/angsur", piutang.id))
        .acting_as(&pengguna)
        .json(json!({ "nominal": 0 }))
        .await
        .assert_status(422);

    Ok(())
}

/// Piutang yang sudah menerima angsuran tidak dapat dibatalkan; yang belum dapat.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_kasir_piutang_batal_setelah_angsur(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("piutang-batal@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;

    app.post("/dana/piutang")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id, "total": 100000 }))
        .await
        .assert_redirect();
    let piutang = app::modules::kasir::Piutang::query()
        .first()
        .await?
        .expect("piutang ada");

    // Yang belum menerima angsuran dapat dibatalkan.
    app.post(format!("/dana/piutang/{}/batal", piutang.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect();

    app.post("/dana/piutang")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id, "total": 100000 }))
        .await
        .assert_redirect();
    let kedua = app::modules::kasir::Piutang::query()
        .order_by(app::modules::kasir::Piutang::id.desc())
        .first()
        .await?
        .expect("piutang kedua ada");
    app.post(format!("/dana/piutang/{}/angsur", kedua.id))
        .acting_as(&pengguna)
        .json(json!({ "nominal": 50000 }))
        .await
        .assert_redirect();

    // Yang sudah menerima angsuran ditolak dengan pesan lama.
    app.post(format!("/dana/piutang/{}/batal", kedua.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_status(422);

    Ok(())
}
