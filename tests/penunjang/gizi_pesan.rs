//! Test proses `penunjang_gizi_pesan`: mencatat pesanan makan pasien hari ini dan melengkapi
//! menunya dari menu hari itu bila pesanan belum menentukan menu.

use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::modules::penunjang::{MenuMakan, PesanMakan};

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Menu untuk setiap hari sehingga pesanan hari apa pun memperoleh menu.
async fn menu_sepekan() -> laravel::Result<()> {
    for hari in ["senin", "selasa", "rabu", "kamis", "jumat", "sabtu", "minggu"] {
        create!(MenuMakan {
            nama: format!("Menu {hari}"),
            hari: hari.to_owned(),
            jenis: "utama".to_owned(),
        })
        .await?;
    }

    Ok(())
}

/// Alur penuh: halaman memuat menu, pesanan dengan pasien terisi namanya dari data pasien, dan
/// menunya diambil dari menu hari itu.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_penunjang_gizi_pesan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Administrasi_master_data", "gizi-pesan@example.com").await?;
    let pasien = dukungan::pasien("250170", "Budi Santoso", "1990-05-17", Some("L")).await?;
    menu_sepekan().await?;

    let halaman = app.get("/gizi").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .component("module/gizi/index")
        .has("menus")
        .has("haris")
        .has("pasiens");

    app.post("/gizi")
        .acting_as(&pengguna)
        .from("/gizi")
        .form(json!({
            "pasien_id": pasien.id.to_string(),
            "tanggal": dukungan::TANGGAL,
            "jumlah": "2",
            "catatan": "Diet rendah garam.",
        }))
        .await
        .assert_redirect();

    let pesan = PesanMakan::query().first().await?.expect("pesanan ada");
    assert_eq!(pesan.pasien_id, Some(pasien.id));
    assert_eq!(
        pesan.pasien.as_deref(),
        Some("Budi Santoso"),
        "nama pasien diisi dari data pasien"
    );
    assert!(pesan.menu_id.is_some(), "menu hari itu diambil otomatis");
    assert_eq!(pesan.jumlah, 2);

    Ok(())
}

/// Pesanan dengan menu yang dipilih memakai menunya, dan nama manual untuk pesanan tanpa data
/// pasien lokal tetap tersimpan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_penunjang_gizi_pesan_menu_dan_nama_manual(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Administrasi_master_data", "gizi-manual@example.com").await?;
    let menu = dukungan::menu("Bubur Ayam", "senin").await?;

    app.post("/gizi")
        .acting_as(&pengguna)
        .from("/gizi")
        .form(json!({
            "pasien": "Pak Slamet",
            "menu_id": menu.to_string(),
            "tanggal": dukungan::TANGGAL,
        }))
        .await
        .assert_redirect();

    let pesan = PesanMakan::query().first().await?.expect("pesanan ada");
    assert_eq!(pesan.pasien.as_deref(), Some("Pak Slamet"));
    assert_eq!(pesan.menu_id, Some(menu));
    assert_eq!(pesan.jumlah, 1, "jumlah bawaan satu");

    Ok(())
}

/// Menu yang tidak ada, pasien yang tidak ada, dan tanggal kosong ditolak pada fieldnya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_gizi_pesan_masukan_tidak_sah(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Administrasi_master_data", "gizi-salah@example.com").await?;

    app.post("/gizi")
        .acting_as(&pengguna)
        .from("/gizi")
        .form(json!({ "pasien_id": "424242", "tanggal": dukungan::TANGGAL }))
        .await
        .assert_redirect_back_with_errors(&["pasien_id"]);

    app.post("/gizi")
        .acting_as(&pengguna)
        .from("/gizi")
        .form(json!({ "menu_id": "424242", "tanggal": dukungan::TANGGAL }))
        .await
        .assert_redirect_back_with_errors(&["menu_id"]);

    app.post("/gizi")
        .acting_as(&pengguna)
        .from("/gizi")
        .form(json!({}))
        .await
        .assert_redirect_back_with_errors(&["tanggal"]);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM gizi_pesan_makans")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0);

    Ok(())
}

/// Akun tanpa izin `master_data.view` ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_gizi_pesan_tanpa_izin(app: Application) -> laravel::Result<()> {
    let kasir = dukungan::siapkan("Kasir", "gizi-kasir@example.com").await?;

    app.get("/gizi").acting_as(&kasir).await.assert_forbidden();
    app.post("/gizi")
        .acting_as(&kasir)
        .form(json!({ "tanggal": dukungan::TANGGAL }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Pesanan berulang tidak menimbulkan peringatan; menu hari itu tetap terisi.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_penunjang_gizi_pesan_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Administrasi_master_data", "gizi-hening@example.com").await?;
    menu_sepekan().await?;

    for nama in ["Pak Slamet", "Bu Sari"] {
        app.post("/gizi")
            .acting_as(&pengguna)
            .from("/gizi")
            .form(json!({ "pasien": nama, "tanggal": dukungan::TANGGAL }))
            .await
            .assert_redirect()
            .assert_session_missing("error");
    }
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM gizi_pesan_makans")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 2);

    Ok(())
}
