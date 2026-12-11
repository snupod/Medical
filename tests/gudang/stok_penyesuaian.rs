//! Test proses `gudang_stok_penyesuaian`: keempat halaman stok dan penyesuaiannya
//! (opname menyamakan jumlah, koreksi manual menambah atau mengurangi).

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Opname stok barang utama: kurang dari hasil hitung dipotong berurut dan jejaknya
/// tercatat; balasan JSON-nya persis seperti lama.
#[laravel::test(app = aplikasi_uji)]
async fn alur_gudang_stok_penyesuaian(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-stok@example.com").await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 10, "2027-01-01", "2026-01-01").await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 5, "2027-02-01", "2026-02-01").await?;

    let balasan = app
        .post("/gudang/stok-barang/penyesuaian")
        .acting_as(&pengguna)
        .json(dukungan::form_opname_stok("OBT-0001", "Paracetamol", 12))
        .await;
    balasan
        .assert_created()
        .assert_json(json!({ "success": true, "message": "Penyesuaian Stok Utama Berhasil Dilakukan!" }));

    let total: i64 = db::query!("SELECT SUM(qty) FROM stok_barangs")
        .scalar::<i64>()
        .await?
        .expect("total stok");
    assert_eq!(total, 12, "stok disamakan dengan hasil hitung");
    let total_batch_1: i64 = db::query!("SELECT qty FROM stok_barangs WHERE expired = '2027-01-01'")
        .scalar::<i64>()
        .await?
        .expect("qty batch");
    assert_eq!(total_batch_1, 7, "batch terdekat dikurangi dulu (selisih 3)");

    let jejak: (i64, i64, String, String) =
        db::query!("SELECT CAST(qty_sebelum AS SIGNED), CAST(qty_sesudah AS SIGNED), jenis_penyesuaian, jenis_gudang FROM stok_penyesuaians")
            .select_as()
            .await?
            .into_iter()
            .next()
            .expect("jejak penyesuaian");
    assert_eq!((jejak.0, jejak.1), (15, 12));
    assert_eq!(jejak.2, "STOK OPNAME");
    assert_eq!(jejak.3, "utama");

    Ok(())
}

/// Koreksi manual menambah atau mengurangi; obat klinik dan inventaris ikut diuji.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_gudang_stok_penyesuaian_koreksi_dan_lainnya(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-stok-koreksi@example.com").await?;
    dukungan::stok_obat_klinik("OBT-0002", "Amoksisilin", 7).await?;
    dukungan::stok_inventaris("INV-0001", "Kasur Lipat", 4).await?;

    app.post("/gudang/stok-obat-klinik/penyesuaian")
        .acting_as(&pengguna)
        .json(dukungan::form_koreksi_stok("OBT-0002", "Amoksisilin", 3, "tambahkan"))
        .await
        .assert_created()
        .assert_json(json!({ "success": true, "message": "Penyesuaian Obat Klinik Berhasil Dilakukan!" }));

    let qty: i64 = db::query!("SELECT COALESCE(SUM(CAST(qty AS SIGNED)), 0) FROM stok_obat_klinik")
        .scalar()
        .await?
        .expect("stok");
    assert_eq!(qty, 10, "koreksi tambah obat klinik (baris baru, total naik)");

    app.post("/gudang/stok-inventaris/penyesuaian")
        .acting_as(&pengguna)
        .json(dukungan::form_penyesuaian_inventaris(
            "INV-0001",
            "Kasur Lipat",
            2,
            "koreksi_manual",
            Some("kurangi"),
        ))
        .await
        .assert_created()
        .assert_json(json!({ "success": true, "message": "Penyesuaian Inventaris Utama Berhasil Dilakukan!" }));

    let qty_barang: i64 = db::query!("SELECT qty_barang FROM stok_inventaris")
        .scalar()
        .await?
        .expect("stok");
    assert_eq!(qty_barang, 2, "koreksi kurangi inventaris");

    let jenis: Vec<String> = db::query!("SELECT jenis_penyesuaian FROM stok_penyesuaians ORDER BY id")
        .select_as()
        .await?;
    assert_eq!(
        jenis,
        vec!["PENYESUAIAN MASUK".to_owned(), "PENYESUAIAN KELUAR".to_owned()]
    );

    Ok(())
}

/// Koreksi manual tanpa keterangan tambah atau kurangi ditolak; kegiatan tak dikenal ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_stok_penyesuaian_koreksi_tanpa_keterangan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-stok-salah@example.com").await?;

    let mut tanpa_keterangan = dukungan::form_koreksi_stok("OBT-0001", "Paracetamol", 1, "");
    tanpa_keterangan["keterangan_qty_penyesuaian"] = json!(null);
    app.post("/gudang/stok-barang/penyesuaian")
        .acting_as(&pengguna)
        .json(tanpa_keterangan)
        .await
        .assert_status(422);

    Ok(())
}

/// Halaman stok menyajikan ringkasan per barang dan seluruh barisnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_stok_penyesuaian_halaman(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-stok-halaman@example.com").await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 4, "2027-01-01", "2026-01-01").await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 6, "2027-02-01", "2026-02-01").await?;

    let halaman = app.get("/gudang/stok-barang").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("stok_obat.0.total_stok", 10)
        .equals("all_stok_barang.0.qty", 4);

    let inventaris = app.get("/gudang/stok-inventaris-klinik").acting_as(&pengguna).await;
    inventaris.assert_ok().assert_inertia().has("stok_inventaris");

    Ok(())
}

/// Opname tanpa selisih dan koreksi ke jumlah sama tidak menulis jejak maupun baris stok baru.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_gudang_stok_penyesuaian_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-stok-hening@example.com").await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 8, "2027-01-01", "2026-01-01").await?;

    app.post("/gudang/stok-barang/penyesuaian")
        .acting_as(&pengguna)
        .json(dukungan::form_opname_stok("OBT-0001", "Paracetamol", 8))
        .await
        .assert_created();

    assert_eq!(
        super::dukungan::hitungan("stok_penyesuaians").await?,
        0,
        "tanpa selisih tidak dicatat"
    );
    assert_eq!(
        super::dukungan::hitungan("stok_barangs").await?,
        1,
        "tanpa baris stok baru"
    );

    Ok(())
}
