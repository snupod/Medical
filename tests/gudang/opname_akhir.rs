//! Test proses `gudang_opname_akhir`: stok opname dengan mesin keadaan batal, proses,
//! final; final membuat mutasi penyesuaian dan mengunci opname.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Buat opname, lihat detailnya, finalkan: selisih menjadi mutasi penyesuaian dan
/// statusnya final.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_gudang_opname_akhir(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-opname@example.com").await?;
    let (_barang, terdekat, _) = dukungan::barang_gudang("BHP-01", "Sarung Tangan").await?;

    app.post("/gudang/opname")
        .acting_as(&pengguna)
        .from("/gudang/opname")
        .form(json!({ "ruang": "IGD", "catatan": "Hitung fisik bulanan" }))
        .await
        .assert_redirect()
        .assert_session_present("success");

    let id: i64 = db::query!("SELECT id FROM gudang_stok_opnames")
        .scalar()
        .await?
        .expect("opname");
    let status: String = db::query!("SELECT status FROM gudang_stok_opnames WHERE id = {id}")
        .scalar()
        .await?
        .expect("status");
    assert_eq!(status, "proses");

    let halaman = app.get(format!("/gudang/opname/{id}")).acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("opname.ruang", "IGD")
        .equals("barang.0.nama_barang", "Sarung Tangan");

    app.post(format!("/gudang/opname/{id}/final"))
        .acting_as(&pengguna)
        .from(&format!("/gudang/opname/{id}"))
        .json(json!({ "hasil": [{ "gudang_stok_id": terdekat.id, "qty_hasil": 3 }] }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Opname difinalkan; selisih menjadi mutasi penyesuaian stok.");

    let id_stok = terdekat.id;
    let sisa: String = db::query!("SELECT CAST(stok AS CHAR) FROM gudang_stoks WHERE id = {id_stok}")
        .scalar()
        .await?
        .expect("sisa stok");
    assert_eq!(sisa.parse::<f64>()?, 3.0, "stok disamakan hasil hitung");

    let mutasi: (String, String, i64) =
        db::query!("SELECT tipe, referensi_tipe, CAST(qty AS SIGNED) FROM gudang_mutasi_stoks")
            .select_as()
            .await?
            .into_iter()
            .next()
            .expect("mutasi penyesuaian");
    assert_eq!(mutasi.0, "penyesuaian");
    assert_eq!(mutasi.1, "gudang_opname");
    assert_eq!(mutasi.2, 2, "selisih 5 ke 3");

    let status: String = db::query!("SELECT status FROM gudang_stok_opnames WHERE id = {id}")
        .scalar()
        .await?
        .expect("status");
    assert_eq!(status, "final");

    Ok(())
}

/// Opname yang sudah batal tidak dapat difinalkan; statusnya bertahan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_opname_akhir_batal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-opname-batal@example.com").await?;
    let id = buat_opname(&app, &pengguna, "IGD").await?;

    app.post(format!("/gudang/opname/{id}/batal"))
        .acting_as(&pengguna)
        .from("/gudang/opname")
        .form(json!({ "alasan": "Salah ruang, dibuat ulang." }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Opname dibatalkan.");

    let status: String = db::query!("SELECT status FROM gudang_stok_opnames WHERE id = {id}")
        .scalar()
        .await?
        .expect("status");
    assert_eq!(status, "batal");
    let catatan: String = db::query!("SELECT catatan FROM gudang_stok_opnames WHERE id = {id}")
        .scalar()
        .await?
        .expect("catatan");
    assert_eq!(catatan, "Salah ruang, dibuat ulang.");

    app.post(format!("/gudang/opname/{id}/final"))
        .acting_as(&pengguna)
        .from("/gudang/opname")
        .json(json!({ "hasil": [] }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Opname sudah dibatalkan.");

    Ok(())
}

/// Opname yang sudah final tidak dapat diproses ulang dengan pesan persis lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_opname_akhir_sudah_final(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-opname-final@example.com").await?;
    let (_barang, terdekat, _) = dukungan::barang_gudang("BHP-01", "Sarung Tangan").await?;
    let id = buat_opname(&app, &pengguna, "IGD").await?;

    app.post(format!("/gudang/opname/{id}/final"))
        .acting_as(&pengguna)
        .from("/gudang/opname")
        .json(json!({ "hasil": [{ "gudang_stok_id": terdekat.id, "qty_hasil": 5 }] }))
        .await
        .assert_redirect();

    app.post(format!("/gudang/opname/{id}/final"))
        .acting_as(&pengguna)
        .from("/gudang/opname")
        .json(json!({ "hasil": [{ "gudang_stok_id": terdekat.id, "qty_hasil": 4 }] }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Opname sudah final dan tidak dapat diproses ulang.");

    let id_stok = terdekat.id;
    let sisa: String = db::query!("SELECT CAST(stok AS CHAR) FROM gudang_stoks WHERE id = {id_stok}")
        .scalar()
        .await?
        .expect("sisa");
    assert_eq!(sisa.parse::<f64>()?, 5.0, "stok tidak berubah lagi");

    Ok(())
}

/// Pembatalan tanpa alasan yang layak ditolak validasinya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_opname_akhir_alasan_kurang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-opname-alasan@example.com").await?;
    let id = buat_opname(&app, &pengguna, "IGD").await?;

    app.post(format!("/gudang/opname/{id}/batal"))
        .acting_as(&pengguna)
        .from("/gudang/opname")
        .form(json!({ "alasan": "ya" }))
        .await
        .assert_redirect_back_with_errors(&["alasan"]);

    let status: String = db::query!("SELECT status FROM gudang_stok_opnames WHERE id = {id}")
        .scalar()
        .await?
        .expect("status");
    assert_eq!(status, "proses");

    Ok(())
}

/// Final dengan hasil hitung sama dengan stok tidak menulis mutasi sama sekali.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_gudang_opname_akhir_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-opname-hening@example.com").await?;
    let (_barang, terdekat, _) = dukungan::barang_gudang("BHP-01", "Sarung Tangan").await?;
    let id = buat_opname(&app, &pengguna, "IGD").await?;

    app.post(format!("/gudang/opname/{id}/final"))
        .acting_as(&pengguna)
        .from("/gudang/opname")
        .json(json!({ "hasil": [{ "gudang_stok_id": terdekat.id, "qty_hasil": 5 }] }))
        .await
        .assert_redirect();

    assert_eq!(
        db::table("gudang_mutasi_stoks").count().await?,
        0,
        "tanpa selisih tanpa mutasi"
    );

    Ok(())
}

/// Buat satu opname lewat rute dan kembalikan idnya.
async fn buat_opname(app: &Application, pengguna: &app::modules::akses::User, ruang: &str) -> laravel::Result<i64> {
    app.post("/gudang/opname")
        .acting_as(pengguna)
        .from("/gudang/opname")
        .form(json!({ "ruang": ruang }))
        .await
        .assert_redirect();

    db::query!("SELECT id FROM gudang_stok_opnames LIMIT 1")
        .scalar()
        .await?
        .ok_or_else(|| laravel::Error::msg("opname tidak ada"))
}
