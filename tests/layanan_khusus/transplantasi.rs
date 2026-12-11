//! Test proses `layanan_khusus_transplantasi`: antrean organ dan pencocokan FIFO.

use app::modules::layanan_khusus::AntrianTransplantasi;
use jiff::civil::Date;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Pasien untuk test transplantasi; id diambil dari database.
async fn pasien(nama: &str) -> laravel::Result<i64> {
    let nomor: i64 = laravel::db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .unwrap_or(0);
    Ok(laravel::model::create!(app::modules::pasien::Pasien {
        uuid: format!("uuid-trans-{nomor}"),
        no_rm: format!("{:06}", nomor + 1),
        nama: nama.to_owned(),
        kewarganegaraan: "wni".to_owned(),
    })
    .await?
    .id)
}

fn form(pasien_id: i64, organ: &str) -> serde_json::Value {
    json!({ "pasien_id": pasien_id.to_string(), "organ": organ, "tanggal_daftar": "2026-12-01" })
}

/// Antrean tersimpan dengan snapshot pasien; halaman menampilkannya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_layanan_khusus_transplantasi(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-trans@example.com").await?;
    let pasien_id = pasien("Pasien Ginjal").await?;
    app.post("/transplantasi")
        .acting_as(&pengguna)
        .from("/transplantasi")
        .form(form(pasien_id, "ginjal"))
        .await
        .assert_redirect()
        .assert_session_has("success", "Antrean transplantasi berhasil ditambahkan.");

    let antrean = AntrianTransplantasi::query().first().await?.expect("antrean ada");
    assert_eq!(antrean.nama_pasien.as_deref(), Some("Pasien Ginjal"));
    assert_eq!(antrean.status, "menunggu");

    app.get("/transplantasi")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    Ok(())
}

/// Pencocokan FIFO memilih prioritas tertinggi lalu tanggal daftar terawal.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_layanan_khusus_transplantasi_cocokkan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-trans-cocok@example.com").await?;
    let id_lama = pasien("Pasien Lama").await?;
    let id_prioritas = pasien("Pasien Prioritas").await?;
    // Antrean terawal.
    app.post("/transplantasi")
        .acting_as(&pengguna)
        .from("/transplantasi")
        .form(form(id_lama, "ginjal"))
        .await
        .assert_redirect();
    // Prioritas lebih tinggi meski terdaftar belakangan.
    let mut berprioritas = form(id_prioritas, "ginjal");
    berprioritas["prioritas"] = "5".into();
    app.post("/transplantasi")
        .acting_as(&pengguna)
        .from("/transplantasi")
        .form(berprioritas)
        .await
        .assert_redirect();

    app.post("/transplantasi/cocokkan")
        .acting_as(&pengguna)
        .from("/transplantasi")
        .form(json!({ "organ": "ginjal" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Antrean cocok ditemukan.");
    let cocok = AntrianTransplantasi::query()
        .filter(AntrianTransplantasi::status.eq("cocok"))
        .first()
        .await?
        .expect("ada yang cocok");
    assert_eq!(cocok.pasien_id, id_prioritas, "prioritas tertinggi menang");
    Ok(())
}

/// Tanpa antrean cocok menjawab galat; organ di luar daftar ditolak validasi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_transplantasi_tak_cocok(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-trans-gagal@example.com").await?;
    app.post("/transplantasi/cocokkan")
        .acting_as(&pengguna)
        .from("/transplantasi")
        .form(json!({ "organ": "hati" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Tidak ada antrean yang cocok.");
    app.post("/transplantasi")
        .acting_as(&pengguna)
        .from("/transplantasi")
        .form(form(1, "mata"))
        .await
        .assert_redirect_back_with_errors(&["organ"]);
    assert!(AntrianTransplantasi::query().first().await?.is_none());
    let _ = Date::constant(2026, 12, 1);
    Ok(())
}

/// Tanpa izin `transplantasi.create` ditolak 403; antrean hening tanpa peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_layanan_khusus_transplantasi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("lk-trans-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "lk-trans-perawat@example.com").await?;
    app.post("/transplantasi")
        .acting_as(&perawat)
        .form(form(1, "ginjal"))
        .await
        .assert_forbidden();

    let pengguna = siapkan("lk-trans-hening@example.com").await?;
    let pasien_id = pasien("Pasien Hening").await?;
    app.post("/transplantasi")
        .acting_as(&pengguna)
        .from("/transplantasi")
        .form(form(pasien_id, "jantung"))
        .await
        .assert_redirect();
    assert_eq!(AntrianTransplantasi::query().count().await?, 1);
    Ok(())
}
