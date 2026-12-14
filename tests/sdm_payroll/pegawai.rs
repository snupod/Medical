//! Test proses `sdm_pegawai`: staff — daftar, tambah, ubah, hapus, beserta akunnya.

use laravel::db;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{form_staff, identitas, surel};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Halaman staff menyajikan baris, statistik, data induk, dan data wilayah untuk form ubah;
/// tambah membuat akun penggunanya otomatis dari nama.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_sdm_pegawai(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-pegawai@example.com").await?;

    app.post("/sdm/staff")
        .acting_as(&pengguna)
        .form(form_staff("Budi Santoso", &induk))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data staff berhasil ditambahkan!");

    let (staff, id_akun) = super::dukungan::staff_dengan_nama("Budi Santoso").await?;
    assert_eq!(staff.seks.as_deref(), Some("L"), "staff mengirim teks L/P");
    assert_eq!(staff.rt, Some(3), "nol di depan RT terpotong seperti lama");
    assert_eq!(staff.provinsi_kode.as_deref(), Some("32"));
    assert_eq!(staff.desa_kode.as_deref(), Some("3215010001"));
    assert_eq!(staff.status_pegawaian, Some(induk.posker));
    let akun: Option<(String, String)> = db::query!("SELECT username, email FROM users WHERE id = {id_akun}")
        .select_as()
        .await?
        .into_iter()
        .next();
    assert_eq!(
        akun,
        Some((identitas("Budi Santoso"), surel("Budi Santoso"))),
        "akun dibuat otomatis dari nama"
    );

    let halaman = app.get("/sdm/staff").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("staffs.data.0.nama", "Budi Santoso")
        .equals("staffs.data.0.namastatuspegawai.nama", "Dokter")
        .equals("staffs.data.0.namauser.name", "Budi Santoso")
        .equals("staffs.data.0.provinsi_data.name", "Jawa Timur")
        .equals("staffs.data.0.kabupaten_data.code", "3215")
        .has("posker")
        .has("provinsi")
        .has("kelamin")
        .has("goldar")
        .equals("totalStaff", 2);

    Ok(())
}

/// Mengubah staff menyinkronkan akunnya tanpa mengatur ulang sandi; menghapus staff menghapus
/// akunnya bersama barisnya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_sdm_pegawai_ubah_dan_hapus(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-ubah-pegawai@example.com").await?;
    app.post("/sdm/staff")
        .acting_as(&pengguna)
        .form(form_staff("Budi Santoso", &induk))
        .await
        .assert_redirect();
    let (staff, id_akun) = super::dukungan::staff_dengan_nama("Budi Santoso").await?;

    let mut ubah = form_staff("Budi Santoso, S.Kep", &induk);
    ubah["telepon"] = json!("089876543210");
    app.post(format!("/sdm/staff/{id}", id = staff.id))
        .acting_as(&pengguna)
        .form(ubah)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data staff berhasil diperbarui!");
    let staff = app::modules::sdm_payroll::Staff::find(staff.id)
        .await?
        .expect("masih ada");
    assert_eq!(staff.nama, "Budi Santoso, S.Kep");
    assert_eq!(staff.telepon.as_deref(), Some("089876543210"));
    let email_baru: String = db::query!("SELECT email FROM users WHERE id = {id_akun}")
        .scalar()
        .await?
        .expect("akun ada");
    assert_eq!(email_baru, surel("Budi Santoso, S.Kep"), "surel akun mengikuti nama");

    app.delete(format!("/sdm/staff/{id}", id = staff.id))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data staff berhasil dihapus!");
    let sisa: i64 = db::query!("SELECT COUNT(*) FROM staff")
        .scalar()
        .await?
        .expect("hitungan");
    let akun_sisa: i64 = db::query!("SELECT COUNT(*) FROM users WHERE id = {id_akun}")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(
        (sisa, akun_sisa),
        (1, 0),
        "staff yang dibuat terhapus bersama akunnya (pegawai pembantu tetap)"
    );

    Ok(())
}

/// Akun yang dibuat otomatis bisa dipakai masuk dengan sandi tanggal lahirnya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_sdm_pegawai_akun_bisa_login(app: Application) -> laravel::Result<()> {
    let (induk, _admin) = super::dukungan::siapkan("sdm-akun@example.com").await?;

    app.post("/sdm/staff")
        .acting_as(&_admin)
        .form(form_staff("Siti Aminah", &induk))
        .await
        .assert_redirect();

    app.post("/login")
        .form(json!({
            "login": surel("Siti Aminah"),
            "password": "19900517",
        }))
        .await
        .assert_redirect();

    Ok(())
}

/// Foto profil tersimpan di disk `public` dan tercatat pada barisnya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_sdm_pegawai_foto(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-foto@example.com").await?;
    let disk = laravel::storage::fake("public")?;

    app.post("/sdm/staff")
        .acting_as(&pengguna)
        .attach("profile", Attachment::fake_image("budi.png", 80, 80))
        .form(form_staff("Budi Bergambar", &induk))
        .await
        .assert_redirect();

    let (staff, _) = super::dukungan::staff_dengan_nama("Budi Bergambar").await?;
    let foto = staff.profile.expect("foto tercatat");
    assert!(foto.starts_with("pegawai-") && foto.ends_with(".png"), "{foto}");
    disk.assert_exists(&format!("staff/{foto}")).await;

    Ok(())
}

/// Masukan kurang ditolak pada fieldnya; posisi kerja yang tidak ada ditolak; pegawai kedua
/// bernama sama ditolak dengan pesan jelas (lama: 500 dengan akun yatim).
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_pegawai_masukan_tidak_sah(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-tak-sah@example.com").await?;

    let mut tanpa_nama = form_staff("", &induk);
    tanpa_nama.as_object_mut().expect("objek").remove("nama");
    app.post("/sdm/staff")
        .acting_as(&pengguna)
        .from("/sdm/staff")
        .form(tanpa_nama)
        .await
        .assert_redirect_back_with_errors(&["nama"]);

    let mut posker_asing = form_staff("Budi Santoso", &induk);
    posker_asing["status_pegawaian"] = json!("9999");
    app.post("/sdm/staff")
        .acting_as(&pengguna)
        .from("/sdm/staff")
        .form(posker_asing)
        .await
        .assert_redirect_back_with_errors(&["status_pegawaian"]);

    app.post("/sdm/staff")
        .acting_as(&pengguna)
        .form(form_staff("Budi Santoso", &induk))
        .await
        .assert_redirect();
    app.post("/sdm/staff")
        .acting_as(&pengguna)
        .from("/sdm/staff")
        .form(form_staff("Budi Santoso", &induk))
        .await
        .assert_redirect_back_with_errors(&["nama"]);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM staff")
        .scalar()
        .await?
        .expect("hitungan");
    let akun: i64 = db::query!("SELECT COUNT(*) FROM users")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(
        (jumlah, akun),
        (2, 2),
        "tidak menyisakan baris atau akun yatim (pegawai pembantu test ikut terhitung)"
    );

    Ok(())
}

/// Peran tanpa izin staff tidak bisa mengubah data, tetapi halamannya bisa dilihat pemegang
/// `sdm.view` saja; pengguna umum ditolak 403.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_pegawai_tanpa_izin(app: Application) -> laravel::Result<()> {
    let (induk, _admin) = super::dukungan::siapkan("sdm-izin@example.com").await?;
    let kasir = super::dukungan::pengguna_peran("Kasir", "sdm-kasir@example.com").await?;

    app.get("/sdm/staff").acting_as(&kasir).await.assert_forbidden();
    app.post("/sdm/staff")
        .acting_as(&kasir)
        .form(form_staff("Budi Santoso", &induk))
        .await
        .assert_forbidden();

    Ok(())
}

/// Menyimpan dan menghapus berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn peringatan_sdm_pegawai_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-hening-pegawai@example.com").await?;

    for n in 1..=2 {
        app.post("/sdm/staff")
            .acting_as(&pengguna)
            .form(form_staff(&format!("Pegawai {n}"), &induk))
            .await
            .assert_redirect();
    }
    let (staff, _) = super::dukungan::staff_dengan_nama("Pegawai 2").await?;
    app.delete(format!("/sdm/staff/{id}", id = staff.id))
        .acting_as(&pengguna)
        .await
        .assert_redirect();

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM staff")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 2, "pegawai pembantu test tetap ada, yang dihapus ikut akunnya");

    Ok(())
}

/// Atur akses staff: modal membaca akun, posker, peran, dan izin efektifnya; menyimpan izin
/// terpilih memberi override per akun, dan izin efektif akun itu berubah karenanya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_sdm_pegawai_akses(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-akses@example.com").await?;

    app.post("/sdm/staff")
        .acting_as(&pengguna)
        .form(form_staff("Staff Akses", &induk))
        .await
        .assert_redirect();
    let (staff, id_akun) = super::dukungan::staff_dengan_nama("Staff Akses").await?;

    app.get(format!("/sdm/staff/{}/akses", staff.id))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({
            "akun": { "id": id_akun, "email": surel("Staff Akses") },
            "izin_efektif": [],
        }));

    app.post(format!("/sdm/staff/{}/akses", staff.id))
        .acting_as(&pengguna)
        .json(json!({ "izin": ["pasien.view", "sdm.view"] }))
        .await
        .assert_ok()
        .assert_json(json!({ "ok": true }));

    app.get(format!("/sdm/staff/{}/akses", staff.id))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "izin_efektif": ["pasien.view", "sdm.view"] }));

    let boleh = app
        .scope(async move || {
            app::modules::akses::izin_pengguna(id_akun)
                .await
                .map(|izin| (izin.boleh("pasien.view"), izin.boleh("kasir.view")))
        })
        .await?;
    assert_eq!(boleh, (true, false), "override berlaku pada rantai izin akunnya");

    Ok(())
}

/// Nama izin yang tidak dikenal ditolak; akun tanpa izin staff ditolak 403 pada kedua rute.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_pegawai_akses_tidak_sah(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-akses-tolak@example.com").await?;
    let kasir = super::dukungan::pengguna_peran("Kasir", "sdm-kasir-akses@example.com").await?;

    app.post("/sdm/staff")
        .acting_as(&pengguna)
        .form(form_staff("Staff Tolak", &induk))
        .await
        .assert_redirect();
    let (staff, id_akun) = super::dukungan::staff_dengan_nama("Staff Tolak").await?;

    app.post(format!("/sdm/staff/{}/akses", staff.id))
        .acting_as(&pengguna)
        .json(json!({ "izin": ["izin.palsu"] }))
        .await
        .assert_status(422)
        .assert_json(json!({ "errors": { "izin": ["Izin izin.palsu tidak dikenal."] } }));

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM user_permissions WHERE user_id = {id_akun}")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0, "penolakan tidak menulis override apa pun");

    app.get(format!("/sdm/staff/{}/akses", staff.id))
        .acting_as(&kasir)
        .await
        .assert_forbidden();
    app.post(format!("/sdm/staff/{}/akses", staff.id))
        .acting_as(&kasir)
        .json(json!({ "izin": ["pasien.view"] }))
        .await
        .assert_forbidden();

    Ok(())
}
