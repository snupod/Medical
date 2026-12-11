//! Test proses `layanan_khusus_cssd`: alur paket instrumen CSSD.

use app::modules::layanan_khusus::CssdPaket;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Tambah paket, ubah statusnya, dan bacanya dari halaman.
#[laravel::test(app = aplikasi_uji)]
async fn alur_layanan_khusus_cssd(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-cssd@example.com").await?;
    app.post("/cssd")
        .acting_as(&pengguna)
        .from("/cssd")
        .form(json!({ "nama_paket": "Set Operasi Kecil", "jenis": "bedah" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Paket CSSD berhasil ditambahkan.");
    let id = CssdPaket::query().first().await?.expect("paket ada").id;

    app.get("/cssd").acting_as(&pengguna).await.assert_ok().assert_inertia();

    app.post(format!("/cssd/{id}"))
        .acting_as(&pengguna)
        .from("/cssd")
        .form(json!({ "nama_paket": "Set Operasi Kecil", "status": "steril" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Paket CSSD berhasil diperbarui.");
    assert_eq!(CssdPaket::find(id).await?.expect("paket ada").status, "steril");
    Ok(())
}

/// Paket kedua menjalani status distribusi langsung dari daftar sah dan tersimpan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_layanan_khusus_cssd_distribusi(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-cssd-sukses@example.com").await?;
    app.post("/cssd")
        .acting_as(&pengguna)
        .from("/cssd")
        .form(json!({ "nama_paket": "Set Operasi Sukses", "jenis": "bedah" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Paket CSSD berhasil ditambahkan.");
    let paket = CssdPaket::query()
        .filter(CssdPaket::nama_paket.eq("Set Operasi Sukses"))
        .first()
        .await?
        .expect("paket ada");

    app.post(format!("/cssd/{}", paket.id))
        .acting_as(&pengguna)
        .from("/cssd")
        .form(json!({ "nama_paket": "Set Operasi Sukses", "status": "distribusi" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Paket CSSD berhasil diperbarui.");
    assert_eq!(
        CssdPaket::find(paket.id).await?.expect("paket ada").status,
        "distribusi"
    );
    Ok(())
}

/// Status di luar daftar ditolak; paket tanpa status berstatus kotor.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_cssd_status(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-cssd-gagal@example.com").await?;
    app.post("/cssd")
        .acting_as(&pengguna)
        .from("/cssd")
        .form(json!({ "nama_paket": "Set Kotor", "status": "dicuci" }))
        .await
        .assert_redirect_back_with_errors(&["status"]);
    app.post("/cssd")
        .acting_as(&pengguna)
        .from("/cssd")
        .form(json!({ "nama_paket": "Set Bawaan" }))
        .await
        .assert_redirect();
    assert_eq!(
        CssdPaket::query().first().await?.expect("paket ada").status,
        "kotor",
        "bawaan berstatus kotor"
    );
    Ok(())
}

/// Hapus paket tidak menyisakan barisnya; tanpa peringatan pada alur yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_layanan_khusus_cssd_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-cssd-hapus@example.com").await?;
    app.post("/cssd")
        .acting_as(&pengguna)
        .from("/cssd")
        .form(json!({ "nama_paket": "Set Linen" }))
        .await
        .assert_redirect();
    let id = CssdPaket::query().first().await?.expect("paket ada").id;
    app.delete(format!("/cssd/{id}"))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Paket CSSD berhasil dihapus.");
    assert!(CssdPaket::find(id).await?.is_none());
    Ok(())
}

/// Tanpa izin `cssd.kelola` ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_cssd_tanpa_izin(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("lk-cssd-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "lk-cssd-perawat@example.com").await?;
    app.post("/cssd")
        .acting_as(&perawat)
        .form(json!({ "nama_paket": "Set Tanpa Izin" }))
        .await
        .assert_forbidden();
    Ok(())
}
