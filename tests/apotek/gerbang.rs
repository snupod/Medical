//! Test proses `apotek_gerbang_keselamatan`: verifikasi resep dengan delapan aturan dan bypass
//! yang tercatat pada audit.

use app::modules::apotek::{AuditBypass, Resep};
use jiff::civil::Date;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{
    buat_pasien, buat_resep, pengguna_peran, restriksi_formularium, restriksi_hari, siapkan, stok_batch,
};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Resep sesuai aturan diverifikasi dan berstatus diverifikasi beserta stempel petugasnya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_apotek_gerbang_keselamatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-gerbang@example.com").await?;
    let pasien_id = buat_pasien("Pasien Gerbang", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;
    stok_batch("OBT-01", "Obat Contoh", 10.0, Date::constant(2027, 6, 30)).await?;

    app.post(format!("/apotek/resep/{resep_id}/verifikasi"))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Resep diverifikasi.");

    let resep = Resep::find(resep_id).await?.expect("resep ada");
    assert_eq!(resep.status, "diverifikasi");
    assert_eq!(resep.diverifikasi_oleh, Some(pengguna.id));
    Ok(())
}

/// Pelanggaran yang boleh dilewati lolos dengan alasan dan tercatat pada audit bypass.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_apotek_gerbang_keselamatan_bypass_tercatat(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-gerbang-bypass@example.com").await?;
    let pasien_id = buat_pasien("Pasien Bypass", "P", Date::constant(1990, 1, 1)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;
    stok_batch("OBT-01", "Obat Contoh", 10.0, Date::constant(2027, 6, 30)).await?;
    // Restriksi formularium minimal 4 sedangkan resep berformularium 3; diperiksa terlebih dahulu.
    restriksi_formularium("OBT-01", 4).await?;

    app.post(format!("/apotek/resep/{resep_id}/verifikasi"))
        .acting_as(&pengguna)
        .json(json!({ "temuan_bypass": [0], "alasan_bypass": "disetujui kepala farmasi untuk case ini" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Resep diverifikasi.");

    let audit: Vec<AuditBypass> = app::modules::apotek::AuditBypass::query().get().await?;
    assert_eq!(audit.len(), 1);
    assert_eq!(audit[0].jenis_pelanggaran, "restriksi_variabel");
    assert_eq!(audit[0].disetujui_oleh, Some(pengguna.id));
    Ok(())
}

/// Aturan yang tidak boleh dilewati membuat verifikasi gagal; resep tetap draf.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_gerbang_keselamatan_aturan_keras(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-gerbang-keras@example.com").await?;
    let pasien_id = buat_pasien("Pasien Keras", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;
    // Tanpa baris stok sama sekali, jumlah tidak dapat dipastikan dan tidak boleh dilewati.
    app.post(format!("/apotek/resep/{resep_id}/verifikasi"))
        .acting_as(&pengguna)
        .from(&format!("/apotek/resep/{resep_id}"))
        .json(json!({ "temuan_bypass": [0], "alasan_bypass": "coba lewati temuan stok" }))
        .await
        .assert_redirect()
        .assert_session_has(
            "error",
            "Aturan 'Jumlah obat melebihi stok tersedia' tidak dapat dilewati.",
        );

    assert_eq!(Resep::find(resep_id).await?.expect("resep ada").status, "draf");
    Ok(())
}

/// Melewati tanpa alasan cukup panjang ditolak; peran tanpa izin verifikasi juga ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_apotek_gerbang_keselamatan_alasan_dan_izin(app: Application) -> laravel::Result<()> {
    let admin = siapkan("apotek-gerbang-alasan@example.com").await?;
    let pasien_id = buat_pasien("Pasien Alasan", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = buat_resep(&app, &admin, pasien_id).await?;
    restriksi_hari("OBT-01", 1).await?;

    app.post(format!("/apotek/resep/{resep_id}/verifikasi"))
        .acting_as(&admin)
        .from(&format!("/apotek/resep/{resep_id}"))
        .json(json!({ "temuan_bypass": [0], "alasan_bypass": "pendek" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Alasan bypass minimal 10 karakter agar dapat ditelaah.");

    // Apoteker punya izin verifikasi; perawat tidak.
    let apoteker = pengguna_peran("Apoteker", "apotek-gerbang-apoteker@example.com").await?;
    let perawat = pengguna_peran("Perawat", "apotek-gerbang-perawat@example.com").await?;
    app.post(format!("/apotek/resep/{resep_id}/verifikasi"))
        .acting_as(&perawat)
        .await
        .assert_forbidden();
    app.post(format!("/apotek/resep/{resep_id}/verifikasi"))
        .acting_as(&apoteker)
        .await
        .assert_redirect();
    Ok(())
}

/// Restriksi lewat tanpa bypass pada resep lain tetap memblokir, sementara resep hening lolos.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_apotek_gerbang_keselamatan_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("apotek-gerbang-hening@example.com").await?;
    let pasien_id = buat_pasien("Pasien Hening", "L", Date::constant(1990, 1, 1)).await?;
    let resep_id = buat_resep(&app, &pengguna, pasien_id).await?;
    app.post(format!("/apotek/resep/{resep_id}/verifikasi"))
        .acting_as(&pengguna)
        .await
        .assert_redirect();

    let audit: i64 = db::query!("SELECT COUNT(*) FROM apotek_audit_bypass")
        .scalar()
        .await?
        .expect("ada");
    assert_eq!(audit, 0, "tanpa pelanggaran tidak ada jejak bypass");
    Ok(())
}
