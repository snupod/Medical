//! Test proses `pasien_daftar`: halaman daftar pasien — saringan, statistik, dan data induknya.

use app::modules::master::Agama;
use laravel::model::create;
use laravel::testing::prelude::*;

use super::dukungan::{daftarkan, form_baru, siapkan};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Dua pasien terdaftar: halaman menampilkan yang terbaru dahulu dengan golongan darahnya,
/// statistiknya, dan data induk; pencarian dan saringan status bekerja.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pasien_daftar(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-daftar@example.com").await?;
    for (nama, nik) in [("Budi Santoso", "3501"), ("Siti Aminah", "3502")] {
        app.post("/pasien/store")
            .acting_as(&pengguna)
            .form(form_baru(nama, nik, &induk))
            .await
            .assert_redirect();
    }

    let halaman = app.get("/pasien").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("pasiensData.data", 2)
        .equals("pasiensData.total", 2)
        .equals("pasiensData.data.0.nama", "Siti Aminah")
        .equals("pasiensData.data.0.no_rm", "000002")
        .equals("pasiensData.data.0.goldar_relation.nama", "A")
        .equals("pasiensData.data.0.seks", induk.kelamin.to_string())
        .equals("pasienall", 2)
        .equals("pasiennoverif", 2)
        .equals("pasienallold", 0)
        .equals("pasienallnewnow", 2)
        .equals("agama.0.nama", "Islam")
        .equals("pekerjaan.0.name", "Swasta")
        .equals("filters.search", "");

    let cari = app.get("/pasien?search=siti").acting_as(&pengguna).await;
    cari.assert_ok()
        .assert_inertia()
        .has_count("pasiensData.data", 1)
        .equals("pasiensData.data.0.nama", "Siti Aminah")
        .equals("filters.search", "siti");

    let saring = app.get("/pasien?verifikasi=1&per_page=1").acting_as(&pengguna).await;
    saring
        .assert_ok()
        .assert_inertia()
        .has_count("pasiensData.data", 1)
        .equals("pasiensData.last_page", 2)
        .equals("filters.per_page", 1);

    Ok(())
}

/// Pencarian menemukan pasien lewat nama, nomor rekam medis, NIK, maupun nomor BPJS.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_daftar_pencarian(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-cari@example.com").await?;
    let mut bpjs = form_baru("Budi Santoso", "3515171705900001", &induk);
    bpjs["no_bpjs"] = serde_json::json!("0001234567890");
    app.post("/pasien/store")
        .acting_as(&pengguna)
        .form(bpjs)
        .await
        .assert_redirect();
    app.post("/pasien/store")
        .acting_as(&pengguna)
        .form(form_baru("Siti Aminah", "3502", &induk))
        .await
        .assert_redirect();

    for kata in ["budi", "000001", "170590", "0001234567890"] {
        let cari = app.get(format!("/pasien?search={kata}")).acting_as(&pengguna).await;
        cari.assert_ok()
            .assert_inertia()
            .has_count("pasiensData.data", 1)
            .equals("pasiensData.data.0.nama", "Budi Santoso");
    }

    Ok(())
}

/// Data induk dan statistik selalu mutakhir: agama baru langsung terlihat dan tombol "Singkron
/// Pasien" tetap tersedia (R-19: dulu di-cache sampai tombol itu ditekan).
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_daftar_data_induk_segarkan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-segarkan@example.com").await?;
    let pertama = app.get("/pasien").acting_as(&pengguna).await;
    pertama
        .assert_ok()
        .assert_inertia()
        .has_count("agama", 1)
        .equals("pasienall", 0);

    create!(Agama {
        nama: "Katolik".to_owned()
    })
    .await?;
    daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;

    let kedua = app.get("/pasien").acting_as(&pengguna).await;
    kedua
        .assert_ok()
        .assert_inertia()
        .has_count("agama", 2)
        .equals("pasienall", 1)
        .equals("pasiennoverif", 1);

    app.get("/pasien/singkron")
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data pasien berhasil disingkronisasi!");

    Ok(())
}

/// Saringan yang tidak sah diabaikan: `per_page` di luar 1–100 memakai bawaan 25 dan status yang
/// bukan angka tidak menyaring; tamu dialihkan ke login.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pasien_daftar_saringan_tak_sah_dan_tamu(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-saringan@example.com").await?;
    daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;

    let halaman = app
        .get("/pasien?per_page=abc&verifikasi=bukan-angka")
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("pasiensData.data", 1)
        .equals("filters.per_page", 25)
        .equals("filters.verifikasi", "bukan-angka");

    app.get("/pasien").await.assert_redirect_contains("/login");

    Ok(())
}

/// Membaca halaman berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pasien_daftar_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (_induk, pengguna) = siapkan("pasien-hening@example.com").await?;

    for _ in 0..2 {
        app.get("/pasien?search=")
            .acting_as(&pengguna)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("pasienall", 0);
    }

    Ok(())
}
