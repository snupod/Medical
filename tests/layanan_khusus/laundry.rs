//! Test proses `layanan_khusus_laundry`: arus linen kotor dan bersih.

use app::modules::layanan_khusus::Laundry;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Tambah, ubah, dan baca catatan laundry dari halamannya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_layanan_khusus_laundry(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-laundry@example.com").await?;
    app.post("/laundry")
        .acting_as(&pengguna)
        .from("/laundry")
        .form(json!({ "jenis_linen": "Sprei ICU", "qty_kotor": "10", "tanggal": "2026-12-09" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Catatan laundry berhasil ditambahkan.");
    let id = Laundry::query().first().await?.expect("catatan ada").id;

    app.get("/laundry")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();

    app.post(format!("/laundry/{id}"))
        .acting_as(&pengguna)
        .from("/laundry")
        .form(json!({ "jenis_linen": "Sprei ICU", "qty_kotor": "10", "qty_bersih": "9", "tanggal": "2026-12-09" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Catatan laundry berhasil diperbarui.");
    assert_eq!(Laundry::find(id).await?.expect("catatan ada").qty_bersih, 9);
    Ok(())
}

/// Catatan linen kedua dengan hasil bersih sebagian tersimpan sesuai masukan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_layanan_khusus_laundry_bersih_sebagian(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-laundry-sukses@example.com").await?;
    app.post("/laundry")
        .acting_as(&pengguna)
        .from("/laundry")
        .form(json!({ "jenis_linen": "Sprei Sukses", "qty_kotor": "12", "qty_bersih": "8", "tanggal": "2026-12-07" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Catatan laundry berhasil ditambahkan.");
    let catatan = Laundry::query()
        .filter(Laundry::jenis_linen.eq("Sprei Sukses"))
        .first()
        .await?
        .expect("catatan ada");
    assert_eq!(catatan.qty_kotor, 12);
    assert_eq!(catatan.qty_bersih, 8);
    Ok(())
}

/// Jenis linen dan tanggal wajib; qty negatif ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_laundry_masukan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-laundry-gagal@example.com").await?;
    app.post("/laundry")
        .acting_as(&pengguna)
        .from("/laundry")
        .form(json!({ "qty_kotor": "1", "tanggal": "2026-12-09" }))
        .await
        .assert_redirect_back_with_errors(&["jenis_linen"]);
    app.post("/laundry")
        .acting_as(&pengguna)
        .from("/laundry")
        .form(json!({ "jenis_linen": "Sprei", "qty_kotor": "-1", "tanggal": "2026-12-09" }))
        .await
        .assert_redirect_back_with_errors(&["qty_kotor"]);
    assert!(Laundry::query().first().await?.is_none());
    Ok(())
}

/// Hapus catatan tidak menyisakan baris; tanpa peringatan pada alur yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_layanan_khusus_laundry_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-laundry-hapus@example.com").await?;
    app.post("/laundry")
        .acting_as(&pengguna)
        .from("/laundry")
        .form(json!({ "jenis_linen": "Gulung", "qty_kotor": "3", "qty_bersih": "3", "tanggal": "2026-12-08" }))
        .await
        .assert_redirect();
    let id = Laundry::query().first().await?.expect("catatan ada").id;
    app.delete(format!("/laundry/{id}"))
        .acting_as(&pengguna)
        .await
        .assert_redirect();
    assert!(Laundry::find(id).await?.is_none());
    Ok(())
}

/// Tanpa izin `laundry.kelola` ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_laundry_tanpa_izin(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("lk-laundry-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "lk-laundry-perawat@example.com").await?;
    app.post("/laundry")
        .acting_as(&perawat)
        .form(json!({ "jenis_linen": "Sprei", "tanggal": "2026-12-09" }))
        .await
        .assert_forbidden();
    Ok(())
}
