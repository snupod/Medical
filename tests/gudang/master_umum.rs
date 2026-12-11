//! Test proses `gudang_master_umum`: satuan, kategori, dan supplier datamaster gudang.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Tambah, baca, ubah, dan hapus satuan, kategori, dan supplier lewat datamaster.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_gudang_master_umum(app: Application) -> laravel::Result<()> {
    let pengguna = super::dukungan::pengguna_master("gudang-umum@example.com").await?;

    app.post("/datamaster/gudang/satuan-barang")
        .acting_as(&pengguna)
        .from("/datamaster/gudang/satuan-barang")
        .form(json!({ "nama": "box" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Satuan Barang berhasil ditambahkan");

    app.post("/datamaster/gudang/kategori-barang")
        .acting_as(&pengguna)
        .from("/datamaster/gudang/kategori-barang")
        .form(json!({ "nama": "obat keras" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Kategori Barang berhasil ditambahkan");

    app.post("/datamaster/gudang/supplier")
        .acting_as(&pengguna)
        .from("/datamaster/gudang/supplier")
        .form(json!({ "kode": "SUP-01", "nama": "PT Uji Sehat", "nama_pic": "Rina", "telepon_pic": "0812" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Supplier berhasil ditambahkan");

    let halaman = app.get("/datamaster/gudang/satuan-barang").acting_as(&pengguna).await;
    halaman.assert_ok().assert_inertia().has("satuanBarangs");

    let halaman = app.get("/datamaster/gudang/supplier").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("suppliers.0.nama", "PT Uji Sehat")
        .equals("suppliers.0.kode", "SUP-01");

    let (id_satuan, id_kategori, id_supplier) = id_tiga().await?;
    app.put(format!("/datamaster/gudang/satuan-barang/{id_satuan}"))
        .acting_as(&pengguna)
        .from("/datamaster/gudang/satuan-barang")
        .form(json!({ "nama": "Box Besar" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Satuan Barang berhasil diupdate");
    app.put(format!("/datamaster/gudang/kategori-barang/{id_kategori}"))
        .acting_as(&pengguna)
        .from("/datamaster/gudang/kategori-barang")
        .form(json!({ "nama": "Obat Keras" }))
        .await
        .assert_redirect();
    app.put(format!("/datamaster/gudang/supplier/{id_supplier}"))
        .acting_as(&pengguna)
        .from("/datamaster/gudang/supplier")
        .form(json!({ "kode": "SUP-01", "nama": "PT Uji Sehat Baru", "nama_pic": "Rina", "telepon_pic": "0813" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Supplier berhasil diupdate");

    for (jalur, id) in [
        ("/datamaster/gudang/satuan-barang", id_satuan),
        ("/datamaster/gudang/kategori-barang", id_kategori),
        ("/datamaster/gudang/supplier", id_supplier),
    ] {
        app.delete(format!("{jalur}/{id}"))
            .acting_as(&pengguna)
            .from(jalur)
            .await
            .assert_redirect();
    }

    for tabel in ["satuan_barang", "kategori_barang", "suppliers"] {
        assert_eq!(super::dukungan::hitungan(tabel).await?, 0, "{tabel} kosong");
    }

    Ok(())
}

/// Kategori baru tampil di halaman datamaster dan namanya bisa diubah.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_master_umum_kategori_tampil(app: Application) -> laravel::Result<()> {
    let pengguna = super::dukungan::pengguna_master("gudang-umum-sukses@example.com").await?;

    app.post("/datamaster/gudang/kategori-barang")
        .acting_as(&pengguna)
        .from("/datamaster/gudang/kategori-barang")
        .form(json!({ "nama": "alkes" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Kategori Barang berhasil ditambahkan");

    let halaman = app.get("/datamaster/gudang/kategori-barang").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("kategoriBarangs.0.nama", "Alkes");

    let id = id_kategori().await?;
    app.put(format!("/datamaster/gudang/kategori-barang/{id}"))
        .acting_as(&pengguna)
        .from("/datamaster/gudang/kategori-barang")
        .form(json!({ "nama": "Alkes Habis Pakai" }))
        .await
        .assert_redirect();

    let halaman = app.get("/datamaster/gudang/kategori-barang").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("kategoriBarangs.0.nama", "Alkes Habis Pakai");

    Ok(())
}

/// Nama satuan atau kategori yang sudah ada ditolak dengan galat di field `nama`.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_master_umum_nama_ganda(app: Application) -> laravel::Result<()> {
    let pengguna = super::dukungan::pengguna_master("gudang-umum-ganda@example.com").await?;
    let form = json!({ "nama": "box" });

    for jalur in ["/datamaster/gudang/satuan-barang", "/datamaster/gudang/kategori-barang"] {
        app.post(jalur)
            .acting_as(&pengguna)
            .from(jalur)
            .form(&form)
            .await
            .assert_redirect()
            .assert_session_present("success");
        app.post(jalur)
            .acting_as(&pengguna)
            .from(jalur)
            .form(&form)
            .await
            .assert_redirect_back_with_errors(&["nama"]);
    }

    Ok(())
}

/// Akses tanpa izin master data ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_master_umum_tanpa_izin(app: Application) -> laravel::Result<()> {
    let kasir = super::dukungan::pengguna_peran("Kasir", "gudang-umum-kasir@example.com").await?;

    app.get("/datamaster/gudang/satuan-barang")
        .acting_as(&kasir)
        .await
        .assert_forbidden();
    app.post("/datamaster/gudang/supplier")
        .acting_as(&kasir)
        .form(json!({ "kode": "X", "nama": "X" }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Ubah dan hapus berulang tidak menyisakan data yatim maupun peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_gudang_master_umum_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = super::dukungan::pengguna_master("gudang-umum-hening@example.com").await?;

    for n in 1..=2 {
        app.post("/datamaster/gudang/satuan-barang")
            .acting_as(&pengguna)
            .from("/datamaster/gudang/satuan-barang")
            .form(json!({ "nama": format!("Satuan {n}") }))
            .await
            .assert_redirect();
        let id = id_satuan().await?;
        app.delete(format!("/datamaster/gudang/satuan-barang/{id}"))
            .acting_as(&pengguna)
            .from("/datamaster/gudang/satuan-barang")
            .await
            .assert_redirect();
    }

    assert_eq!(super::dukungan::hitungan("satuan_barang").await?, 0);

    Ok(())
}

/// Id satu-satunya baris `satuan_barang`.
async fn id_satuan() -> laravel::Result<i64> {
    db::query!("SELECT id FROM satuan_barang LIMIT 1")
        .scalar()
        .await?
        .ok_or_else(|| laravel::Error::msg("satuan tidak ada"))
}

/// Id satu-satunya baris `kategori_barang`.
async fn id_kategori() -> laravel::Result<i64> {
    db::query!("SELECT id FROM kategori_barang LIMIT 1")
        .scalar()
        .await?
        .ok_or_else(|| laravel::Error::msg("kategori tidak ada"))
}

/// Id satu-satunya baris `suppliers`.
async fn id_supplier() -> laravel::Result<i64> {
    db::query!("SELECT id FROM suppliers LIMIT 1")
        .scalar()
        .await?
        .ok_or_else(|| laravel::Error::msg("supplier tidak ada"))
}

/// Id satuan, kategori, dan supplier pertama.
async fn id_tiga() -> laravel::Result<(i64, i64, i64)> {
    Ok((id_satuan().await?, id_kategori().await?, id_supplier().await?))
}
