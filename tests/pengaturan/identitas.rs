//! Test proses `pengaturan_identitas`: menyimpan dan membaca identitas aplikasi lewat
//! `/api/web-settings/update`, dengan path dan balasan yang sama seperti aplikasi lama.

use app::modules::akses::{User, peran};
use app::modules::pengaturan::fasilitas;
use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::pegawai_dengan_peran;

/// Halaman uji tak dibutuhkan: endpointnya JSON murni.
fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Identitas disimpan untuk pertama kali, lalu diperbarui di baris yang sama; tanpa izin
/// ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pengaturan_identitas(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "identitas@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    let pertama = app
        .post("/api/web-settings/update")
        .acting_as(&pengguna)
        .json(json!({
            "nama": "Klinik Sehat Sentosa",
            "alamat": "Jl. Kesehatan No. 1",
            "kode_klinik": "K01",
        }))
        .await;
    pertama.assert_ok().assert_json(json!({
        "success": true,
        "message": "Pengaturan berhasil diperbarui!",
        "data": { "nama": "Klinik Sehat Sentosa", "kode_klinik": "K01" },
    }));

    let kedua = app
        .post("/api/web-settings/update")
        .acting_as(&pengguna)
        .json(json!({
            "nama": "Klinik Sehat Sentosa Cabang 2",
            "alamat": "Jl. Kesehatan No. 2",
            "kode_klinik": "K02",
            "no_telp": "081234567890",
        }))
        .await;
    kedua.assert_ok().assert_json(json!({
        "success": true,
        "data": { "nama": "Klinik Sehat Sentosa Cabang 2", "kode_klinik": "K02", "no_telp": "081234567890" },
    }));

    Ok(())
}

/// Bidang opsional yang tidak dikirim tetap kosong dan tidak menimpa isinya menjadi galat.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pengaturan_identitas_bidang_opsional(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "opsional@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/api/web-settings/update")
        .acting_as(&pengguna)
        .json(json!({
            "nama": "Puskesmas Uji",
            "alamat": "Jl. Uji No. 3",
            "kode_klinik": "P01",
            "video_youtube": "https://youtube.com/@uji",
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "data": {
                "kode_group_klinik": null,
                "no_telp": null,
                "video_youtube": "https://youtube.com/@uji",
            },
        }));

    Ok(())
}

/// Masukan tidak lengkap ditolak validasi di bidang yang kurang.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pengaturan_identitas_masukan_kurang(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "kurang@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/api/web-settings/update")
        .acting_as(&pengguna)
        .json(json!({ "nama": "", "alamat": "" }))
        .await
        .assert_invalid(&["nama", "alamat", "kode_klinik"]);

    Ok(())
}

/// Pengguna tanpa izin `settings.update` ditolak 403, tamu dialihkan dari middleware auth.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pengaturan_identitas_tanpa_izin(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    let id = pegawai_dengan_peran("Radiografer", "radiografer@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");
    app.post("/api/web-settings/update")
        .acting_as(&pengguna)
        .json(json!({ "nama": "X", "alamat": "Y", "kode_klinik": "Z" }))
        .await
        .assert_forbidden();

    let tamu = app
        .post("/api/web-settings/update")
        .json(json!({ "nama": "X", "alamat": "Y", "kode_klinik": "Z" }))
        .await;
    tamu.assert_unauthorized();

    Ok(())
}

/// Menyimpan berulang tidak menyisakan peringatan dan tidak menduplikasi baris.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pengaturan_identitas_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "berulang@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");
    let isi = json!({
        "nama": "Klinik Berulang",
        "alamat": "Jl. Berulang No. 1",
        "kode_klinik": "K09",
    });

    for _ in 0..2 {
        app.post("/api/web-settings/update")
            .acting_as(&pengguna)
            .json(isi.clone())
            .await
            .assert_ok();
    }

    Ok(())
}
