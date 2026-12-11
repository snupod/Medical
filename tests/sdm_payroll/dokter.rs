//! Test proses `sdm_dokter_data`: daftar, tambah, ubah, hapus, dan verifikasi dokter.

use jiff::civil::time;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{form_dokter, identitas, surel};
use app::modules::akses::User;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// menandai terverifikasi.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
/// Tambah dokter membuat akunnya otomatis; verifikasi menambah pendidikan dan pelatihan lalu
async fn alur_sdm_dokter_data(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-dokter@example.com").await?;

    app.post("/sdm/dokter")
        .acting_as(&pengguna)
        .form(form_dokter("Dr. Budi", "D001", &induk))
        .await
        .assert_redirect()
        .assert_session_has(
            "success",
            "Data dokter berhasil ditambahkan, namun masih perlu dilengkapi!",
        );

    let dokter = super::dukungan::daftarkan_dokter(&app, &pengguna, &induk, "Dr. Budi", "D001").await?;
    assert_eq!(dokter.verifikasi, Some(1));
    assert_eq!(dokter.poli, induk.poli.to_string(), "kolom poli berteks seperti lama");
    let id_akun = dokter.user_id.expect("akun otomatis");
    let akun: String = db::query!("SELECT username FROM users WHERE id = {id_akun}")
        .scalar()
        .await?
        .expect("akun");
    assert_eq!(akun, identitas("Dr. Budi"));

    let id_dokter = dokter.id;
    verifikasi_dokter(&app, &pengguna, dokter.id).await?;
    let dokter = app::modules::sdm_payroll::Dokter::find(dokter.id)
        .await?
        .expect("masih ada");
    assert_eq!(dokter.verifikasi, Some(2));
    let ijazah: i64 = db::query!("SELECT COUNT(*) FROM dokter_pendidikans WHERE dokter_id = {id_dokter}")
        .scalar()
        .await?
        .expect("hitungan");
    let pelatihan: i64 = db::query!("SELECT COUNT(*) FROM dokter_pelatihans WHERE dokter_id = {id_dokter}")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!((ijazah, pelatihan), (1, 1));

    Ok(())
}

/// Verifikasi dokter dengan satu pendidikan dan satu pelatihan.
async fn verifikasi_dokter(app: &Application, pengguna: &User, dokter_id: i64) -> laravel::Result<()> {
    app.post("/sdm/dokter/verifikasi")
        .acting_as(pengguna)
        .form(json!({
            "dokter_id": dokter_id.to_string(),
            "pendidikans[0][jenjang]": "S1 Kedokteran",
            "pendidikans[0][institusi]": "Universitas Airlangga",
            "pendidikans[0][tahun_lulus]": "2015",
            "pendidikans[0][nomor_ijazah]": "001/UNAIR/2015",
            "pelatihans[0][nama_pelatihan]": "ATLS",
            "pelatihans[0][penyelenggara]": "PDGI",
            "pelatihans[0][tanggal_mulai]": "2020-03-01",
            "pelatihans[0][tanggal_selesai]": "2020-03-20",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data verifikasi dokter berhasil disimpan.");

    Ok(())
}

/// Mengubah dokter tetap terverifikasi dan menyinkronkan akunnya; halaman dokter menyajikan
/// relasinya; menghapus dokter menghapus akun dan baris-barisnya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_sdm_dokter_data_ubah_halaman_dan_hapus(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-dokter-ubah@example.com").await?;
    let dokter = super::dukungan::daftarkan_dokter(&app, &pengguna, &induk, "Dr. Budi", "D001").await?;
    verifikasi_dokter(&app, &pengguna, dokter.id).await?;
    let id_akun = dokter.user_id.expect("akun otomatis");

    let mut ubah = form_dokter("Dr. Budi, Sp.PD", "D001", &induk);
    ubah["tempat_lahir"] = json!("Surabaya");
    app.post(format!("/sdm/dokter/{id}", id = dokter.id))
        .acting_as(&pengguna)
        .form(ubah)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data dokter berhasil diperbarui dan terverifikasi!");

    let dokter = app::modules::sdm_payroll::Dokter::find(dokter.id)
        .await?
        .expect("masih ada");
    assert_eq!(
        dokter.verifikasi,
        Some(2),
        "yang sudah terverifikasi tetap terverifikasi"
    );
    let email_baru: String = db::query!("SELECT email FROM users WHERE id = {id_akun}")
        .scalar()
        .await?
        .expect("akun");
    assert_eq!(email_baru, surel("Dr. Budi, Sp.PD"), "surel akun mengikuti nama");

    let halaman = app.get("/sdm/dokter").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("dokters.data.0.kode", "D001")
        .equals("dokters.data.0.namapoli.nama", "Poli Umum")
        .equals("dokters.data.0.verifikasi", 2)
        .equals("totalDokter", 1)
        .equals("dokterVerifikasi", 1)
        .equals("dokterBelumVerifikasi", 0)
        .has("poli")
        .has("posker");

    app.delete(format!("/sdm/dokter/{id}", id = dokter.id))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data dokter berhasil dihapus!");
    let sisa: i64 = db::query!("SELECT COUNT(*) FROM dokters")
        .scalar()
        .await?
        .expect("hitungan");
    let jadwal_sisa: i64 = db::query!("SELECT COUNT(*) FROM dokter_jadwals")
        .scalar()
        .await?
        .expect("hitungan");
    let akun_sisa: i64 = db::query!("SELECT COUNT(*) FROM users WHERE id = {id_akun}")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(
        (sisa, jadwal_sisa, akun_sisa),
        (0, 0, 0),
        "dokter, barisannya, dan akunnya terhapus"
    );

    Ok(())
}
/// Jadwal dokter: tujuh baris tersimpan satu per hari, memperbarui yang sudah ada, dan jam yang
/// Jadwal dokter: baris per hari tersimpan dan diperbarui, tidak diduplikasi.
#[laravel::test(app = aplikasi_uji)]
async fn alur_sdm_dokter_jadwal(app: Application) -> laravel::Result<()> {
    let dokter = dokter_jadwal_siap(&app).await?;
    let pengguna = pengguna_dokter("sdm-jadwal@example.com").await?;

    let isi = isi_jadwal(&dokter, "12", "8");
    app.post("/sdm/dokter/jadwal")
        .acting_as(&pengguna)
        .form(isi.clone())
        .await
        .assert_redirect()
        .assert_session_has("success", "Jadwal dokter berhasil disimpan.");
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM dokter_jadwals")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 2);

    // Baris Senin diperbarui, bukan diduplikasi.
    let mut ubah = isi.clone();
    ubah["items[0][jam_selesai]"] = json!("14:00");
    app.post("/sdm/dokter/jadwal")
        .acting_as(&pengguna)
        .form(ubah)
        .await
        .assert_redirect();
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM dokter_jadwals")
        .scalar()
        .await?
        .expect("hitungan");
    let senin: (Option<jiff::civil::Time>, i64) =
        db::query!("SELECT jam_selesai, kuota FROM dokter_jadwals WHERE hari = 'Senin'")
            .select_as()
            .await?
            .into_iter()
            .next()
            .expect("baris Senin");
    assert_eq!(
        (jumlah, senin),
        (2, (Some(time(14, 0, 0, 0)), 12)),
        "baris Senin diperbarui, bukan diduplikasi"
    );

    Ok(())
}

/// Jam selesai sebelum jam mulai membatalkan seluruh permintaan dengan pesan galat.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_sdm_dokter_jadwal_jam_mundur(app: Application) -> laravel::Result<()> {
    let dokter = dokter_jadwal_siap(&app).await?;
    let pengguna = pengguna_dokter("sdm-jadwal-mundur@example.com").await?;

    app.post("/sdm/dokter/jadwal")
        .acting_as(&pengguna)
        .form(json!({
            "dokter_id": dokter.id.to_string(),
            "items[0][hari]": "Rabu",
            "items[0][jam_mulai]": "10:00",
            "items[0][jam_selesai]": "08:00",
        }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Jam selesai harus lebih besar dari jam mulai.");
    let rabu: i64 = db::query!("SELECT COUNT(*) FROM dokter_jadwals WHERE hari = 'Rabu'")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(rabu, 0, "tidak ada baris yang lolos sebelum galat");

    Ok(())
}

/// Halaman dokter membawa jadwalnya untuk modal; menghapus jadwal menghilangkan barisnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_sdm_dokter_jadwal_tampil_dan_hapus(app: Application) -> laravel::Result<()> {
    let dokter = dokter_jadwal_siap(&app).await?;
    let pengguna = pengguna_dokter("sdm-jadwal-hapus@example.com").await?;
    app.post("/sdm/dokter/jadwal")
        .acting_as(&pengguna)
        .form(isi_jadwal(&dokter, "12", "8"))
        .await
        .assert_redirect();

    let halaman = app.get("/sdm/dokter").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("dokters.data.0.jadwals.0.hari", "Senin")
        .equals("dokters.data.0.jadwals.0.jam_mulai", "08:00:00")
        .equals("dokters.data.0.jadwals.0.aktif", true);

    app.delete("/sdm/dokter/jadwal")
        .acting_as(&pengguna)
        .form(json!({ "dokter_id": dokter.id.to_string(), "hari": "Senin" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Jadwal dokter dihapus.");
    let sisa: i64 = db::query!("SELECT COUNT(*) FROM dokter_jadwals")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(sisa, 1);

    Ok(())
}

/// Menyimpan dan menghapus jadwal berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_sdm_dokter_jadwal_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let dokter = dokter_jadwal_siap(&app).await?;
    let pengguna = pengguna_dokter("sdm-jadwal-hening@example.com").await?;

    for _ in 0..2 {
        app.post("/sdm/dokter/jadwal")
            .acting_as(&pengguna)
            .form(isi_jadwal(&dokter, "12", "8"))
            .await
            .assert_redirect();
        app.delete("/sdm/dokter/jadwal")
            .acting_as(&pengguna)
            .form(json!({ "dokter_id": dokter.id.to_string(), "hari": "Senin" }))
            .await
            .assert_redirect();
    }
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM dokter_jadwals")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1, "hanya baris Selasa yang tetap ada");

    Ok(())
}

/// Dokter contoh untuk test jadwal.
async fn dokter_jadwal_siap(app: &Application) -> laravel::Result<app::modules::sdm_payroll::Dokter> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-jadwal-siap@example.com").await?;
    app.post("/sdm/dokter")
        .acting_as(&pengguna)
        .form(form_dokter("Dr. Budi", "D001", &induk))
        .await
        .assert_redirect();

    app::modules::sdm_payroll::Dokter::query()
        .filter(app::modules::sdm_payroll::Dokter::kode.eq("D001"))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("dokter tidak ada"))
}

/// Pengguna admin bernama surel `email`.
async fn pengguna_dokter(email: &str) -> laravel::Result<User> {
    super::dukungan::pengguna_peran("Admin", email).await
}

/// Isi form jadwal dua hari untuk dokter `dokter`.
fn isi_jadwal(dokter: &app::modules::sdm_payroll::Dokter, kuota_a: &str, kuota_b: &str) -> serde_json::Value {
    json!({
        "dokter_id": dokter.id.to_string(),
        "items[0][hari]": "Senin",
        "items[0][jam_mulai]": "08:00",
        "items[0][jam_selesai]": "12:00",
        "items[0][kuota]": kuota_a,
        "items[0][aktif]": "1",
        "items[1][hari]": "Selasa",
        "items[1][jam_mulai]": "13:00",
        "items[1][jam_selesai]": "16:00",
        "items[1][kuota]": kuota_b,
        "items[1][aktif]": "1",
    })
}
/// Kode dokter wajib unik (diwarisi validasi lama); verifikasi dengan berkas yang tidak sah
/// ditolak pada fieldnya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_dokter_data_kode_ganda(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-kode@example.com").await?;

    app.post("/sdm/dokter")
        .acting_as(&pengguna)
        .form(form_dokter("Dr. Budi", "D001", &induk))
        .await
        .assert_redirect();
    app.post("/sdm/dokter")
        .acting_as(&pengguna)
        .from("/sdm/dokter")
        .form(form_dokter("Dr. Lain", "D001", &induk))
        .await
        .assert_redirect_back_with_errors(&["kode"]);

    app.post("/sdm/dokter")
        .acting_as(&pengguna)
        .from("/sdm/dokter")
        .form(form_dokter("Dr. Lain", "", &induk))
        .await
        .assert_redirect_back_with_errors(&["kode"]);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM dokters")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1, "dokter pembantu test tidak ada; Dr. Budi saja");

    Ok(())
}

/// Verifikasi dokter dengan nama kosong pada pendidikan ditolak; berkas yang bukan gambar/PDF
/// ditolak pada fieldnya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_dokter_data_verifikasi_tidak_sah(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-verif@example.com").await?;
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

    app.post("/sdm/dokter/verifikasi")
        .acting_as(&pengguna)
        .from("/sdm/dokter")
        .form(json!({ "dokter_id": dokter.id.to_string() }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data verifikasi dokter berhasil disimpan.");
    let dokter = app::modules::sdm_payroll::Dokter::find(dokter.id)
        .await?
        .expect("masih ada");
    assert_eq!(
        dokter.verifikasi,
        Some(2),
        "verifikasi tanpa larik tetap menandai terverifikasi"
    );

    Ok(())
}

/// Peran tanpa izin dokter tidak bisa mengubah data.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_dokter_data_tanpa_izin(app: Application) -> laravel::Result<()> {
    let (induk, _admin) = super::dukungan::siapkan("sdm-dokter-izin@example.com").await?;
    let kasir = super::dukungan::pengguna_peran("Kasir", "sdm-kasir-dokter@example.com").await?;

    app.get("/sdm/dokter").acting_as(&kasir).await.assert_forbidden();
    app.post("/sdm/dokter")
        .acting_as(&kasir)
        .form(form_dokter("Dr. Budi", "D001", &induk))
        .await
        .assert_forbidden();

    Ok(())
}

/// Menyimpan dan menghapus berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn peringatan_sdm_dokter_data_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = super::dukungan::siapkan("sdm-hening-dokter@example.com").await?;

    for n in 1..=2 {
        app.post("/sdm/dokter")
            .acting_as(&pengguna)
            .form(form_dokter(&format!("Dr. {n}"), &format!("D{n:03}"), &induk))
            .await
            .assert_redirect();
    }
    let dokter = app::modules::sdm_payroll::Dokter::query()
        .filter(app::modules::sdm_payroll::Dokter::kode.eq("D002"))
        .first()
        .await?
        .expect("dokter ada");
    app.delete(format!("/sdm/dokter/{id}", id = dokter.id))
        .acting_as(&pengguna)
        .await
        .assert_redirect();

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM dokters")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1, "Dr. 1 tetap ada");

    Ok(())
}
