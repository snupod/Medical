//! Test proses `pengaturan_kredensial`: membaca dan menyimpan kredensial BPJS dan Satu Sehat
//! lewat `/api/web-settings/{show,set-bpjs,set-satusehat}`.

use app::modules::akses::{User, peran};
use app::modules::pengaturan::fasilitas;
use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::pegawai_dengan_peran;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Kredensial kosong saat belum diisi; setelah disimpan, `show` membawanya kembali.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pengaturan_kredensial(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "kredensial@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.get("/api/web-settings/show")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "data": { "set_bpjs": null, "set_sehat": null, "external_databases": [] },
        }));

    app.post("/api/web-settings/set-bpjs")
        .acting_as(&pengguna)
        .json(json!({
            "CONSID": "consid-123",
            "USERNAME": "pengguna-bpjs",
            "PASSWORD": "sandi-bpjs",
            "SECRET_KEY": "rahasia-1",
            "USER_KEY": "kunci-1",
            "KPFK": "kpfk-1",
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "message": "Setting BPJS berhasil diperbarui.",
        }));

    app.post("/api/web-settings/set-satusehat")
        .acting_as(&pengguna)
        .json(json!({ "org_id": "org-1", "client_id": "klien-1", "client_secret": "rahasia-2" }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Setting Satu Sehat berhasil diperbarui." }));

    app.get("/api/web-settings/show")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({
            "data": {
                "set_bpjs": { "CONSID": "consid-123", "SECRET_KEY": "rahasia-1" },
                "set_sehat": { "org_id": "org-1", "client_secret": "rahasia-2" },
            },
        }));

    Ok(())
}

/// Menyimpan ulang memperbarui baris yang sama, bukan menambah baris kedua.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pengaturan_kredensial_dijalankan_ulang(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "kredensial-ulang@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");
    let mut isi = json!({
        "CONSID": "consid-awal",
        "USERNAME": "pengguna-awal",
        "PASSWORD": "sandi-awal",
        "SECRET_KEY": "rahasia-awal",
        "USER_KEY": "kunci-awal",
        "KPFK": "kpfk-awal",
    });

    for _ in 0..2 {
        app.post("/api/web-settings/set-bpjs")
            .acting_as(&pengguna)
            .json(isi.clone())
            .await
            .assert_ok();
        isi["USERNAME"] = json!("pengguna-baru");
    }

    let jumlah: i64 = laravel::db::query!("SELECT COUNT(*) FROM set_bpjs")
        .scalar()
        .await?
        .expect("hitungan selalu ada");
    assert_eq!(jumlah, 1, "satu baris kredensial BPJS");

    let username: String = laravel::db::query!("SELECT username FROM set_bpjs")
        .scalar()
        .await?
        .expect("baris ada");
    assert_eq!(username, "pengguna-baru");
    Ok(())
}

/// Field wajib yang kosong ditolak validasi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pengaturan_kredensial_masukan_kurang(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "kredensial-kurang@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/api/web-settings/set-bpjs")
        .acting_as(&pengguna)
        .json(json!({ "CONSID": "consid-1" }))
        .await
        .assert_invalid(&["KPFK", "USERNAME", "PASSWORD", "SECRET_KEY", "USER_KEY"]);

    Ok(())
}

/// Pengguna tanpa izin `settings.update` ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pengaturan_kredensial_tanpa_izin(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Radiografer", "kredensial-tolak@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/api/web-settings/set-satusehat")
        .acting_as(&pengguna)
        .json(json!({ "org_id": "o", "client_id": "c", "client_secret": "s" }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Membaca kredensial berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pengaturan_kredensial_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "kredensial-baca@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    for _ in 0..2 {
        app.get("/api/web-settings/show")
            .acting_as(&pengguna)
            .await
            .assert_ok()
            .assert_json(json!({ "success": true }));
    }

    Ok(())
}
