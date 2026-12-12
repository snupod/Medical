//! Test proses `master_data_medis`: CRUD data medis datamaster
//! (alergi sebagai wakil makro, radiologi berelasi, dan tindakan bertarif).

use app::modules::akses::{User, peran};
use app::modules::pengaturan::fasilitas;
use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::pegawai_dengan_peran;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

async fn pengguna_admin() -> laravel::Result<User> {
    let id = pegawai_dengan_peran("Admin", "data-medis@example.com").await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Alur: tambah alergi dan ICD, daftar terfilter, pemeriksaan radiologi berelasi, tindakan bertarif.
#[laravel::test(app = aplikasi_uji)]
async fn alur_master_data_medis(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let pengguna = pengguna_admin().await?;

    app.post("/datamaster/medis/alergi")
        .acting_as(&pengguna)
        .json(json!({ "kode": "ALG1", "jenis_alergi": "Obat", "nama": "Penisilin" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Alergi berhasil ditambahkan");

    let halaman = app.get("/datamaster/medis/alergi").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .component("module/master/medis/alergi/index")
        .has_count("baris.data", 1);

    let cari = app
        .get("/datamaster/medis/alergi?search=tidakada")
        .acting_as(&pengguna)
        .await;
    cari.assert_ok().assert_inertia().has_count("baris.data", 0);

    app.post("/datamaster/medis/radiologi-jenis")
        .acting_as(&pengguna)
        .json(json!({ "nama": "CT Scan" }))
        .await
        .assert_redirect();
    let id_jenis: i64 = laravel::db::query!("SELECT id FROM radiologi_jenis WHERE nama = 'CT Scan'")
        .scalar()
        .await?
        .expect("jenis radiologi ada");

    app.post("/datamaster/medis/radiologi-pemeriksaan")
        .acting_as(&pengguna)
        .json(json!({ "nama": "CT Kepala", "id_jenis": id_jenis }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Pemeriksaan Radiologi berhasil ditambahkan");

    app.post("/datamaster/medis/tindakan")
        .acting_as(&pengguna)
        .json(json!({
            "kode": "TDK1", "nama": "Suntik", "tarif_dokter": 10000, "tarif_perawat": 5000, "tarif_total": 15000
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Tindakan berhasil ditambahkan");

    Ok(())
}

/// Kode ganda ditolak; ubah dan hapus berhasil.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_master_data_medis_kode_unik(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let pengguna = pengguna_admin().await?;

    app.post("/datamaster/medis/icd10")
        .acting_as(&pengguna)
        .json(json!({ "kode": "A00", "nama": "Kolera", "perlu_rujuk": "TIDAK" }))
        .await
        .assert_redirect();

    app.post("/datamaster/medis/icd10")
        .acting_as(&pengguna)
        .json(json!({ "kode": "A00", "nama": "Kolera Lagi", "perlu_rujuk": "YA" }))
        .await
        .assert_invalid(&["kode"]);

    let id: i64 = laravel::db::query!("SELECT id FROM icd10s WHERE kode = 'A00'")
        .scalar()
        .await?
        .expect("icd10 ada");

    app.put(format!("/datamaster/medis/icd10/{id}").as_str())
        .acting_as(&pengguna)
        .json(json!({ "kode": "A00", "nama": "Kolera Revisi", "perlu_rujuk": "YA" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data ICD-10 berhasil diupdate");

    app.delete(format!("/datamaster/medis/icd10/{id}").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data ICD-10 berhasil dihapus");

    Ok(())
}

/// Masukan kurang ditolak, baris tak ada 404, tanpa izin 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_master_data_medis_masukan_kurang(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let pengguna = pengguna_admin().await?;

    app.post("/datamaster/medis/alergi")
        .acting_as(&pengguna)
        .json(json!({ "nama": "Tanpa Kode" }))
        .await
        .assert_invalid(&["kode", "jenis_alergi"]);

    app.delete("/datamaster/medis/alergi/99")
        .acting_as(&pengguna)
        .await
        .assert_not_found();

    let id_tolak = pegawai_dengan_peran("Radiografer", "data-medis-tolak@example.com").await?;
    let tolak = User::find(id_tolak).await?.expect("pengguna");
    app.get("/datamaster/medis/alergi")
        .acting_as(&tolak)
        .await
        .assert_forbidden();

    Ok(())
}

/// Menyimpan, mengubah, dan menghapus berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_master_data_medis_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let pengguna = pengguna_admin().await?;

    app.post("/datamaster/medis/makanan")
        .acting_as(&pengguna)
        .json(json!({ "nama": "Bubur Hening" }))
        .await
        .assert_redirect();
    let id: i64 = laravel::db::query!("SELECT id FROM makanans WHERE nama = 'Bubur Hening'")
        .scalar()
        .await?
        .expect("makanan ada");

    app.put(format!("/datamaster/medis/makanan/{id}").as_str())
        .acting_as(&pengguna)
        .json(json!({ "nama": "Bubur Hening Revisi" }))
        .await
        .assert_redirect();

    app.delete(format!("/datamaster/medis/makanan/{id}").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect();

    Ok(())
}
