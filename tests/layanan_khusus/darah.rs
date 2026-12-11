//! Test proses `layanan_khusus_bank_darah`: stok kantong darah per golongan.

use app::modules::layanan_khusus::BankDarah;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Tambah, ubah, dan baca stok darah dari halamannya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_layanan_khusus_bank_darah(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-darah@example.com").await?;
    app.post("/bank-darah")
        .acting_as(&pengguna)
        .from("/bank-darah")
        .form(json!({ "golongan": "O", "rhesus": "+", "komponen": "whole blood", "jumlah_kantong": "5" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Stok bank darah berhasil ditambahkan.");
    let id = BankDarah::query().first().await?.expect("stok ada").id;

    app.get("/bank-darah")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();

    app.post(format!("/bank-darah/{id}"))
        .acting_as(&pengguna)
        .from("/bank-darah")
        .form(json!({ "golongan": "O", "rhesus": "+", "komponen": "whole blood", "jumlah_kantong": "7" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Stok bank darah berhasil diperbarui.");
    assert_eq!(BankDarah::find(id).await?.expect("stok ada").jumlah_kantong, 7);
    Ok(())
}

/// Stok komponen kedua tercatat lalu berkurang satu kantong pada pembaruan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_layanan_khusus_bank_darah_stok_baru(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-darah-sukses@example.com").await?;
    app.post("/bank-darah")
        .acting_as(&pengguna)
        .from("/bank-darah")
        .form(json!({ "golongan": "B", "rhesus": "-", "komponen": "PRC-Sukses", "jumlah_kantong": "3" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Stok bank darah berhasil ditambahkan.");
    let stok = BankDarah::query()
        .filter(BankDarah::komponen.eq("PRC-Sukses"))
        .first()
        .await?
        .expect("stok ada");

    app.post(format!("/bank-darah/{}", stok.id))
        .acting_as(&pengguna)
        .from("/bank-darah")
        .form(json!({ "golongan": "B", "rhesus": "-", "komponen": "PRC-Sukses", "jumlah_kantong": "2" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Stok bank darah berhasil diperbarui.");
    assert_eq!(BankDarah::find(stok.id).await?.expect("stok ada").jumlah_kantong, 2);
    Ok(())
}

/// Golongan dan rhesus di luar daftar ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_bank_darah_golongan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-darah-gagal@example.com").await?;
    app.post("/bank-darah")
        .acting_as(&pengguna)
        .from("/bank-darah")
        .form(json!({ "golongan": "D", "rhesus": "+", "komponen": "whole blood" }))
        .await
        .assert_redirect_back_with_errors(&["golongan"]);
    app.post("/bank-darah")
        .acting_as(&pengguna)
        .from("/bank-darah")
        .form(json!({ "golongan": "A", "rhesus": "++", "komponen": "whole blood" }))
        .await
        .assert_redirect_back_with_errors(&["rhesus"]);
    assert!(BankDarah::query().first().await?.is_none());
    Ok(())
}

/// Hapus stok tidak menyisakan barisnya; tanpa peringatan pada alur yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_layanan_khusus_bank_darah_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-darah-hapus@example.com").await?;
    app.post("/bank-darah")
        .acting_as(&pengguna)
        .from("/bank-darah")
        .form(json!({ "golongan": "AB", "rhesus": "-", "komponen": "plasma" }))
        .await
        .assert_redirect();
    let id = BankDarah::query().first().await?.expect("stok ada").id;
    app.delete(format!("/bank-darah/{id}"))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Stok bank darah berhasil dihapus.");
    assert!(BankDarah::find(id).await?.is_none());
    Ok(())
}

/// Tanpa izin `bank_darah.kelola` ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_bank_darah_tanpa_izin(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("lk-darah-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "lk-darah-perawat@example.com").await?;
    app.post("/bank-darah")
        .acting_as(&perawat)
        .form(json!({ "golongan": "O", "rhesus": "+", "komponen": "whole blood" }))
        .await
        .assert_forbidden();
    Ok(())
}
