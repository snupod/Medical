//! Test proses `program_kesehatan_kia`: register ibu dan kunjungan ANC/PNC/bayi/balita.

use app::modules::program_kesehatan::{KiaKunjungan, KiaRegister};
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{pasien, siapkan};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Register ibu tersalin dari master pasien; kunjungan pada register dicatat.
#[laravel::test(app = aplikasi_uji)]
async fn alur_program_kesehatan_kia(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-kia@example.com").await?;
    let pasien_id = pasien("Ibu Kia").await?.to_string();
    app.post("/prog/kia")
        .acting_as(&pengguna)
        .from("/prog/kia")
        .form(json!({ "pasien_id": pasien_id, "hpht": "2026-10-01", "hpl": "2027-07-08", "risiko": "tinggi" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Ibu berhasil didaftarkan ke KIA.");
    let register = KiaRegister::query().first().await?.expect("register ada");
    assert_eq!(register.nama_ibu, "Ibu Kia", "snapshot dari master pasien");
    assert_eq!(register.risiko, "tinggi");

    app.get("/prog/kia")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();

    app.post(format!("/prog/kia/{}/kunjungan", register.id))
        .acting_as(&pengguna)
        .from("/prog/kia")
        .form(json!({ "tanggal": "2026-12-09", "jenis": "ANC", "bb": "62", "tensi": "120/80", "djj": "140" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Kunjungan KIA berhasil dicatat.");
    let kunjungan = KiaKunjungan::query().first().await?.expect("kunjungan ada");
    assert_eq!(kunjungan.jenis, "ANC");
    Ok(())
}

/// Kunjungan balita pada register baru tercatat pada register yang sama.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_program_kesehatan_kia_kunjungan_balita(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-kia-sukses@example.com").await?;
    let pasien_id = pasien("Ibu Sukses").await?.to_string();
    app.post("/prog/kia")
        .acting_as(&pengguna)
        .from("/prog/kia")
        .form(json!({ "pasien_id": pasien_id, "hpht": "2026-01-01", "risiko": "rendah" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Ibu berhasil didaftarkan ke KIA.");
    let register = KiaRegister::query()
        .filter(KiaRegister::nama_ibu.eq("Ibu Sukses"))
        .first()
        .await?
        .expect("register ada");

    app.post(format!("/prog/kia/{}/kunjungan", register.id))
        .acting_as(&pengguna)
        .from("/prog/kia")
        .form(json!({ "tanggal": "2026-12-10", "jenis": "balita", "bb": "9" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Kunjungan KIA berhasil dicatat.");
    let kunjungan = KiaKunjungan::query()
        .filter(KiaKunjungan::register_id.eq(register.id))
        .first()
        .await?
        .expect("kunjungan ada");
    assert_eq!(kunjungan.jenis, "balita");
    Ok(())
}

/// Register berstatus selesai menolak kunjungan baru.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_program_kesehatan_kia_register_selesai(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-kia-selesai@example.com").await?;
    let pasien_id = pasien("Ibu Selesai").await?;
    let mut form = json!({ "hpht": "2026-10-01", "status": "selesai" });
    form["pasien_id"] = pasien_id.to_string().into();
    app.post("/prog/kia")
        .acting_as(&pengguna)
        .from("/prog/kia")
        .form(form)
        .await
        .assert_redirect();
    let id = KiaRegister::query().first().await?.expect("register ada").id;
    app.post(format!("/prog/kia/{id}/kunjungan"))
        .acting_as(&pengguna)
        .from("/prog/kia")
        .form(json!({ "tanggal": "2026-12-09", "jenis": "PNC" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Kunjungan ditolak: register KIA sudah selesai.");
    assert!(KiaKunjungan::query().first().await?.is_none());
    Ok(())
}

/// Jenis kunjungan di luar daftar ditolak; register tanpa pasien ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_program_kesehatan_kia_masukan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-kia-gagal@example.com").await?;
    app.post("/prog/kia")
        .acting_as(&pengguna)
        .from("/prog/kia")
        .form(json!({ "nama_ibu": "Tanpa Pasien" }))
        .await
        .assert_redirect_back_with_errors(&["pasien_id"]);
    let pasien_id = pasien("Ibu Jenis").await?.to_string();
    app.post("/prog/kia")
        .acting_as(&pengguna)
        .from("/prog/kia")
        .form(json!({ "pasien_id": pasien_id }))
        .await
        .assert_redirect();
    let id = KiaRegister::query().first().await?.expect("register ada").id;
    app.post(format!("/prog/kia/{id}/kunjungan"))
        .acting_as(&pengguna)
        .from("/prog/kia")
        .form(json!({ "tanggal": "2026-12-09", "jenis": "USG" }))
        .await
        .assert_redirect_back_with_errors(&["jenis"]);
    Ok(())
}

/// Tanpa izin `kia.create` ditolak 403; tanpa peringatan pada alur yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_program_kesehatan_kia_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("prog-kia-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "prog-kia-perawat@example.com").await?;
    app.post("/prog/kia")
        .acting_as(&perawat)
        .form(json!({ "pasien_id": "1" }))
        .await
        .assert_forbidden();

    let pengguna = siapkan("prog-kia-hening@example.com").await?;
    let pasien_id = pasien("Ibu Hening").await?.to_string();
    app.post("/prog/kia")
        .acting_as(&pengguna)
        .from("/prog/kia")
        .form(json!({ "pasien_id": pasien_id }))
        .await
        .assert_redirect();
    assert_eq!(KiaRegister::query().count().await?, 1);
    Ok(())
}
