//! Test proses `layanan_khusus_ruang`: master ruang layanan khusus.

use app::modules::layanan_khusus::LayananKhusus;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

fn form(jenis: &str, nama: &str) -> serde_json::Value {
    json!({ "jenis": jenis, "nama_ruang": nama, "kapasitas": "4", "terisi": "1" })
}

/// Tambah, ubah, dan baca ruang dari halamannya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_layanan_khusus_ruang(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-ruang@example.com").await?;
    app.post("/layanan-khusus")
        .acting_as(&pengguna)
        .from("/layanan-khusus")
        .form(form("ICU", "ICU Lantai 2"))
        .await
        .assert_redirect()
        .assert_session_has("success", "Ruang layanan khusus berhasil ditambahkan.");
    let id = LayananKhusus::query().first().await?.expect("ruang ada").id;

    app.get("/layanan-khusus")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();

    app.post(&format!("/layanan-khusus/{id}"))
        .acting_as(&pengguna)
        .from("/layanan-khusus")
        .form(form("ICU", "ICU Lantai 2 Renovasi"))
        .await
        .assert_redirect()
        .assert_session_has("success", "Ruang layanan khusus berhasil diperbarui.");
    assert_eq!(
        LayananKhusus::find(id).await?.expect("ruang ada").nama_ruang,
        "ICU Lantai 2 Renovasi"
    );
    Ok(())
}

/// Tanpa peringatan pada penyimpanan yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_layanan_khusus_ruang_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-ruang-hening@example.com").await?;
    app.post("/layanan-khusus")
        .acting_as(&pengguna)
        .from("/layanan-khusus")
        .form(form("HD", "HD Ruang 1"))
        .await
        .assert_redirect();
    assert_eq!(LayananKhusus::query().count().await?, 1);
    Ok(())
}

/// Penyimpanan ruang yang sah tidak memicu error maupun peringatan di sesi.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_layanan_khusus_ruang_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-ruang-hening-baru@example.com").await?;
    app.post("/layanan-khusus")
        .acting_as(&pengguna)
        .from("/layanan-khusus")
        .form(form("NICU", "NICU Ruang Hening"))
        .await
        .assert_redirect()
        .assert_session_has("success", "Ruang layanan khusus berhasil ditambahkan.")
        .assert_session_missing("error");
    let ruang = LayananKhusus::query()
        .filter(LayananKhusus::nama_ruang.eq("NICU Ruang Hening"))
        .first()
        .await?
        .expect("ruang ada");
    assert_eq!(ruang.jenis, "NICU");
    Ok(())
}

/// Ruang yang sama pada jenis yang sama ditolak pada fieldnya; jenis di luar daftar ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_ruang_ganda(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-ruang-ganda@example.com").await?;
    app.post("/layanan-khusus")
        .acting_as(&pengguna)
        .from("/layanan-khusus")
        .form(form("ICU", "ICU A"))
        .await
        .assert_redirect();
    app.post("/layanan-khusus")
        .acting_as(&pengguna)
        .from("/layanan-khusus")
        .form(form("ICU", "ICU A"))
        .await
        .assert_redirect()
        .assert_session_has("error", "nama_ruang: Ruang tersebut sudah terdaftar pada jenis ini.");
    app.post("/layanan-khusus")
        .acting_as(&pengguna)
        .from("/layanan-khusus")
        .form(form("UGD", "UGD A"))
        .await
        .assert_redirect_back_with_errors(&["jenis"]);
    assert_eq!(LayananKhusus::query().count().await?, 1);
    Ok(())
}

/// Tanpa izin kelola ditolak 403; hapus ruang tidak menyisakan barisnya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_ruang_tanpa_izin(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("lk-ruang-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "lk-ruang-perawat@example.com").await?;
    app.post("/layanan-khusus")
        .acting_as(&perawat)
        .form(form("ICU", "ICU X"))
        .await
        .assert_forbidden();

    let pengguna = siapkan("lk-ruang-hapus@example.com").await?;
    app.post("/layanan-khusus")
        .acting_as(&pengguna)
        .from("/layanan-khusus")
        .form(form("ICU", "ICU Y"))
        .await
        .assert_redirect();
    let id = LayananKhusus::query().first().await?.expect("ruang ada").id;
    app.delete(&format!("/layanan-khusus/{id}"))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Ruang layanan khusus berhasil dihapus.");
    assert!(LayananKhusus::find(id).await?.is_none());
    Ok(())
}
