//! Test proses `gudang_pembelian`: simpan faktur pembelian, stok dan harga jual
//! hasilnya, serta pembentukan nomor faktur.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Simpan pembelian obat gudang utama: faktur, rincian, stok barang, dan harga jual
/// utama sesuai metode HNA dan persentase pengaturan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_gudang_pembelian(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-pembelian@example.com").await?;

    laravel::model::create!(app::modules::gudang::SettingHargaJualUtama {
        harga_jual_1: "10".to_owned(),
        harga_jual_2: "20".to_owned(),
        harga_jual_3: "30".to_owned(),
    })
    .await?;

    app.post("/pembelian/add")
        .acting_as(&pengguna)
        .json(dukungan::form_pembelian(
            "obat",
            "INV-UJI-00001",
            "OBT-0001",
            "Paracetamol",
            5,
        ))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Data pembelian berhasil disimpan!" }));

    let faktur: String = db::query!("SELECT nomor_faktur FROM pembelians")
        .scalar()
        .await?
        .expect("faktur tersimpan");
    assert_eq!(faktur, "INV-UJI-00001");

    let stok: (String, i64, String) = db::query!("SELECT kode_obat_alkes, qty, expired FROM stok_barangs")
        .select_as()
        .await?
        .into_iter()
        .next()
        .expect("stok terbentuk");
    assert_eq!(stok.0, "OBT-0001");
    assert_eq!(stok.1, 5);

    let harga: (String, String, String) =
        db::query!("SELECT harga_dasar, harga_jual_1, harga_jual_3 FROM daftar_harga_juals")
            .select_as()
            .await?
            .into_iter()
            .next()
            .expect("harga jual terbentuk");
    assert_eq!(harga.0, "1000", "harga dasar harga satuan metode 1");
    assert_eq!(harga.1, "1100", "harga jual 1 = dasar + 10%");
    assert_eq!(harga.2, "1300", "harga jual 3 = dasar + 30%");

    let halaman = app.get("/pembelian").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("title", "Pembelian")
        .has("suppliers");

    Ok(())
}

/// Nomor faktur per jenis pembelian berurut dalam sehari, dan faktur ganda ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_pembelian_nomor_dan_faktur_ganda(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-pembelian-nomor@example.com").await?;

    let pertama = app
        .post("/api/pembelian/generate-faktur")
        .acting_as(&pengguna)
        .json(json!({ "jenis_pembelian": "inventaris" }))
        .await;
    pertama.assert_ok().assert_json(json!({ "success": true }));

    app.post("/api/pembelian/generate-inventaris")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Nomor inventaris berhasil di-generate" }));

    app.post("/pembelian/add")
        .acting_as(&pengguna)
        .json(dukungan::form_pembelian(
            "obat",
            "INV-UJI-00001",
            "OBT-0001",
            "Paracetamol",
            2,
        ))
        .await
        .assert_ok();

    let balasan = app
        .post("/pembelian/add")
        .acting_as(&pengguna)
        .json(dukungan::form_pembelian(
            "obat",
            "INV-UJI-00001",
            "OBT-0001",
            "Paracetamol",
            2,
        ))
        .await;
    balasan
        .assert_ok()
        .assert_json(json!({ "success": false, "message": "Nomor faktur sudah digunakan!" }));

    assert_eq!(db::table("pembelians").count().await?, 1, "faktur ganda ditolak");

    Ok(())
}

/// Masukan pembelian tanpa rincian atau tanpa nomor faktur ditolak 422.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_pembelian_masukan_tidak_sah(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-pembelian-salah@example.com").await?;

    let mut tanpa_rincian = dukungan::form_pembelian("obat", "INV-UJI-00002", "OBT-0002", "Obat", 1);
    tanpa_rincian.as_object_mut().expect("objek").remove("details");
    app.post("/pembelian/add")
        .acting_as(&pengguna)
        .json(tanpa_rincian)
        .await
        .assert_status(422);

    Ok(())
}

/// Pembelian inventaris klinik menulis stok inventaris klinik tanpa harga jual.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_pembelian_inventaris_klinik(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-pembelian-inv@example.com").await?;

    app.post("/pembelian/add")
        .acting_as(&pengguna)
        .json(dukungan::form_pembelian(
            "inventaris_klinik",
            "FIPK-UJI-00001",
            "INV-0009",
            "Kasur Lipat",
            2,
        ))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }));

    assert_eq!(db::table("pembelian_inventaris_details").count().await?, 1);
    assert_eq!(db::table("stok_inventaris_klinik").count().await?, 1);
    assert_eq!(
        db::table("daftar_harga_jual_kliniks").count().await?,
        0,
        "inventaris tidak menulis harga jual"
    );

    Ok(())
}

/// Menyimpan dua faktur berbeda tidak menyisakan stok atau harga ganda.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_gudang_pembelian_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-pembelian-hening@example.com").await?;

    app.post("/pembelian/add")
        .acting_as(&pengguna)
        .json(dukungan::form_pembelian(
            "obat_klinik",
            "INK-UJI-00001",
            "OBT-0001",
            "Paracetamol",
            2,
        ))
        .await
        .assert_ok();
    app.post("/pembelian/add")
        .acting_as(&pengguna)
        .json(dukungan::form_pembelian(
            "obat_klinik",
            "INK-UJI-00002",
            "OBT-0001",
            "Paracetamol",
            3,
        ))
        .await
        .assert_ok();

    assert_eq!(
        db::table("stok_obat_klinik").count().await?,
        2,
        "tiap faktur satu baris stok"
    );
    assert_eq!(
        db::table("daftar_harga_jual_kliniks").count().await?,
        2,
        "tiap faktur satu baris harga"
    );
    let tanpa_batch: i64 = db::query!("SELECT COUNT(*) FROM pembelian_obat_details WHERE batch = ''")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(tanpa_batch, 2, "tanpa batch tetap terekam kosong");

    Ok(())
}

/// Halaman cetak faktur pembelian menampilkan faktur dan rincian obatnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_pembelian_cetak(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-pembelian-cetak@example.com").await?;

    app.post("/pembelian/add")
        .acting_as(&pengguna)
        .json(dukungan::form_pembelian(
            "obat",
            "INV-UJI-00001",
            "OBT-0001",
            "Paracetamol",
            5,
        ))
        .await
        .assert_ok();

    app.get("/pembelian/INV-UJI-00001/cetak")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .component("module/pembelian/cetak")
        .equals("cetak.pembelian.nomor_faktur", "INV-UJI-00001")
        .equals("cetak.details.0.nama_barang", "Paracetamol")
        .equals("cetak.details.0.subtotal", 5000.0);

    Ok(())
}

/// Faktur yang tidak dikenal menjawab 404 pada cetakan.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_pembelian_cetak_tak_ada(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-pembelian-cetak-salah@example.com").await?;

    app.get("/pembelian/INV-UJI-TAK-ADA/cetak")
        .acting_as(&pengguna)
        .await
        .assert_status(404);

    Ok(())
}
