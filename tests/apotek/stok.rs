//! Test proses `apotek_stok`: halaman stok apotek, tambah batch, dan stok terbuka.

use app::modules::apotek::{StokApotek, StokMutasi, StokTerbuka};
use jiff::civil::Date;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{siapkan, stok_batch};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Batch baru tercatat beserta halaman stoknya; ledger mencatat masuknya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_apotek_stok(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-stok@example.com").await?;

    app.post("/apotek/stok-apotek")
        .acting_as(&pengguna)
        .from("/apotek/stok-apotek")
        .form(json!({
            "kode_obat": "OBT-01", "nama_obat": "Obat Contoh",
            "qty": "10", "satuan": "tablet", "expired": "2027-06-30",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Berhasil menambahkan 10 tablet Obat Contoh ke stok apotek!");

    let batch = StokApotek::query().first().await?.expect("batch ada");
    assert_eq!((batch.kode_obat.as_str(), batch.qty.to_f64()), ("OBT-01", Some(10.0)));
    let masuk = StokMutasi::query().first().await?.expect("ledger masuk ada");
    assert_eq!((masuk.tipe.as_str(), masuk.qty.to_f64()), ("masuk", Some(10.0)));

    app.get("/apotek/stok-apotek")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    Ok(())
}

/// Buka obat menjadi stok terbuka memotong satu unit batch FEFO, isi ulang memotong lagi.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_apotek_stok_terbuka(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-terbuka@example.com").await?;
    let batch = stok_batch("OBT-01", "Obat Contoh", 10.0, Date::constant(2027, 1, 31)).await?;

    app.post("/apotek/stok-terbuka")
        .acting_as(&pengguna)
        .form(json!({ "kode_obat": "OBT-01", "nama_obat": "Obat Contoh", "volume": "5", "satuan": "ml" }))
        .await
        .assert_ok()
        .assert_json(json!({ "status": "success", "message": "Stok terbuka berhasil ditambahkan" }));

    let terbuka = StokTerbuka::query().first().await?.expect("stok terbuka ada");
    assert_eq!(
        terbuka.tanggal_kadaluarsa,
        Date::constant(2027, 1, 31),
        "mengikuti batch FEFO"
    );
    let sisa: f64 = db::query!("SELECT CAST(qty AS DOUBLE) FROM stok_apoteks WHERE id = {batch}")
        .scalar()
        .await?
        .expect("batch ada");
    assert_eq!(sisa, 9.0, "satu unit dipotong saat membuka");

    let id = terbuka.id;
    app.post(format!("/apotek/stok-terbuka/{id}/isi-ulang"))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "status": "success", "message": "Stok terbuka berhasil diisi ulang" }));
    let diisi = StokTerbuka::find(id).await?.expect("masih ada");
    assert_eq!(diisi.volume.to_f64(), Some(5.0), "volume kembali ke ukuran penuhnya");

    app.put(format!("/apotek/stok-terbuka/{id}"))
        .acting_as(&pengguna)
        .form(json!({ "volume": "3", "ukuran": "5", "satuan": "ml", "tanggal_kadaluarsa": "2027-01-31" }))
        .await
        .assert_ok();
    assert_eq!(
        StokTerbuka::find(id).await?.expect("masih ada").volume.to_f64(),
        Some(3.0)
    );

    app.delete(format!("/apotek/stok-terbuka/{id}"))
        .acting_as(&pengguna)
        .await
        .assert_ok();
    assert!(StokTerbuka::find(id).await?.is_none());
    Ok(())
}

/// Form stok terbuka dengan obat yang tidak ada ditolak; batch baru wajib tanggal kedaluwarsa.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_stok_masukan_kurang(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-stok-gagal@example.com").await?;

    app.post("/apotek/stok-apotek")
        .acting_as(&pengguna)
        .from("/apotek/stok-apotek")
        .form(json!({ "kode_obat": "OBT-01", "nama_obat": "Obat Contoh", "qty": "10", "satuan": "tablet" }))
        .await
        .assert_redirect_back_with_errors(&["expired"]);

    app.post("/apotek/stok-terbuka")
        .acting_as(&pengguna)
        .from("/apotek")
        .form(json!({ "kode_obat": "OBT-01", "nama_obat": "Obat Contoh", "volume": "5" }))
        .await
        .assert_redirect_back_with_errors(&["satuan"]);
    Ok(())
}

/// Tanpa izin `apotek.stok_create` penambahan stok ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_stok_tanpa_izin(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("apotek-stok-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "apotek-stok-perawat@example.com").await?;
    app.post("/apotek/stok-apotek")
        .acting_as(&perawat)
        .form(json!({ "kode_obat": "OBT-01", "nama_obat": "Obat", "qty": "1", "satuan": "t", "expired": "2027-01-01" }))
        .await
        .assert_forbidden();
    Ok(())
}

/// Tanpa peringatan pada halaman stok yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_apotek_stok_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-stok-hening@example.com").await?;
    app.get("/apotek/stok-bhp").acting_as(&pengguna).await.assert_ok();
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM stok_terbukas")
        .scalar()
        .await?
        .expect("ada");
    assert_eq!(jumlah, 0);
    Ok(())
}

/// Sumber batch stok klinik milik gudang: ambil stok klinik FEFO melahirkan batch apotek dengan
/// tanggal kedaluwarsa yang dihitung dari `expired` batch gudang yang dipotong, bukan dari form.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_apotek_stok_sumber_batch_gudang(_app: Application) -> laravel::Result<()> {
    let hari = jiff::civil::date(2026, 12, 10);
    // Dua batch gudang: kedaluwarsa terdekat dipotong lebih dulu (FEFO).
    super::dukungan::stok_klinik("OBT-K01", "2026-12-31", 4).await?;
    super::dukungan::stok_klinik("OBT-K01", "2027-06-30", 6).await?;

    let lahir = app::modules::apotek::batch_gudang::ambil_dari_gudang("OBT-K01", "Obat Klinik", 5, "tablet", hari)
        .await
        .expect("ambil batch gudang");

    assert_eq!(lahir.len(), 2, "satu permintaan memotong dua batch gudang");
    assert_eq!(lahir[0].qty.to_f64(), Some(4.0), "batch FEFO terdekat habis lebih dulu");
    assert_eq!(lahir[0].expired, jiff::civil::date(2026, 12, 31));
    assert_eq!(lahir[1].qty.to_f64(), Some(1.0));
    assert_eq!(lahir[1].expired, jiff::civil::date(2027, 6, 30));

    let sisa = app::modules::apotek::batch_gudang::total_stok("OBT-K01").await?;
    assert_eq!(sisa, 5, "sisa stok klinik dikurangi permintaan");

    let tersedia = app::modules::apotek::batch_gudang::daftar_obat_tersedia().await?;
    assert_eq!(tersedia.len(), 1, "satu kode obat masih bersisa");
    assert_eq!(tersedia[0].total_stok, 5);

    let batch_apotek: Vec<StokApotek> = StokApotek::query().order_by(StokApotek::id).get().await?;
    assert_eq!(
        batch_apotek.len(),
        2,
        "dua baris batch apotek lahir dari dua batch gudang"
    );
    assert_eq!(
        batch_apotek[0].user_input, "System",
        "bukan form; lahir dari pemotongan gudang"
    );

    Ok(())
}

/// Stok klinik yang tidak mencukupi ditolak 422 dengan pesan seperti lama; tidak ada batch yang
/// lahir.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_stok_sumber_kurang(_app: Application) -> laravel::Result<()> {
    super::dukungan::stok_klinik("OBT-K02", "2027-01-31", 2).await?;

    let galat = app::modules::apotek::batch_gudang::ambil_dari_gudang(
        "OBT-K02",
        "Obat Klinik",
        5,
        "tablet",
        jiff::civil::date(2026, 12, 10),
    )
    .await
    .expect_err("stok kurang ditolak");
    assert_eq!(galat.to_string(), "Stok tidak mencukupi. Tersedia: 2, Diminta: 5");

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM stok_apoteks")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0, "tidak ada batch apotek yang lahir dari permintaan gagal");

    Ok(())
}
