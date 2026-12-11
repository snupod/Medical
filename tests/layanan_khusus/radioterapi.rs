//! Test proses `layanan_khusus_radioterapi`: fraksi penyinaran berurutan.

use app::modules::layanan_khusus::RadioterapiJadwal;
use jiff::civil::Date;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

fn form(pasien_id: i64, fraksi: i32) -> serde_json::Value {
    json!({
        "pasien_id": pasien_id.to_string(), "tanggal": "2026-12-09",
        "fraksi_ke": fraksi.to_string(), "dosis_gray": "2", "jenis": "eksternal",
    })
}

/// Pasien untuk test radioterapi; id diambil dari database.
async fn pasien(nama: &str) -> laravel::Result<i64> {
    let nomor: i64 = laravel::db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .unwrap_or(0);
    Ok(laravel::model::create!(app::modules::pasien::Pasien {
        uuid: format!("uuid-radio-{nomor}"),
        no_rm: format!("{:06}", nomor + 1),
        nama: nama.to_owned(),
        kewarganegaraan: "wni".to_owned(),
    })
    .await?
    .id)
}

/// Fraksi pertama harus 1 dan snapshot pasien ikut tersimpan.
#[laravel::test(app = aplikasi_uji)]
async fn alur_layanan_khusus_radioterapi(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-radio@example.com").await?;
    let pasien_id = pasien("Pasien Radio").await?;
    app.post("/radioterapi")
        .acting_as(&pengguna)
        .from("/radioterapi")
        .form(form(pasien_id, 2))
        .await
        .assert_redirect()
        .assert_session_has(
            "error",
            "Fraksi harus berurutan: fraksi berikutnya untuk pasien ini adalah 1.",
        );
    app.post("/radioterapi")
        .acting_as(&pengguna)
        .from("/radioterapi")
        .form(form(pasien_id, 1))
        .await
        .assert_redirect()
        .assert_session_has("success", "Jadwal radioterapi berhasil dibuat.");

    let jadwal = RadioterapiJadwal::query().first().await?.expect("jadwal ada");
    assert_eq!(jadwal.nama_pasien.as_deref(), Some("Pasien Radio"));

    app.get("/radioterapi")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    Ok(())
}

/// Fraksi berikutnya tepat satu di atas yang tertinggi, bahkan setelah selesai.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_layanan_khusus_radioterapi_berurutan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-radio-urut@example.com").await?;
    let pasien_id = pasien("Pasien Urut").await?;
    app.post("/radioterapi")
        .acting_as(&pengguna)
        .from("/radioterapi")
        .form(form(pasien_id, 1))
        .await
        .assert_redirect();
    let id = RadioterapiJadwal::query().first().await?.expect("jadwal ada").id;
    app.post(format!("/radioterapi/{id}/selesai"))
        .acting_as(&pengguna)
        .from("/radioterapi")
        .await
        .assert_redirect()
        .assert_session_has("success", "Fraksi radioterapi ditandai selesai.");

    app.post("/radioterapi")
        .acting_as(&pengguna)
        .from("/radioterapi")
        .form(form(pasien_id, 2))
        .await
        .assert_redirect()
        .assert_session_has("success", "Jadwal radioterapi berhasil dibuat.");
    assert_eq!(
        RadioterapiJadwal::query()
            .filter(RadioterapiJadwal::pasien_id.eq(pasien_id))
            .count()
            .await?,
        2
    );
    Ok(())
}

/// Selesai dan batal hanya dari status terjadwal; tanpa izin jadwal ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_radioterapi_status_dan_izin(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-radio-status@example.com").await?;
    let pasien_id = pasien("Pasien Status").await?;
    app.post("/radioterapi")
        .acting_as(&pengguna)
        .from("/radioterapi")
        .form(form(pasien_id, 1))
        .await
        .assert_redirect();
    let id = RadioterapiJadwal::query().first().await?.expect("jadwal ada").id;

    app.post(format!("/radioterapi/{id}/selesai"))
        .acting_as(&pengguna)
        .from("/radioterapi")
        .await
        .assert_redirect();
    app.post(format!("/radioterapi/{id}/batal"))
        .acting_as(&pengguna)
        .from("/radioterapi")
        .await
        .assert_redirect()
        .assert_session_has("error", "Hanya jadwal terjadwal yang dapat dibatalkan.");

    let _admin = siapkan("lk-radio-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "lk-radio-perawat@example.com").await?;
    app.post("/radioterapi")
        .acting_as(&perawat)
        .form(form(pasien_id, 1))
        .await
        .assert_forbidden();
    let _ = Date::constant(2026, 12, 9);
    Ok(())
}

/// Jenis di luar daftar ditolak; tanpa peringatan pada jadwal yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_layanan_khusus_radioterapi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-radio-hening@example.com").await?;
    let pasien_id = pasien("Pasien Hening").await?;
    let mut salah = form(pasien_id, 1);
    salah["jenis"] = "internal".into();
    app.post("/radioterapi")
        .acting_as(&pengguna)
        .from("/radioterapi")
        .form(salah)
        .await
        .assert_redirect_back_with_errors(&["jenis"]);
    app.post("/radioterapi")
        .acting_as(&pengguna)
        .from("/radioterapi")
        .form(form(pasien_id, 1))
        .await
        .assert_redirect();
    assert_eq!(RadioterapiJadwal::query().count().await?, 1);
    Ok(())
}
