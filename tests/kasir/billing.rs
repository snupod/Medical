//! Test proses `kasir_billing`: gabung komponen billing rawat inap dan kunci hasilnya.

use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: gabung periode perawatan, kunci, dan baca halaman.
#[laravel::test(app = aplikasi_uji)]
async fn alur_kasir_billing(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("billing-alur@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    let kunjungan = dukungan::kunjungan(pasien.id).await?;
    app.post("/billing")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan,
            "tanggal_masuk": "2026-12-01",
            "tanggal_keluar": "2026-12-04",
            "nama_ruang": "VIP 1",
            "kelas": "1",
            "tarif_per_hari": 300000,
            "total_visite": 150000,
            "total_tindakan": 500000,
            "total_obat": 100000,
        }))
        .await
        .assert_redirect();

    let billing = app::modules::kasir::BillingGabungan::query()
        .filter(app::modules::kasir::BillingGabungan::pendaftaran_id.eq(kunjungan))
        .first()
        .await?
        .expect("billing ada");
    // Tiga hari perawatan: akomodasi 900.000; total 1.650.000.
    assert_eq!(billing.total_akomodasi.to_f64(), Some(900_000.0));
    assert_eq!(billing.total.to_f64(), Some(1_650_000.0));

    app.post(format!("/billing/{}/kunci", billing.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect();

    let kunci = app::modules::kasir::BillingGabungan::query()
        .filter(app::modules::kasir::BillingGabungan::id.eq(billing.id))
        .first()
        .await?
        .expect("billing ada");
    assert_eq!(kunci.status, "terkunci");

    let halaman = app.get("/billing").acting_as(&pengguna).await;
    halaman.assert_ok().assert_inertia().has("daftar").has("ruangans");

    Ok(())
}

/// Tarif kamar ditemukan dari master rawat inap: dua hari perawatan memakai tarif kamar,
/// bukan tarif manual yang tidak dikirim.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_kasir_billing_tarif_kamar(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("billing-tarif@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    let kunjungan = dukungan::kunjungan(pasien.id).await?;
    create!(app::modules::rawat_inap::TarifKamar {
        ruang_id: None,
        kode_kamar: None,
        nama_ruang: "VIP Billing Ukur".to_owned(),
        kelas: "2".to_owned(),
        tarif_per_hari: laravel::numeric::Decimal::from(250_000),
        aktif: true,
    })
    .await?;

    app.post("/billing")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan,
            "tanggal_masuk": "2026-12-01",
            "tanggal_keluar": "2026-12-03",
            "nama_ruang": "VIP Billing Ukur",
            "kelas": "2",
            "total_visite": 100000,
        }))
        .await
        .assert_redirect();

    let billing = app::modules::kasir::BillingGabungan::query()
        .filter(app::modules::kasir::BillingGabungan::pendaftaran_id.eq(kunjungan))
        .first()
        .await?
        .expect("billing ada");
    // Dua hari perawatan dari tarif kamar 250.000; total 500.000 + 100.000 visite.
    assert_eq!(billing.total_akomodasi.to_f64(), Some(500_000.0));
    assert_eq!(billing.total.to_f64(), Some(600_000.0));
    assert_eq!(billing.status, "draf");

    Ok(())
}

/// Tanggal keluar sebelum tanggal masuk ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_kasir_billing_tanggal_terbalik(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("billing-salah@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    let kunjungan = dukungan::kunjungan(pasien.id).await?;
    app.post("/billing")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan,
            "tanggal_masuk": "2026-12-05",
            "tanggal_keluar": "2026-12-01",
        }))
        .await
        .assert_status(422);

    Ok(())
}

/// Billing yang sudah terkunci tidak dapat dikunci ulang.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_kasir_billing_terkunci_dua_kali(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("billing-kunci@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    let kunjungan = dukungan::kunjungan(pasien.id).await?;
    app.post("/billing")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan,
            "tanggal_masuk": "2026-12-01",
            "tanggal_keluar": "2026-12-02",
        }))
        .await
        .assert_redirect();
    let billing = app::modules::kasir::BillingGabungan::query()
        .first()
        .await?
        .expect("billing ada");

    app.post(format!("/billing/{}/kunci", billing.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect();
    app.post(format!("/billing/{}/kunci", billing.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_status(422);

    Ok(())
}
