//! Test proses `pasien_wilayah`: dropdown wilayah berantai untuk alamat pasien.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{daftarkan, form_lengkap, pasien, siapkan, wilayah};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Provinsi pada halaman pasien, lalu kabupaten → kecamatan → desa menurut nomor id induknya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pasien_wilayah(app: Application) -> laravel::Result<()> {
    let (_induk, pengguna) = siapkan("pasien-wilayah@example.com").await?;
    let wilayah = wilayah().await?;

    let halaman = app.get("/pasien").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("provinsi.0.id", wilayah.provinsi_id)
        .equals("provinsi.0.code", "32")
        .equals("provinsi.0.name", "Jawa Timur");

    app.get(format!("/pasien/kabupaten/{}", wilayah.provinsi_id))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(
            json!([{ "id": wilayah.kabupaten_id, "name": "Sidoarjo", "code": "3215", "province_code": "32" }]),
        );

    app.get(format!("/pasien/kecamatan/{}", wilayah.kabupaten_id))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(
            json!([{ "id": wilayah.kecamatan_id, "name": "Sidoarjo", "code": "3215010", "city_code": "3215" }]),
        );

    app.get(format!("/pasien/desa/{}", wilayah.kecamatan_id))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(
            json!([{ "id": wilayah.desa_id, "name": "Bulang", "code": "3215010001", "district_code": "3215010" }]),
        );

    Ok(())
}

/// Form boleh mengirim kode wilayah langsung; nilai yang tidak dikenal disimpan apa adanya seperti
/// aplikasi lama, dan mengosongkannya menghapus kode lama (R-18).
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_wilayah_kode_langsung(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-wilayah-kode@example.com").await?;
    let wilayah = wilayah().await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;

    let mut isi = form_lengkap(&no_rm, &induk, &wilayah);
    isi["provinsi"] = json!("32");
    isi["kabupaten"] = json!("9999");
    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .form(isi)
        .await
        .assert_redirect();
    let budi = pasien(&no_rm).await?;
    assert_eq!(budi.provinsi_kode.as_deref(), Some("32"));
    assert_eq!(
        budi.kabupaten_kode.as_deref(),
        Some("9999"),
        "tidak dikenal: apa adanya"
    );

    let mut kosong = form_lengkap(&no_rm, &induk, &wilayah);
    kosong["desa"] = json!("");
    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .form(kosong)
        .await
        .assert_redirect();
    assert_eq!(
        pasien(&no_rm).await?.desa_kode,
        None,
        "dulu nilai lama tidak bisa dihapus"
    );

    Ok(())
}

/// Nilai yang menjadi kode satu baris sekaligus nomor id baris lain diartikan sebagai kode, seperti
/// `resolveRegionCode` aplikasi lama: kode dicari lebih dulu, baru nomor id. Nomor id tidak ditentukan
/// test ini (pencacahnya berlanjut antar-test), jadi kode baris kedua dibuat mengikuti nomor id baris
/// pertama; tingkat kecamatan dipakai karena kodenya tujuh karakter.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_wilayah_kode_didahulukan(_app: Application) -> laravel::Result<()> {
    use app::modules::master::Kecamatan;
    use app::modules::master::wilayah::{Tingkat, kode};
    use laravel::model::create;

    let pertama = create!(Kecamatan {
        code: "zz".to_owned(),
        city_code: "00".to_owned(),
        name: "Satu".to_owned(),
        meta: None
    })
    .await?;
    let sebagai_kode = pertama.id.to_string();
    create!(Kecamatan {
        code: sebagai_kode.clone(),
        city_code: "00".to_owned(),
        name: "Dua".to_owned(),
        meta: None
    })
    .await?;

    assert_eq!(
        kode(Tingkat::Kecamatan, &sebagai_kode).await?,
        Some(sebagai_kode.clone()),
        "kode didahulukan, bukan baris bernomor id itu yang kodenya zz"
    );
    assert_eq!(
        kode(Tingkat::Kecamatan, "zz").await?,
        Some("zz".to_owned()),
        "tidak dikenal: apa adanya"
    );
    assert_eq!(kode(Tingkat::Kecamatan, "").await?, None);

    Ok(())
}

/// Induk yang tidak ditemukan menjawab daftar kosong; nomor yang bukan angka menjawab 404; tamu
/// dialihkan ke login.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pasien_wilayah_induk_tak_ada(app: Application) -> laravel::Result<()> {
    let (_induk, pengguna) = siapkan("pasien-wilayah-kosong@example.com").await?;

    app.get("/pasien/kabupaten/99999")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!([]));
    app.get("/pasien/desa/99999")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!([]));
    app.get("/pasien/kecamatan/bukan-angka")
        .acting_as(&pengguna)
        .await
        .assert_not_found();
    app.get("/pasien/kabupaten/1").await.assert_redirect_contains("/login");

    Ok(())
}

/// Membaca dropdown berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pasien_wilayah_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (_induk, pengguna) = siapkan("pasien-wilayah-hening@example.com").await?;
    let wilayah = wilayah().await?;

    for _ in 0..2 {
        app.get(format!("/pasien/kabupaten/{}", wilayah.provinsi_id))
            .acting_as(&pengguna)
            .await
            .assert_ok()
            .assert_json_count(1);
    }

    Ok(())
}
