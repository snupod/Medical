//! Test proses `sdm_lisensi`: mencatat lisensi dan memperingatkan yang berakhir dalam sebulan.

use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::form_dokter;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Halaman lisensi: daftar urut masa berakhir, peringatan yang berakhir dalam sebulan, dan
/// pilihan dokter; pencatatan baru memakai nomor dan nama dokter pada pesannya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_sdm_lisensi(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-lisensi@example.com").await?;
    app.post("/sdm/dokter")
        .acting_as(&pengguna)
        .form(form_dokter("Dr. Budi", "D001", &induk))
        .await
        .assert_redirect();
    let dokter = app::modules::sdm_payroll::Dokter::query()
        .filter(app::modules::sdm_payroll::Dokter::kode.eq("D001"))
        .first()
        .await?
        .expect("dokter ada");

    app.post("/sdm/lisensi")
        .acting_as(&pengguna)
        .form(json!({
            "dokter_id": dokter.id.to_string(),
            "jenis": "str",
            "nomor": "PA1234567",
            "penerbit": "PPDI Jawa Timur",
            "mulai": "2026-01-01",
            "berakhir": "2026-12-20",
            "catatan": "STR reguler",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Lisensi PA1234567 tercatat untuk Dr. Budi.");

    let halaman = app.get("/sdm/lisensi").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("lisensis.data.0.jenis", "str")
        .equals("lisensis.data.0.nomor", "PA1234567")
        .equals("lisensis.data.0.berakhir", "2026-12-20")
        .equals("lisensis.data.0.dokter", "Dr. Budi")
        .equals("lisensis.data.0.dokter_kode", "D001")
        .has("berakhirDalam")
        .has("dokters");

    Ok(())
}

/// Lisensi yang berakhir dalam sebulan muncul pada peringatan; yang berakhir di luar itu tidak.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_sdm_lisensi_peringatan_sebulan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-lisensi-peringatan@example.com").await?;
    app.post("/sdm/dokter")
        .acting_as(&pengguna)
        .form(form_dokter("Dr. Budi", "D001", &induk))
        .await
        .assert_redirect();
    let dokter = app::modules::sdm_payroll::Dokter::query()
        .filter(app::modules::sdm_payroll::Dokter::kode.eq("D001"))
        .first()
        .await?
        .expect("dokter ada");

    let hari_ini = crate_tanggal_sekarang();
    let dekat = hari_ini.checked_add(jiff::Span::new().weeks(2)).expect("sah");
    let jauh = hari_ini.checked_add(jiff::Span::new().months(4)).expect("sah");
    create!(app::modules::sdm_payroll::Lisensi {
        dokter_id: dokter.id,
        jenis: "str".to_owned(),
        nomor: "PA-DEKAT".to_owned(),
        penerbit: None,
        mulai: Some(hari_ini),
        berakhir: Some(dekat),
        catatan: None,
    })
    .await?;
    create!(app::modules::sdm_payroll::Lisensi {
        dokter_id: dokter.id,
        jenis: "sip".to_owned(),
        nomor: "SIK-JAUH".to_owned(),
        penerbit: None,
        mulai: Some(hari_ini),
        berakhir: Some(jauh),
        catatan: None,
    })
    .await?;

    let halaman = app.get("/sdm/lisensi").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("berakhirDalam.0.nomor", "PA-DEKAT")
        .equals("berakhirDalam.0.dokter", "Dr. Budi")
        .has_count("berakhirDalam", 1)
        .has_count("lisensis.data", 2);

    Ok(())
}

/// Tanggal hari ini menurut zona aplikasi.
fn crate_tanggal_sekarang() -> jiff::civil::Date {
    app::kernel::waktu::tanggal(app::adaptor::waktu::sekarang()).expect("tanggal sah")
}

/// Pasangan dokter-jenis-nomor yang sama ditolak pada fieldnya (lama: 500).
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_lisensi_nomor_ganda(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-lisensi-ganda@example.com").await?;
    app.post("/sdm/dokter")
        .acting_as(&pengguna)
        .form(form_dokter("Dr. Budi", "D001", &induk))
        .await
        .assert_redirect();
    let dokter = app::modules::sdm_payroll::Dokter::query()
        .filter(app::modules::sdm_payroll::Dokter::kode.eq("D001"))
        .first()
        .await?
        .expect("dokter ada");
    let isi = json!({
        "dokter_id": dokter.id.to_string(),
        "jenis": "str",
        "nomor": "PA1234567",
    });

    app.post("/sdm/lisensi")
        .acting_as(&pengguna)
        .form(isi.clone())
        .await
        .assert_redirect();
    app.post("/sdm/lisensi")
        .acting_as(&pengguna)
        .from("/sdm/lisensi")
        .form(isi)
        .await
        .assert_redirect_back_with_errors(&["nomor"]);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM sdm_lisensis")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1);

    Ok(())
}

/// Jenis yang tidak dikenal dan nomor kosong ditolak pada fieldnya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_lisensi_masukan_tidak_sah(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-lisensi-salah@example.com").await?;
    app.post("/sdm/dokter")
        .acting_as(&pengguna)
        .form(form_dokter("Dr. Budi", "D001", &induk))
        .await
        .assert_redirect();

    app.post("/sdm/lisensi")
        .acting_as(&pengguna)
        .from("/sdm/lisensi")
        .form(json!({ "dokter_id": "1", "jenis": "ktp", "nomor": "X" }))
        .await
        .assert_redirect_back_with_errors(&["jenis"]);

    app.post("/sdm/lisensi")
        .acting_as(&pengguna)
        .from("/sdm/lisensi")
        .form(json!({ "dokter_id": "1", "jenis": "str", "nomor": "" }))
        .await
        .assert_redirect_back_with_errors(&["nomor"]);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM sdm_lisensis")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0);

    Ok(())
}

/// Peran tanpa izin lisensi ditolak 403.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_lisensi_tanpa_izin(app: Application) -> laravel::Result<()> {
    let _ = super::dukungan::siapkan_tanpa_induk("sdm-lisensi-izin@example.com").await?;
    let kasir = super::dukungan::pengguna_peran("Kasir", "sdm-kasir-lisensi@example.com").await?;

    app.get("/sdm/lisensi").acting_as(&kasir).await.assert_forbidden();
    app.post("/sdm/lisensi")
        .acting_as(&kasir)
        .form(json!({ "dokter_id": "1", "jenis": "str", "nomor": "X" }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Mencatat berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn peringatan_sdm_lisensi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-hening-lisensi@example.com").await?;
    app.post("/sdm/dokter")
        .acting_as(&pengguna)
        .form(form_dokter("Dr. Budi", "D001", &induk))
        .await
        .assert_redirect();
    let dokter = app::modules::sdm_payroll::Dokter::query()
        .filter(app::modules::sdm_payroll::Dokter::kode.eq("D001"))
        .first()
        .await?
        .expect("dokter ada");

    for nomor in ["PA-1", "PA-2"] {
        app.post("/sdm/lisensi")
            .acting_as(&pengguna)
            .form(json!({ "dokter_id": dokter.id.to_string(), "jenis": "str", "nomor": nomor }))
            .await
            .assert_redirect();
    }
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM sdm_lisensis")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 2);

    Ok(())
}
