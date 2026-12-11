//! Suite performa proses modul `pendaftaran`. Dijalankan terpisah di mode release:
//!
//! ```shell
//! cargo test --release --test performa -- --ignored --nocapture
//! ```
//!
//! Angka jumlah kueri terukur pada eksekusi pertama 2026-12-11.

use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::hitung_query;
use app::testing::performa::{Anggaran, periksa};

#[path = "../pendaftaran/dukungan.rs"]
#[allow(dead_code)]
mod dukungan;

/// Menyimpan kunjungan: rantai izin, pemeriksaan penjamin BPJS, nomor register dengan
/// pencacahan jam, nomor antrian terkunci, dan penulisan barisnya.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_pendaftaran_simpan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = dukungan::siapkan("ukur-pendaftaran-simpan@example.com").await?;
    let no_rm =
        dukungan::daftarkan_pasien(&app, &pengguna, induk.kelamin, "Pasien Ukur Simpan", "3501000000000050").await?;
    let pasien_id = dukungan::pasien(&no_rm).await?.id;
    let isi = dukungan::form_kunjungan(pasien_id, &no_rm, &induk, None);

    let hitung = hitung_query::mulai();
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali menyimpan kunjungan: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 14 kueri.
    assert_eq!(jumlah, 14, "terukur pada eksekusi pertama 2026-12-11: 14 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, isi);
    let mut n = 0;
    periksa("simpan kunjungan", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["jam"] = json!(format!("08:{:02}", n % 60));
        async move {
            app.post("/api/pendaftaran")
                .acting_as(pengguna)
                .json(isi)
                .await
                .assert_ok();
        }
    })
    .await;

    Ok(())
}

/// Papan kunjungan harian: baca papan beserta rekap dokter dan statistiknya; jumlah kuerinya
/// tetap berapa pun banyaknya kunjungan sehari.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_pendaftaran_papan(app: Application) -> laravel::Result<()> {
    use laravel::model::create;

    let (_induk, pengguna) = dukungan::siapkan("ukur-pendaftaran-papan@example.com").await?;
    let (app, pengguna) = (&app, &pengguna);

    let siapkan = move |rentang: std::ops::Range<usize>| async move {
        let hari = laravel::now().date();
        for n in rentang {
            create!(app::modules::pendaftaran::Pendaftaran {
                tanggal_kujungan: format!("{hari} 08:00:00"),
                nomor_rm: format!("{n:06}"),
                pasien_id: None,
                nomor_register: format!("{n:03}-01-0800-141226"),
                poli_id: None,
                dokter_id: None,
                Penjamin: None,
                antrian: Some(format!("A-{n}")),
                no_urut: None,
                alasan_batal: None,
                status: Some("1".to_owned()),
                biaya_registrasi: None,
                jenis_kunjungan: None,
                perawatan: None,
                tanggal_pulang: None,
                final_hasil_oleh: None,
                final_hasil_tanggal: None,
            })
            .await?;
        }
        Ok(())
    };
    let baca = move || async move {
        app.get("/api/pendaftaran/data").acting_as(pengguna).await.assert_ok();
        Ok(())
    };

    let kueri = app::testing::performa::kueri_konstan(5, 50, siapkan, baca).await?;
    eprintln!("kueri papan kunjungan harian: {kueri}");
    // Terukur pada eksekusi pertama 2026-12-11: 3 kueri.
    assert_eq!(kueri, 3, "terukur pada eksekusi pertama 2026-12-11: 3 kueri");

    periksa("papan kunjungan harian", Anggaran::Baca, baca).await;

    Ok(())
}

/// Panggil antrean di loket: status panggilnya tercatat dan tugasnya menjadi sedang dilayani.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
#[allow(clippy::too_many_lines)]
async fn performa_pendaftaran_monitor(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = dukungan::siapkan("ukur-pendaftaran-monitor@example.com").await?;
    let no_rm = dukungan::daftarkan_pasien(
        &app,
        &pengguna,
        induk.kelamin,
        "Pasien Ukur Monitor",
        "3501000000000051",
    )
    .await?;
    let pasien_id = dukungan::pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(dukungan::form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();
    let loket = app::modules::pendaftaran::Loket::query()
        .filter(app::modules::pendaftaran::Loket::poli_id.eq(induk.poli))
        .first()
        .await?
        .expect("loket poli");
    let antrian_id = dukungan::kunjungan(&no_rm).await?.id;
    let isi = json!({
        "loket_id": loket.id.to_string(),
        "tahap": "pendaftaran",
        "antrian_id": antrian_id.to_string(),
    });

    let hitung = hitung_query::mulai();
    app.post("/api/antrian/panggil")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali memanggil antrean: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 8, "terukur pada eksekusi pertama 2026-12-11: 8 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    periksa("panggil antrean monitor", Anggaran::Tulis, || async move {
        app.post("/api/antrian/panggil")
            .acting_as(pengguna)
            .json(isi.clone())
            .await
            .assert_ok();
    })
    .await;

    Ok(())
}

/// Finalisasi kunjungan tanpa temuan gerbang: status finalnya tersimpan oleh petugasnya.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_pendaftaran_finalisasi(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = dukungan::siapkan("ukur-pendaftaran-finalisasi@example.com").await?;
    let no_rm = dukungan::daftarkan_pasien(
        &app,
        &pengguna,
        induk.kelamin,
        "Pasien Ukur Finalisasi",
        "3501000000000052",
    )
    .await?;
    let pasien_id = dukungan::pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(dukungan::form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();
    let id = dukungan::kunjungan(&no_rm).await?.id;
    let _gerbang = dukungan::pasang_gerbang(&app, dukungan::GerbangPalsu::baru(Vec::new())).await?;

    let hitung = hitung_query::mulai();
    app.post(format!("/api/pendaftaran/{id}/final").as_str())
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali memfinalkan kunjungan: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 4 kueri.
    assert_eq!(jumlah, 4, "terukur pada eksekusi pertama 2026-12-11: 4 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("finalisasi kunjungan", Anggaran::Tulis, move || async move {
        // Sudah final: ditolak 405, tapi tetap mengukur jalurnya.
        app.post(format!("/api/pendaftaran/{id}/final").as_str())
            .acting_as(pengguna)
            .json(json!({}))
            .await
            .assert_status(405);
    })
    .await;

    Ok(())
}

/// Check-in anjungan dengan nomor RM: pasiennya dicari lalu aksi menunggunya dibuat.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_pendaftaran_anjungan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = dukungan::siapkan("ukur-pendaftaran-anjungan@example.com").await?;
    let no_rm = dukungan::daftarkan_pasien(
        &app,
        &pengguna,
        induk.kelamin,
        "Pasien Ukur Anjungan",
        "3501000000000053",
    )
    .await?;
    let isi = json!({ "no_rm": no_rm.clone(), "jenis": "loket" });

    let hitung = hitung_query::mulai();
    app.post("/anjungan/checkin")
        .acting_as(&pengguna)
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali check-in anjungan: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 6 kueri.
    assert_eq!(jumlah, 6, "terukur pada eksekusi pertama 2026-12-11: 6 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    periksa("check-in anjungan", Anggaran::Tulis, || async move {
        app.post("/anjungan/checkin")
            .acting_as(pengguna)
            .form(isi.clone())
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Ambil antrean pendaftaran mandiri dari halaman publik: baris antrean dan kunjungan
/// berstatus online-nya dibuat.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_pendaftaran_online(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = dukungan::siapkan("ukur-pendaftaran-online@example.com").await?;
    dukungan::daftarkan_pasien(&app, &pengguna, induk.kelamin, "Pasien Ukur Online", "3501000000000054").await?;
    let isi = json!({
        "penjamin": "umum",
        "search": "Pasien Ukur Online",
        "poli_id": induk.poli.to_string(),
        "tanggal": "2026-12-14",
        "jam": "09:00",
    });

    let hitung = hitung_query::mulai();
    app.post("/pendaftaran-online/ambil-antrian")
        .form(isi.clone())
        .await
        .assert_redirect()
        .assert_session_has("success", "Nomor antrian berhasil dibuat.");
    let jumlah = hitung.total();
    eprintln!("kueri satu kali mengambil antrean online: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 9 kueri.
    assert_eq!(jumlah, 9, "terukur pada eksekusi pertama 2026-12-11: 9 kueri");

    let (app, isi) = (&app, &isi);
    periksa("ambil antrean online", Anggaran::Tulis, || async move {
        app.post("/pendaftaran-online/ambil-antrian")
            .form(isi.clone())
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}
