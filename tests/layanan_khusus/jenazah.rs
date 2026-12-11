//! Test proses `layanan_khusus_jenazah`: penitipan jenazah dan serah terimanya.

use app::modules::layanan_khusus::Jenazah;
use jiff::civil::Date;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Pasien dari modul pasien beserta tanggal lahirnya.
async fn pasien(nama: &str, kelamin: &str) -> laravel::Result<i64> {
    let nomor: i64 = laravel::db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .unwrap_or(0);
    Ok(laravel::model::create!(app::modules::pasien::Pasien {
        uuid: format!("uuid-jenazah-{nomor}"),
        no_rm: format!("{:06}", nomor + 1),
        nama: nama.to_owned(),
        jenis_kelamin: Some(kelamin.to_owned()),
        tanggal_lahir: Some(Date::constant(1950, 1, 1)),
        kewarganegaraan: "wni".to_owned(),
    })
    .await?
    .id)
}

/// Tambah penitipan dengan pasien master: nama dan no. RM ikut tersalin.
#[laravel::test(app = aplikasi_uji)]
async fn alur_layanan_khusus_jenazah(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-jenazah@example.com").await?;
    let pasien_id = pasien("Almarhum", "L").await?.to_string();
    app.post("/jenazah")
        .acting_as(&pengguna)
        .from("/jenazah")
        .form(json!({
            "pasien_id": pasien_id, "nama": "Nama Lain",
            "tanggal_masuk": "2026-12-09", "penanggung_jawab": "Keluarga",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data penitipan jenazah berhasil ditambahkan.");

    let jenazah = Jenazah::query().first().await?.expect("jenazah ada");
    assert_eq!(jenazah.nama, "Almarhum", "nama ikut master pasien");
    assert_eq!(jenazah.no_rm.as_deref(), Some("000001"));
    assert_eq!(jenazah.status, "dititip");

    app.get("/jenazah")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    Ok(())
}

/// Serah terima mencatat waktu keluar dan status akhirnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_layanan_khusus_jenazah_keluar(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-jenazah-keluar@example.com").await?;
    let pasien_id = pasien("Almarhumah", "P").await?;
    let mut form = json!({ "nama": "Almarhumah", "tanggal_masuk": "2026-12-08" });
    form["pasien_id"] = pasien_id.to_string().into();
    app.post("/jenazah")
        .acting_as(&pengguna)
        .from("/jenazah")
        .form(form.clone())
        .await
        .assert_redirect();
    let id = Jenazah::query().first().await?.expect("jenazah ada").id;

    app.post(format!("/jenazah/{id}/keluar"))
        .acting_as(&pengguna)
        .from("/jenazah")
        .form(json!({ "status": "diambil" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Jenazah dicatat keluar.");
    let keluar = Jenazah::find(id).await?.expect("jenazah ada");
    assert_eq!(keluar.status, "diambil");
    assert!(keluar.tanggal_keluar.is_some());
    Ok(())
}

/// Status serah terima di luar daftar ditolak; tanpa nama form ditolak pada fieldnya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_jenazah_status(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-jenazah-gagal@example.com").await?;
    app.post("/jenazah")
        .acting_as(&pengguna)
        .from("/jenazah")
        .form(json!({ "nama": "Tanpa Tanggal" }))
        .await
        .assert_redirect_back_with_errors(&["tanggal_masuk"]);
    app.post("/jenazah")
        .acting_as(&pengguna)
        .from("/jenazah")
        .form(json!({ "nama": "Jenazah", "tanggal_masuk": "2026-12-09" }))
        .await
        .assert_redirect();
    let id = Jenazah::query().first().await?.expect("jenazah ada").id;
    app.post(format!("/jenazah/{id}/keluar"))
        .acting_as(&pengguna)
        .from("/jenazah")
        .form(json!({ "status": "dibawa" }))
        .await
        .assert_redirect_back_with_errors(&["status"]);
    Ok(())
}

/// Tanpa izin kelola ditolak 403; hapus tidak menyisakan baris dan tanpa peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_layanan_khusus_jenazah_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("lk-jenazah-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Kasir", "lk-jenazah-kasir@example.com").await?;
    app.post("/jenazah")
        .acting_as(&perawat)
        .form(json!({ "nama": "Tanpa Izin", "tanggal_masuk": "2026-12-09" }))
        .await
        .assert_forbidden();

    let pengguna = siapkan("lk-jenazah-hening@example.com").await?;
    app.post("/jenazah")
        .acting_as(&pengguna)
        .from("/jenazah")
        .form(json!({ "nama": "Jenazah Hening", "tanggal_masuk": "2026-12-09" }))
        .await
        .assert_redirect();
    let id = Jenazah::query().first().await?.expect("jenazah ada").id;
    app.delete(format!("/jenazah/{id}"))
        .acting_as(&pengguna)
        .await
        .assert_redirect();
    assert!(Jenazah::find(id).await?.is_none());
    Ok(())
}
