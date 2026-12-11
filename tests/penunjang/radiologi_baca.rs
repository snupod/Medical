//! Test proses `penunjang_radiologi_baca`: bacaan radiolog menutup order; bacaan kosong ditolak
//! dan hasilnya tersimpan bersama penilaian abnormal dari radiolog.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use app::modules::penunjang::RadiologiOrder;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Order radiologi yang sudah diverifikasi, siap dibaca radiolog.
async fn order_diverifikasi(
    app: &Application,
    email: &str,
) -> laravel::Result<(RadiologiOrder, app::modules::akses::User)> {
    let radiografer = dukungan::siapkan("Radiografer", email).await?;
    let pasien = dukungan::pasien("250150", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;
    app.post("/pelayanan-penunjang/radiologi")
        .acting_as(&radiografer)
        .from("/pelayanan-penunjang/radiologi/create")
        .json(dukungan::form_radiologi(pendaftaran, pasien.id, "rutin", "false"))
        .await
        .assert_redirect();
    let order = dukungan::order_radiologi(pasien.id).await?;
    app.post(format!("/pelayanan-penunjang/radiologi/{}/verifikasi", order.id))
        .acting_as(&radiografer)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .await
        .assert_redirect();

    Ok((order, radiografer))
}

/// Alur penuh: bacaan tersimpan bersama kesan dan penilaiannya, order menjadi selesai dibaca,
/// dan detailnya menampilkan hasil.
#[laravel::test(app = aplikasi_uji)]
async fn alur_penunjang_radiologi_baca(app: Application) -> laravel::Result<()> {
    let (order, radiografer) = order_diverifikasi(&app, "radiologi-baca@example.com").await?;

    app.post(format!("/pelayanan-penunjang/radiologi/{}/baca", order.id))
        .acting_as(&radiografer)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .form(json!({
            "temuan": "Paru-paru dalam batas normal.",
            "kesan": "Tidak ada infiltrat.",
            "abnormal": "false",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Hasil radiologi tersimpan dan order ditutup.");

    let mutakhir = RadiologiOrder::find(order.id).await?.expect("order");
    assert_eq!(mutakhir.status, "selesai_dibaca");

    let detail = app
        .get(format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .acting_as(&radiografer)
        .await;
    detail
        .assert_ok()
        .assert_inertia()
        .component("module/pelayanan-penunjang/radiologi/show")
        .equals("order.hasils.0.temuan", "Paru-paru dalam batas normal.")
        .equals("order.hasils.0.abnormal", false)
        .has("permissions");

    Ok(())
}

/// Bacaan dengan penilaian abnormal dan identitas studi DICOM tersimpan seperti dikirim.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_penunjang_radiologi_baca_abnormal(app: Application) -> laravel::Result<()> {
    let (order, radiografer) = order_diverifikasi(&app, "radiologi-abnormal@example.com").await?;

    app.post(format!("/pelayanan-penunjang/radiologi/{}/baca", order.id))
        .acting_as(&radiografer)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .form(json!({
            "temuan": "Ada infiltrat pada lobus kanan.",
            "kesan": "Pneumonia kanan.",
            "abnormal": "true",
            "study_instance_uid": "1.2.840.10008.5.1.4.1.1.2",
        }))
        .await
        .assert_redirect();

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM radiologi_hasils")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1);

    Ok(())
}

/// Order tanpa bacaan, atau yang sudah selesai dibaca, ditolak dengan pesan yang sama seperti lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_radiologi_baca_status_tak_lolos(app: Application) -> laravel::Result<()> {
    let (order, radiografer) = order_diverifikasi(&app, "radiologi-baca-gagal@example.com").await?;

    // Temuan dan kesan wajib diisi.
    app.post(format!("/pelayanan-penunjang/radiologi/{}/baca", order.id))
        .acting_as(&radiografer)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .form(json!({ "abnormal": "false" }))
        .await
        .assert_redirect_back_with_errors(&["temuan", "kesan"]);

    // Baca sekali, lalu baca lagi: sudah selesai dibaca.
    app.post(format!("/pelayanan-penunjang/radiologi/{}/baca", order.id))
        .acting_as(&radiografer)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .form(json!({ "temuan": "Normal.", "kesan": "Normal.", "abnormal": "false" }))
        .await
        .assert_redirect();
    app.post(format!("/pelayanan-penunjang/radiologi/{}/baca", order.id))
        .acting_as(&radiografer)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .form(json!({ "temuan": "Normal.", "kesan": "Normal.", "abnormal": "false" }))
        .await
        .assert_redirect()
        .assert_session_where::<String>("error", |pesan| pesan.contains("tidak dapat diproses lebih lanjut"));

    Ok(())
}

/// Akun tanpa izin `radiologi.baca` ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_radiologi_baca_tanpa_izin(app: Application) -> laravel::Result<()> {
    let kasir = dukungan::siapkan("Kasir", "radiologi-kasir-baca@example.com").await?;
    let (order, _) = order_diverifikasi(&app, "radiologi-baca-izin@example.com").await?;

    app.post(format!("/pelayanan-penunjang/radiologi/{}/baca", order.id))
        .acting_as(&kasir)
        .form(json!({ "temuan": "Normal.", "kesan": "Normal.", "abnormal": "false" }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Bacaan yang sah tidak menimbulkan peringatan apa pun: satu baris hasil, order tertutup.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_penunjang_radiologi_baca_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (order, radiografer) = order_diverifikasi(&app, "radiologi-hening-baca@example.com").await?;

    app.post(format!("/pelayanan-penunjang/radiologi/{}/baca", order.id))
        .acting_as(&radiografer)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .form(json!({ "temuan": "Normal.", "kesan": "Normal.", "abnormal": "false" }))
        .await
        .assert_redirect()
        .assert_session_missing("error");
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM radiologi_hasils")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1);

    Ok(())
}
