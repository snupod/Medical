//! Test proses `sdm_perawat`: daftar, tambah, ubah, hapus, dan verifikasi perawat.

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{form_staff, identitas, surel};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Halaman perawat, tambah (akun otomatis dan tautannya, yang dulu tidak pernah tersimpan),
/// verifikasi dengan pendidikan dan pelatihan, ubah, dan hapus.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_sdm_perawat(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-perawat@example.com").await?;

    let mut isi = form_staff("Nurse Ika", &induk);
    isi["status_pegawaian"] = json!(induk.posker_perawat.to_string());
    app.post("/sdm/perawat")
        .acting_as(&pengguna)
        .form(isi)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data perawat berhasil ditambahkan!");

    let perawat = app::modules::sdm_payroll::Perawat::query()
        .filter(app::modules::sdm_payroll::Perawat::nama.eq("Nurse Ika"))
        .first()
        .await?
        .expect("perawat ada");
    assert_eq!(perawat.verifikasi, Some(1));
    let id_akun = perawat.user_id.expect("tautan akun tersimpan");
    let akun: String = db::query!("SELECT username FROM users WHERE id = {id_akun}")
        .scalar()
        .await?
        .expect("akun");
    assert_eq!(akun, identitas("Nurse Ika"));

    app.post("/sdm/perawat/verifikasi")
        .acting_as(&pengguna)
        .form(json!({
            "perawat_id": perawat.id.to_string(),
            "pendidikans[0][jenjang]": "D3 Keperawatan",
            "pendidikans[0][institusi]": "Poltekkes",
            "pendidikans[0][tahun_lulus]": "2018",
            "pelatihans[0][nama_pelatihan]": "PPA",
            "pelatihans[0][penyelenggara]": "PPNI",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data verifikasi perawat berhasil disimpan.");

    let perawat = app::modules::sdm_payroll::Perawat::find(perawat.id)
        .await?
        .expect("masih ada");
    assert_eq!(perawat.verifikasi, Some(2));
    let pendidikan: i64 = db::query!("SELECT COUNT(*) FROM perawat_pendidikans")
        .scalar()
        .await?
        .expect("hitungan");
    let pelatihan: i64 = db::query!("SELECT COUNT(*) FROM perawat_pelatihans")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!((pendidikan, pelatihan), (1, 1));

    let halaman = app.get("/sdm/perawat").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("perawats.data.0.nama", "Nurse Ika")
        .equals("perawats.data.0.namastatuspegawai.nama", "Perawat")
        .equals("perawats.data.0.verifikasi", 2)
        .equals("totalPerawat", 1)
        .equals("perawatVerifikasi", 1)
        .equals("perawatBelumVerifikasi", 0);

    Ok(())
}

/// Mengubah perawat menyinkronkan akunnya tanpa mengatur ulang sandi; menghapus perawat menghapus
/// akunnya bersama barisnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_sdm_perawat_ubah_dan_hapus(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-perawat-ubah@example.com").await?;
    let mut isi = form_staff("Nurse Ika", &induk);
    isi["status_pegawaian"] = json!(induk.posker_perawat.to_string());
    app.post("/sdm/perawat")
        .acting_as(&pengguna)
        .form(isi)
        .await
        .assert_redirect();
    let perawat = app::modules::sdm_payroll::Perawat::query()
        .filter(app::modules::sdm_payroll::Perawat::nama.eq("Nurse Ika"))
        .first()
        .await?
        .expect("perawat ada");
    let id_akun = perawat.user_id.expect("akun tertaut");

    let mut ubah = form_staff("Nurse Ika S.Kep", &induk);
    ubah["status_pegawaian"] = json!(induk.posker_perawat.to_string());
    app.post(format!("/sdm/perawat/{id}", id = perawat.id))
        .acting_as(&pengguna)
        .form(ubah)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data perawat berhasil diperbarui!");
    let email_baru: String = db::query!("SELECT email FROM users WHERE id = {id_akun}")
        .scalar()
        .await?
        .expect("akun");
    assert_eq!(email_baru, surel("Nurse Ika S.Kep"), "surel akun mengikuti nama");

    app.delete(format!("/sdm/perawat/{id}", id = perawat.id))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data perawat berhasil dihapus!");
    let sisa: i64 = db::query!("SELECT COUNT(*) FROM perawats")
        .scalar()
        .await?
        .expect("hitungan");
    let akun_sisa: i64 = db::query!("SELECT COUNT(*) FROM users WHERE id = {id_akun}")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!((sisa, akun_sisa), (0, 0), "perawat dan akunnya terhapus");

    Ok(())
}

/// Verifikasi yang ditolak: id yang tidak ada, dan nama pendidikan kosong pada itemnya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_perawat_verifikasi_tidak_sah(app: Application) -> laravel::Result<()> {
    let (_induk, pengguna) = super::dukungan::siapkan("sdm-perawat-verif@example.com").await?;

    app.post("/sdm/perawat/verifikasi")
        .acting_as(&pengguna)
        .from("/sdm/perawat")
        .form(json!({ "perawat_id": "99999" }))
        .await
        .assert_redirect_back_with_errors(&["perawat_id"]);

    app.post("/sdm/perawat/verifikasi")
        .acting_as(&pengguna)
        .from("/sdm/perawat")
        .form(json!({
            "perawat_id": "1",
            "pendidikans[0][jenjang]": "",
        }))
        .await
        .assert_redirect_back_with_errors(&["pendidikans.0.jenjang"]);

    Ok(())
}

/// Peran tanpa izin perawat ditolak 403.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_perawat_tanpa_izin(app: Application) -> laravel::Result<()> {
    let (induk, _admin) = super::dukungan::siapkan("sdm-perawat-izin@example.com").await?;
    let kasir = super::dukungan::pengguna_peran("Kasir", "sdm-kasir-perawat@example.com").await?;

    app.get("/sdm/perawat").acting_as(&kasir).await.assert_forbidden();
    app.post("/sdm/perawat")
        .acting_as(&kasir)
        .form(form_staff("Nurse Ika", &induk))
        .await
        .assert_forbidden();

    Ok(())
}

/// Menyimpan dan menghapus berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn peringatan_sdm_perawat_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-hening-perawat@example.com").await?;

    for n in 1..=2 {
        app.post("/sdm/perawat")
            .acting_as(&pengguna)
            .form(form_staff(&format!("Nurse {n}"), &induk))
            .await
            .assert_redirect();
    }
    let perawat = app::modules::sdm_payroll::Perawat::query()
        .filter(app::modules::sdm_payroll::Perawat::nama.eq("Nurse 2"))
        .first()
        .await?
        .expect("perawat ada");
    app.delete(format!("/sdm/perawat/{id}", id = perawat.id))
        .acting_as(&pengguna)
        .await
        .assert_redirect();

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM perawats")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1);

    Ok(())
}
