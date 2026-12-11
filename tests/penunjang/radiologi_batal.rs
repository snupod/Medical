//! Test proses `penunjang_radiologi_batal`: pembatalan order radiologi wajib berserta keterangan
//! dan hanya sebelum order selesai dibaca.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use app::modules::penunjang::RadiologiOrder;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Order radiologi draf milik pengguna berperan radiografer.
async fn order_draf(app: &Application, email: &str) -> laravel::Result<(RadiologiOrder, app::modules::akses::User)> {
    let radiografer = dukungan::siapkan("Radiografer", email).await?;
    let pasien = dukungan::pasien("250160", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;
    app.post("/pelayanan-penunjang/radiologi")
        .acting_as(&radiografer)
        .from("/pelayanan-penunjang/radiologi/create")
        .json(dukungan::form_radiologi(pendaftaran, pasien.id, "rutin", "false"))
        .await
        .assert_redirect();
    let order = dukungan::order_radiologi(pasien.id).await?;

    Ok((order, radiografer))
}

/// Alur penuh: order draf dan diverifikasi dapat dibatalkan dengan keterangan; statusnya menjadi
/// dibatalkan dan keterangannya tersimpan.
#[laravel::test(app = aplikasi_uji)]
async fn alur_penunjang_radiologi_batal(app: Application) -> laravel::Result<()> {
    let (order, radiografer) = order_draf(&app, "radiologi-batal@example.com").await?;

    app.post(format!("/pelayanan-penunjang/radiologi/{}/batal", order.id))
        .acting_as(&radiografer)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .form(json!({ "catatan": "Pasien tidak jadi diperiksa hari ini." }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Order radiologi dibatalkan.");

    let mutakhir = RadiologiOrder::find(order.id).await?.expect("order");
    assert_eq!(mutakhir.status, "dibatalkan");
    assert_eq!(
        mutakhir.catatan.as_deref(),
        Some("Pasien tidak jadi diperiksa hari ini.")
    );

    Ok(())
}

/// Order yang sudah selesai dibaca tidak dapat dibatalkan lagi.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_penunjang_radiologi_batal_setelah_dibaca_tertolak(app: Application) -> laravel::Result<()> {
    let (order, radiografer) = order_draf(&app, "radiologi-batal-dibaca@example.com").await?;

    app.post(format!("/pelayanan-penunjang/radiologi/{}/verifikasi", order.id))
        .acting_as(&radiografer)
        .await
        .assert_redirect();
    app.post(format!("/pelayanan-penunjang/radiologi/{}/baca", order.id))
        .acting_as(&radiografer)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .form(json!({ "temuan": "Normal.", "kesan": "Normal.", "abnormal": "false" }))
        .await
        .assert_redirect();

    app.post(format!("/pelayanan-penunjang/radiologi/{}/batal", order.id))
        .acting_as(&radiografer)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .form(json!({ "catatan": "Sudah dibaca radiolog." }))
        .await
        .assert_redirect()
        .assert_session_where::<String>("error", |pesan| pesan.contains("tidak dapat diproses lebih lanjut"));

    let mutakhir = RadiologiOrder::find(order.id).await?.expect("order");
    assert_eq!(
        mutakhir.status, "selesai_dibaca",
        "order yang sudah dibaca tidak berubah"
    );

    Ok(())
}

/// Pembatalan tanpa keterangan, terlalu pendek, atau oleh akun tanpa izin ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_radiologi_batal_keterangan(app: Application) -> laravel::Result<()> {
    let kasir = dukungan::siapkan("Kasir", "radiologi-kasir-batal@example.com").await?;
    let (order, radiografer) = order_draf(&app, "radiologi-batal-gagal@example.com").await?;
    let alamat = format!("/pelayanan-penunjang/radiologi/{}/batal", order.id);
    let dari = format!("/pelayanan-penunjang/radiologi/{}", order.id);

    // Keterangan wajib diisi.
    app.post(&alamat)
        .acting_as(&radiografer)
        .from(&dari)
        .form(json!({ "catatan": "" }))
        .await
        .assert_redirect_back_with_errors(&["catatan"]);

    // Keterangan terlalu pendek ditolak dengan pesannya.
    app.post(&alamat)
        .acting_as(&radiografer)
        .from(&dari)
        .form(json!({ "catatan": "bat" }))
        .await
        .assert_redirect_back_with_errors(&["catatan"]);

    // Akun tanpa izin ditolak 403.
    app.post(alamat)
        .acting_as(&kasir)
        .form(json!({ "catatan": "Pasien tidak jadi diperiksa." }))
        .await
        .assert_forbidden();

    let mutakhir = RadiologiOrder::find(order.id).await?.expect("order");
    assert_eq!(mutakhir.status, "draf", "pembatalan gagal tidak mengubah status");

    Ok(())
}

/// Pembatalan yang sah tidak menimbulkan peringatan selain pesan suksesnya.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_penunjang_radiologi_batal_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (order, radiografer) = order_draf(&app, "radiologi-hening-batal@example.com").await?;

    app.post(format!("/pelayanan-penunjang/radiologi/{}/batal", order.id))
        .acting_as(&radiografer)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .form(json!({ "catatan": "Pasien tidak jadi diperiksa." }))
        .await
        .assert_redirect()
        .assert_session_missing("error");
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM radiologi_orders WHERE status = 'dibatalkan'")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1);

    Ok(())
}
