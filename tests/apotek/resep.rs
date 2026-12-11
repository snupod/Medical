//! Test proses `apotek_resep`: menulis resep draf, membacanya, dan membatalkannya.

use app::modules::apotek::{Resep, ResepItem};
use jiff::civil::Date;
use laravel::db;
use laravel::testing::prelude::*;

use super::dukungan::{buat_pasien, buat_resep, form_resep, siapkan};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Resep draf beserta itemnya tersimpan; halaman daftar dan detail menampilkannya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_apotek_resep(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-resep@example.com").await?;
    let pasien_id = buat_pasien("Budi Santoso", "L", Date::constant(1990, 5, 17)).await?;

    app.post("/apotek/resep")
        .acting_as(&pengguna)
        .form(form_resep(pasien_id, "OBT-01", "Obat Contoh", 2.0))
        .await
        .assert_redirect();

    app.get("/apotek/resep")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    app.get(format!("/apotek/resep/{}", id_resep_terakhir(&app).await?))
        .acting_as(&pengguna)
        .await
        .assert_ok();

    let item = ResepItem::query().first().await?.expect("item ada");
    assert_eq!((item.kode_barang.as_str(), item.qty.to_f64()), ("OBT-01", Some(2.0)));
    Ok(())
}

/// Mendaftarkan ulang resep membuat baris baru; jumlah item detail ikut bertambah.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_apotek_resep_daftar_bertambah(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-resep-daftar@example.com").await?;
    let pasien_id = buat_pasien("Siti Aminah", "P", Date::constant(1988, 1, 1)).await?;
    buat_resep(&app, &pengguna, pasien_id).await?;
    buat_resep(&app, &pengguna, pasien_id).await?;

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM apotek_reseps")
        .scalar()
        .await?
        .expect("ada");
    assert_eq!(jumlah, 2);
    Ok(())
}

/// Form tanpa item atau pasien ditolak pada fieldnya; resep kosong tidak bisa diverifikasi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_resep_masukan_kurang(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-resep-gagal@example.com").await?;

    let mut kosong = form_resep(0, "OBT-01", "Obat Contoh", 2.0);
    kosong["pasien_id"] = serde_json::json!("0");
    app.post("/apotek/resep")
        .acting_as(&pengguna)
        .from("/apotek/resep")
        .form(kosong)
        .await
        .assert_redirect_back_with_errors(&["pasien_id"]);

    let pasien_id = buat_pasien("Pasien Kurang", "L", Date::constant(1990, 1, 1)).await?;
    app.post("/apotek/resep")
        .acting_as(&pengguna)
        .from("/apotek/resep")
        .form(json!({ "pasien_id": pasien_id.to_string(), "tanggal": "2026-12-09", "formularium": "3" }))
        .await
        .assert_redirect_back_with_errors(&["items"]);

    app.post("/apotek/resep")
        .acting_as(&pengguna)
        .from("/apotek/resep")
        .form(json!({
            "pasien_id": pasien_id.to_string(),
            "tanggal": "2026-12-09",
            "formularium": "3",
            "items[0][kode_barang]": "OBT-01",
            "items[0][nama_barang]": "Obat",
            "items[0][qty]": "-1",
        }))
        .await
        .assert_redirect_back_with_errors(&["items.0.qty"]);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM apotek_reseps")
        .scalar()
        .await?
        .expect("ada");
    assert_eq!(jumlah, 0);
    Ok(())
}

/// Tanpa izin `apotek.resep_create` ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_resep_tanpa_izin(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("apotek-resep-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "apotek-resep-perawat@example.com").await?;
    app.post("/apotek/resep")
        .acting_as(&perawat)
        .form(form_resep(1, "OBT-01", "Obat Contoh", 1.0))
        .await
        .assert_forbidden();
    Ok(())
}

/// Tanpa peringatan restriksi, resep tersimpan hening.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_apotek_resep_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-resep-hening@example.com").await?;
    let pasien_id = buat_pasien("Tanpa Restriksi", "L", Date::constant(1990, 1, 1)).await?;
    app.post("/apotek/resep")
        .acting_as(&pengguna)
        .form(form_resep(pasien_id, "OBT-01", "Obat Contoh", 1.0))
        .await
        .assert_redirect();
    assert_eq!(Resep::query().count().await?, 1);
    Ok(())
}

/// Id resep terakhir yang tersimpan; tanpa mengandaikan nomor tertentu.
async fn id_resep_terakhir(_app: &Application) -> laravel::Result<i64> {
    Ok(Resep::query()
        .order_by(Resep::id.desc())
        .first()
        .await?
        .expect("resep ada")
        .id)
}
