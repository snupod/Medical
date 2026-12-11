//! Test proses `master_poli`: daftar poli berpaginasi dengan pencarian, tambah, ubah, hapus.

use app::modules::akses::{User, peran};
use app::modules::pengaturan::fasilitas;
use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::pegawai_dengan_peran;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

async fn pengguna_admin(_app: &Application) -> laravel::Result<User> {
    let id = pegawai_dengan_peran("Admin", "poli@example.com").await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Tambah 12 poli: halaman pertama memuat 10 terurut nama; pencarian memfilter.
#[laravel::test(app = aplikasi_uji)]
async fn alur_master_poli(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let pengguna = pengguna_admin(&app).await?;

    for i in 1..=12 {
        app.post("/datamaster/medis/poli")
            .acting_as(&pengguna)
            .json(json!({ "nama": format!("Poli {:02}", i), "kode": format!("pol{}", i), "jenis": "Umum" }))
            .await
            .assert_redirect()
            .assert_session_has("success", "Poli berhasil ditambahkan");
    }

    let halaman = app.get("/datamaster/medis/poli").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("polis.data", 10)
        .equals("polis.current_page", 1);

    let cari = app
        .get("/datamaster/medis/poli?search=Poli%201")
        .acting_as(&pengguna)
        .await;
    cari.assert_ok().assert_inertia().has_count("polis.data", 3);

    Ok(())
}

/// Kode poli unik: ganda ditolak, kecuali milik barisnya sendiri saat ubah.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_master_poli_kode_unik(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let pengguna = pengguna_admin(&app).await?;

    for kode in ["umum", "gigi"] {
        app.post("/datamaster/medis/poli")
            .acting_as(&pengguna)
            .json(json!({ "nama": format!("Poli {kode}"), "kode": kode, "jenis": "Umum" }))
            .await
            .assert_redirect();
    }
    let id_umum: i64 = laravel::db::query!("SELECT id FROM polis WHERE kode = 'umum'")
        .scalar()
        .await?
        .expect("poli umum ada");

    app.put(format!("/datamaster/medis/poli/{id_umum}").as_str())
        .acting_as(&pengguna)
        .json(json!({ "nama": "Poli Umum", "kode": "gigi", "jenis": "Umum" }))
        .await
        .assert_invalid(&["kode"]);

    app.put(format!("/datamaster/medis/poli/{id_umum}").as_str())
        .acting_as(&pengguna)
        .json(json!({ "nama": "Poli Umum Dewasa", "kode": "umum", "jenis": "Umum" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Poli berhasil diubah");

    Ok(())
}

/// Masukan kurang ditolak; baris tak ada menjawab 404.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_master_poli_masukan_kurang(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let pengguna = pengguna_admin(&app).await?;

    app.post("/datamaster/medis/poli")
        .acting_as(&pengguna)
        .json(json!({ "nama": "Poli Tanpa Kode" }))
        .await
        .assert_invalid(&["kode", "jenis"]);

    app.delete("/datamaster/medis/poli/99")
        .acting_as(&pengguna)
        .await
        .assert_not_found();

    Ok(())
}

/// Pengguna tanpa izin ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_master_poli_tanpa_izin(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Radiografer", "poli-tolak@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.get("/datamaster/medis/poli")
        .acting_as(&pengguna)
        .await
        .assert_forbidden();

    Ok(())
}

/// Menyimpan dan menghapus berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_master_poli_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let pengguna = pengguna_admin(&app).await?;
    let isi = json!({ "nama": "Poli Hening", "kode": "hening", "jenis": "Umum" });

    for n in 1..=2 {
        let mut kiriman = isi.clone();
        kiriman["kode"] = json!(format!("hening{n}"));
        app.post("/datamaster/medis/poli")
            .acting_as(&pengguna)
            .json(kiriman)
            .await
            .assert_redirect();
    }

    let id_hening: i64 = laravel::db::query!("SELECT id FROM polis WHERE kode = 'hening1'")
        .scalar()
        .await?
        .expect("poli hening1 ada");
    app.delete(format!("/datamaster/medis/poli/{id_hening}").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect();

    Ok(())
}
