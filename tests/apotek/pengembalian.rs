//! Test proses `apotek_pengembalian`: pembatalan resep beserta pengembalian stok dari ledger.

use app::modules::apotek::{Resep, StokMutasi};
use jiff::civil::Date;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{buat_pasien, buat_resep, pengguna_peran, siapkan, stok_batch};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Pembatalan tanpa penyerahan tidak menulis baris penyesuaian palsu di ledger.
#[laravel::test(app = aplikasi_uji)]
async fn alur_apotek_pengembalian(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-balik@example.com").await?;
    let pasien_id = buat_pasien("Pasien Batal", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;

    app.post(format!("/apotek/resep/{resep_id}/batal"))
        .acting_as(&pengguna)
        .form(json!({ "catatan": "pasien tidak jadi memakai obat ini" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Resep dibatalkan.");

    assert_eq!(Resep::find(resep_id).await?.expect("resep ada").status, "dibatalkan");
    let penyesuaian: i64 = db::query!("SELECT COUNT(*) FROM apotek_stok_mutasi WHERE tipe = 'penyesuaian'")
        .scalar()
        .await?
        .expect("ada");
    assert_eq!(penyesuaian, 0, "draf yang dibatalkan tidak memotong stok");
    Ok(())
}

/// Batal setelah penyerahan mengembalikan stok batch asalnya dan menandai baris keluar.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_apotek_pengembalian_stok_kembali(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-balik-stok@example.com").await?;
    let pasien_id = buat_pasien("Pasien Kembali", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;
    let batch = stok_batch("OBT-01", "Obat Contoh", 5.0, Date::constant(2027, 6, 30)).await?;
    // Serahkan obat resepnya (potong stok FEFO dengan rujukan resep) lalu batalkan.
    let diserahkan = app::modules::apotek::pengurang::serahkan_resep(resep_id, pengguna.id).await?;
    assert_eq!(diserahkan, 1);
    let mutasi_keluar = mutasi("keluar", "apotek_resep", resep_id)
        .await?
        .expect("stok terpotong");
    assert_eq!(mutasi_keluar.referensi_id, Some(resep_id));

    app.post(format!("/apotek/resep/{resep_id}/batal"))
        .acting_as(&pengguna)
        .form(json!({ "catatan": "obat dikembalikan ke batch asalnya" }))
        .await
        .assert_redirect();

    let sisa: f64 = db::query!("SELECT CAST(qty AS DOUBLE) FROM stok_apoteks WHERE id = {batch}")
        .scalar()
        .await?
        .expect("batch ada");
    assert_eq!(sisa, 5.0, "stok kembali utuh");
    let balik = mutasi("penyesuaian", "apotek_resep", resep_id)
        .await?
        .expect("pengembalian tercatat");
    assert_eq!(balik.qty.to_f64(), Some(2.0));
    let keluar = StokMutasi::find(mutasi_keluar.id).await?.expect("baris keluar ada");
    assert_eq!(
        keluar.dibalik_oleh,
        Some(balik.id),
        "baris keluar ditandai sudah dibalik"
    );
    Ok(())
}

/// Pembatalan kedua ditolak; resep sudah berstatus dibatalkan.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_pengembalian_dua_kali(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-balik-dua@example.com").await?;
    let pasien_id = buat_pasien("Pasien Dua", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;
    app.post(format!("/apotek/resep/{resep_id}/batal"))
        .acting_as(&pengguna)
        .form(json!({ "catatan": "pembatalan pertama yang sah" }))
        .await
        .assert_redirect();
    app.post(format!("/apotek/resep/{resep_id}/batal"))
        .acting_as(&pengguna)
        .from(&format!("/apotek/resep/{resep_id}"))
        .form(json!({ "catatan": "pembatalan kedua yang ditolak" }))
        .await
        .assert_redirect()
        .assert_session_has(
            "error",
            "Resep berstatus 'dibatalkan' tidak dapat diproses lebih lanjut.",
        );
    Ok(())
}

/// Tanpa izin `apotek.resep_batal` ditolak 403; tanpa peringatan pada pembatalan sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_apotek_pengembalian_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("apotek-baliz-izin@example.com").await?;
    let perawat = pengguna_peran("Perawat", "apotek-balik-perawat@example.com").await?;
    app.post("/apotek/resep/1/batal")
        .acting_as(&perawat)
        .form(json!({ "catatan": "tanpa izin tidak boleh batal" }))
        .await
        .assert_forbidden();

    let pengguna = siapkan("apotek-balik-hening@example.com").await?;
    let pasien_id = buat_pasien("Pasien Hening", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;
    app.post(format!("/apotek/resep/{resep_id}/batal"))
        .acting_as(&pengguna)
        .form(json!({ "catatan": "pembatalan yang tidak menyisakan peringatan" }))
        .await
        .assert_redirect();
    let saldo: i64 = db::query!("SELECT COUNT(*) FROM stok_apoteks")
        .scalar()
        .await?
        .expect("ada");
    assert_eq!(saldo, 0, "tidak ada stok yang tersentuh");
    Ok(())
}

/// Form pengembalian tanpa form_aktual; pembatalan menolak catatan kosong.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_pengembalian_tanpa_catatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-balik-catatan@example.com").await?;
    let pasien_id = buat_pasien("Pasien Catatan", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;
    app.post(format!("/apotek/resep/{resep_id}/batal"))
        .acting_as(&pengguna)
        .from(&format!("/apotek/resep/{resep_id}"))
        .form(json!({ "catatan": "" }))
        .await
        .assert_redirect_back_with_errors(&["catatan"]);
    Ok(())
}

/// Mutasi terakhir satu tipe untuk satu resep.
async fn mutasi(tipe: &str, referensi_tipe: &str, resep_id: i64) -> laravel::Result<Option<StokMutasi>> {
    StokMutasi::query()
        .filter(
            StokMutasi::tipe.eq(tipe)
                & StokMutasi::referensi_tipe.eq(referensi_tipe)
                & StokMutasi::referensi_id.eq(resep_id),
        )
        .order_by(StokMutasi::id.desc())
        .first()
        .await
}
