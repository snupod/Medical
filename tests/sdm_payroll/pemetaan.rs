//! Test proses `sdm_dokter_subspesialis`: pemetaan dokter ke subspesialis.

use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::form_dokter;
use app::modules::akses::User;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Halaman pemetaan menyajikan subspesialis dengan hitungan dokternya; pemasangan pertama
/// memasang penanda utama.
#[laravel::test(app = aplikasi_uji)]
async fn alur_sdm_dokter_subspesialis(app: Application) -> laravel::Result<()> {
    let (subspesialis, pengguna) = pemetaan_siap(&app).await?;
    let dokter = app::modules::sdm_payroll::Dokter::query()
        .filter(app::modules::sdm_payroll::Dokter::kode.eq("D001"))
        .first()
        .await?
        .expect("dokter ada");

    app.post("/datamaster/medis/subspesialis-mapping/pasang")
        .acting_as(&pengguna)
        .form(json!({
            "dokter_id": dokter.id.to_string(),
            "subspesialis_id": subspesialis.id.to_string(),
            "utama": "1",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Dokter berhasil dipasang ke subspesialis");

    let halaman = app
        .get("/datamaster/medis/subspesialis-mapping")
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("daftar.data.0.nama", "Gastro")
        .equals("daftar.data.0.spesialis.nama", "Penyakit Dalam")
        .equals("daftar.data.0.dokters_count", 1)
        .equals("dokters.0.nama", "Dr. Budi")
        .has("spesialis")
        .has("subspesialis");

    Ok(())
}

/// Pasang ulang memperbarui baris yang sama; lepas menghapusnya dan bersifat idempoten.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_sdm_dokter_subspesialis_lepas(app: Application) -> laravel::Result<()> {
    let (subspesialis, pengguna) = pemetaan_siap(&app).await?;
    let dokter = app::modules::sdm_payroll::Dokter::query()
        .filter(app::modules::sdm_payroll::Dokter::kode.eq("D001"))
        .first()
        .await?
        .expect("dokter ada");
    let isi = json!({
        "dokter_id": dokter.id.to_string(),
        "subspesialis_id": subspesialis.id.to_string(),
        "utama": "1",
    });
    app.post("/datamaster/medis/subspesialis-mapping/pasang")
        .acting_as(&pengguna)
        .form(isi.clone())
        .await
        .assert_redirect();

    // Pasang ulang tanpa penanda memperbarui baris yang sama, bukan menduplikasi.
    let mut ulang = isi.clone();
    ulang["utama"] = json!("0");
    app.post("/datamaster/medis/subspesialis-mapping/pasang")
        .acting_as(&pengguna)
        .form(ulang)
        .await
        .assert_redirect();
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM dokter_subspesialis")
        .scalar()
        .await?
        .expect("hitungan");
    let utama: bool = db::query!("SELECT utama FROM dokter_subspesialis")
        .scalar()
        .await?
        .expect("baris");
    assert_eq!((jumlah, utama), (1, false), "pasang ulang menurunkan penanda utama");

    app.delete("/datamaster/medis/subspesialis-mapping/lepas")
        .acting_as(&pengguna)
        .form(json!({
            "dokter_id": dokter.id.to_string(),
            "subspesialis_id": subspesialis.id.to_string(),
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Dokter berhasil dilepas dari subspesialis");
    let sisa: i64 = db::query!("SELECT COUNT(*) FROM dokter_subspesialis")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(sisa, 0);

    // Lepas berulang tanpa baris tetap berhasil (idempoten).
    app.delete("/datamaster/medis/subspesialis-mapping/lepas")
        .acting_as(&pengguna)
        .form(json!({
            "dokter_id": dokter.id.to_string(),
            "subspesialis_id": subspesialis.id.to_string(),
        }))
        .await
        .assert_redirect();

    Ok(())
}

/// Dokter, subspesialis, dan pengguna Admin untuk test pemetaan.
async fn pemetaan_siap(app: &Application) -> laravel::Result<(app::modules::master::Subspesialis, User)> {
    let (induk, _pegawai) = super::dukungan::siapkan("sdm-mapping@example.com").await?;
    let pengguna = super::dukungan::pengguna_peran("Admin", "sdm-mapping-admin@example.com").await?;
    let spesialis = create!(app::modules::master::Spesialis {
        nama: "Penyakit Dalam".to_owned(),
        kode: "PD".to_owned(),
    })
    .await?;
    let subspesialis = create!(app::modules::master::Subspesialis {
        nama: "Gastro".to_owned(),
        kode: "GAS".to_owned(),
        kode_rujukan: "GAS".to_owned(),
        id_spesialis: spesialis.id,
    })
    .await?;
    app.post("/sdm/dokter")
        .acting_as(&pengguna)
        .form(form_dokter("Dr. Budi", "D001", &induk))
        .await
        .assert_redirect();

    Ok((subspesialis, pengguna))
}

/// Dokter atau subspesialis yang tidak ada ditolak dengan pesan (lama `withErrors`).
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_dokter_subspesialis_tak_ada(app: Application) -> laravel::Result<()> {
    let _ = super::dukungan::siapkan_tanpa_induk("sdm-mapping-salah@example.com").await?;
    let admin = super::dukungan::pengguna_peran("Admin", "sdm-mapping-admin@example.com").await?;

    app.post("/datamaster/medis/subspesialis-mapping/pasang")
        .acting_as(&admin)
        .from("/datamaster/medis/subspesialis-mapping")
        .form(json!({ "dokter_id": "99999", "subspesialis_id": "1" }))
        .await
        .assert_redirect_back_with_errors(&["dokter_id"]);

    app.post("/datamaster/medis/subspesialis-mapping/pasang")
        .acting_as(&admin)
        .from("/datamaster/medis/subspesialis-mapping")
        .form(json!({ "dokter_id": "1", "subspesialis_id": "99999" }))
        .await
        .assert_redirect_back_with_errors(&["subspesialis_id"]);

    Ok(())
}

/// Peran tanpa izin data medis ditolak 403.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_dokter_subspesialis_tanpa_izin(app: Application) -> laravel::Result<()> {
    let _ = super::dukungan::siapkan_tanpa_induk("sdm-mapping-izin@example.com").await?;
    let kasir = super::dukungan::pengguna_peran("Kasir", "sdm-kasir-mapping@example.com").await?;

    app.get("/datamaster/medis/subspesialis-mapping")
        .acting_as(&kasir)
        .await
        .assert_forbidden();
    app.post("/datamaster/medis/subspesialis-mapping/pasang")
        .acting_as(&kasir)
        .form(json!({ "dokter_id": "1", "subspesialis_id": "1" }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Memasang dan melepas berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn peringatan_sdm_dokter_subspesialis_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _ = super::dukungan::siapkan_tanpa_induk("sdm-hening-mapping@example.com").await?;
    let admin = super::dukungan::pengguna_peran("Admin", "sdm-hening-mapping-admin@example.com").await?;
    let spesialis = create!(app::modules::master::Spesialis {
        nama: "Anak".to_owned(),
        kode: "ANK".to_owned(),
    })
    .await?;
    let subspesialis = create!(app::modules::master::Subspesialis {
        nama: "Neonatus".to_owned(),
        kode: "NEO".to_owned(),
        kode_rujukan: "NEO".to_owned(),
        id_spesialis: spesialis.id,
    })
    .await?;
    let isi = json!({ "dokter_id": "1", "subspesialis_id": subspesialis.id.to_string() });

    for _ in 0..2 {
        app.post("/datamaster/medis/subspesialis-mapping/pasang")
            .acting_as(&admin)
            .form(isi.clone())
            .await
            .assert_redirect();
        app.delete("/datamaster/medis/subspesialis-mapping/lepas")
            .acting_as(&admin)
            .form(isi.clone())
            .await
            .assert_redirect();
    }
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM dokter_subspesialis")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0);

    Ok(())
}
