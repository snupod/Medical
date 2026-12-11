//! Ukur performa proses modul `pelayanan`.
//!
//! Semua angka kueri terukur pada eksekusi pertama 2026-12-11.

use std::ops::Range;

use super::{Anggaran, BANYAK, SEDIKIT, hitung_query, kueri_konstan, pegawai_pengaturan, periksa};
use app::modules::akses::User;
use app::modules::pelayanan;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

/// Buat kunjungan contoh untuk tiap nomor pada `rentang`, bersama baris statusnya.
async fn siapkan_kunjungan(app: &Application, pengguna: &User, rentang: Range<usize>) -> laravel::Result<()> {
    for n in rentang {
        let nomor = format!("UKU{n:06}");
        create!(pelayanan::Pelayanan {
            nomor_rm: "000001".to_owned(),
            pasien_id: "5001".to_owned(),
            nomor_register: nomor.clone(),
            tanggal_kujungan: laravel::now().date(),
            poli_id: "POLI-1".to_owned(),
            dokter_id: "DOKTER-1".to_owned(),
            kunjungan: None,
            status: None,
        })
        .await?;
        pelayanan::status_kunjungan(&nomor).await?;
    }
    let _ = (app, pengguna);
    Ok(())
}

/// Dasbor kunjungan: kuerinya tetap berapa pun banyaknya kunjungan (tanpa N+1).
#[ignore]
#[laravel::test]
async fn performa_pelayanan_dasbor(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-pelayanan-dasbor").await?;
    let (app, pengguna) = (&app, &pengguna);

    let baca = move || async move {
        app.get("/pelayanan").acting_as(pengguna).await.assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(
        SEDIKIT,
        BANYAK,
        move |rentang: Range<usize>| async move { siapkan_kunjungan(app, pengguna, rentang).await },
        baca,
    )
    .await?;
    eprintln!("kueri dasbor pelayanan: {kueri}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(kueri, 8);

    periksa("dasbor kunjungan pelayanan", Anggaran::Baca, baca).await;
    Ok(())
}

/// Mesin status: naikkan tahap kunjungan dari 0 sampai dokter selesai penuh.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_status(_app: Application) -> laravel::Result<()> {
    pegawai_pengaturan("ukur-pelayanan-status").await?;
    create!(pelayanan::Pelayanan {
        nomor_rm: "000001".to_owned(),
        pasien_id: "5001".to_owned(),
        nomor_register: "UKU000001".to_owned(),
        tanggal_kujungan: laravel::now().date(),
        poli_id: "POLI-1".to_owned(),
        dokter_id: "DOKTER-1".to_owned(),
        kunjungan: None,
        status: None,
    })
    .await?;

    let naikkan = || async {
        pelayanan::tandai_daftar_hadir("UKU000001").await?;
        pelayanan::tandai_perawat_selesai("UKU000001").await?;
        pelayanan::set_dokter_hadir("UKU000001").await?;
        pelayanan::tandai_dokter_selesai("UKU000001").await?;
        pelayanan::tandai_dokter_selesai_penuh("UKU000001").await
    };

    let hitung = hitung_query::mulai();
    naikkan().await?;
    let jumlah = hitung.total();
    eprintln!("kueri lima tahap status: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 16 kueri.
    assert_eq!(jumlah, 16);

    periksa("lima tahap status kunjungan", Anggaran::Tulis, naikkan).await;
    Ok(())
}

/// Halaman SO perawat: daftar, pemeriksaan, dan simpan.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_so_perawat(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-pelayanan-so").await?;
    let (app, pengguna) = (&app, &pengguna);
    let isi = json!({
        "no_rawat": "UKU000000",
        "nomor_rm": "000001",
        "nama": "Budi Santoso",
        "tensi": "120/80",
        "suhu": "36.7",
    });

    let baca = move || async move {
        app.get("/pelayanan/so-perawat").acting_as(pengguna).await.assert_ok();
        app.get("/pelayanan/so-perawat/VUtVMDAwMDAw")
            .acting_as(pengguna)
            .await
            .assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(
        SEDIKIT,
        BANYAK,
        move |rentang: Range<usize>| async move { siapkan_kunjungan(app, pengguna, rentang).await },
        baca,
    )
    .await?;
    eprintln!("kueri halaman SO perawat: {kueri}");
    // Terukur pada eksekusi pertama 2026-12-11: 23 kueri.
    assert_eq!(kueri, 23);

    let mut n = 0;
    periksa("halaman SO perawat", Anggaran::Baca, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["no_rawat"] = json!(format!("UKU{n:06}"));
        async move {
            app.post("/pelayanan/so-perawat")
                .acting_as(pengguna)
                .form(isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok(())
}

/// Halaman SOAP dokter: daftar, pemeriksaan, dan simpan.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_soap_dokter(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-pelayanan-soap").await?;
    let (app, pengguna) = (&app, &pengguna);
    let isi = json!({
        "no_rawat": "UKU000000",
        "nomor_rm": "000001",
        "nama": "Budi Santoso",
        "anamnesa": "nyeri kepala",
        "resep_data": json!([{ "nama_obat": "Paracetamol", "signa": "1x1" }]).to_string(),
        "tindakan_kode": ["TND01"],
        "tindakan_nama": ["Konsultasi"],
    });

    let baca = move || async move {
        app.get("/pelayanan/soap-dokter").acting_as(pengguna).await.assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(
        SEDIKIT,
        BANYAK,
        move |rentang: Range<usize>| async move { siapkan_kunjungan(app, pengguna, rentang).await },
        baca,
    )
    .await?;
    eprintln!("kueri halaman SOAP dokter: {kueri}");
    // Terukur pada eksekusi pertama 2026-12-11: 11 kueri.
    assert_eq!(kueri, 11);

    let mut n = 0;
    periksa("simpan SOAP dokter", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["no_rawat"] = json!(format!("UKU{n:06}"));
        async move {
            // Kontrak integrasi memakai JSON: larik tindakan tidak dapat diserialisasi sebagai form.
            app.post("/pelayanan/soap-dokter")
                .acting_as(pengguna)
                .json(isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok(())
}

/// Halaman SOAP bidan dan rujukan: daftar terfilter poli KIA dan simpan rujukan.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_soap_bidan_rujukan(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-pelayanan-bidan").await?;
    let (app, pengguna) = (&app, &pengguna);

    let baca = move || async move {
        app.get("/pelayanan/soap-bidan").acting_as(pengguna).await.assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(
        SEDIKIT,
        BANYAK,
        move |rentang: Range<usize>| async move { siapkan_kunjungan(app, pengguna, rentang).await },
        baca,
    )
    .await?;
    eprintln!("kueri halaman SOAP bidan: {kueri}");
    // Terukur pada eksekusi pertama 2026-12-11: 10 kueri.
    assert_eq!(kueri, 10);

    let mut n = 0;
    let isi_rujukan = json!({
        "no_rawat": "UKU000000",
        "nomor_rm": "000001",
        "penjamin": "UMUM",
        "tujuan_rujukan": "0202R011",
        "opsi_rujukan": "1",
    });
    periksa("simpan rujukan", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi_rujukan.clone();
        isi["no_rawat"] = json!(format!("RUJ{n:06}"));
        async move {
            app.post("/pelayanan/soap-dokter/rujukan")
                .acting_as(pengguna)
                .form(isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok(())
}

/// Permintaan penunjang dan data cetaknya.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_permintaan(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-pelayanan-permintaan").await?;
    let (app, pengguna) = (&app, &pengguna);
    let isi = json!({
        "nomor_register": "UKU000000",
        "jenis_permintaan": "radiologi",
        "detail_permintaan": { "pemeriksaan": "toraks" },
    });

    let baca = move || async move {
        app.get("/pelayanan/permintaan/VUtVMDAwMDAw")
            .acting_as(pengguna)
            .await
            .assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(
        SEDIKIT,
        BANYAK,
        move |rentang: Range<usize>| async move { siapkan_kunjungan(app, pengguna, rentang).await },
        baca,
    )
    .await?;
    eprintln!("kueri halaman permintaan: {kueri}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(kueri, 8);

    let mut n = 0;
    periksa("simpan permintaan", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["nomor_register"] = json!(format!("UKU{n:06}"));
        async move {
            // Kontrak integrasi memakai JSON: detail bersarang tidak dapat diserialisasi sebagai form.
            app.post("/pelayanan/permintaan")
                .acting_as(pengguna)
                .json(isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok(())
}

/// Visite: daftar berpaginasi dan pencatatan visite.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_visite(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-pelayanan-visite").await?;
    let (app, pengguna) = (&app, &pengguna);

    let baca = move || async move {
        app.get("/visite").acting_as(pengguna).await.assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(
        SEDIKIT,
        BANYAK,
        move |rentang: Range<usize>| async move {
            for n in rentang {
                create!(pelayanan::Visite {
                    pendaftaran_id: None,
                    pasien_id: None,
                    dokter_id: (n as i64) + 1,
                    tanggal: laravel::now().date(),
                    jam: None,
                    catatan: None,
                    dibuat_oleh: None,
                })
                .await?;
            }
            Ok(())
        },
        baca,
    )
    .await?;
    eprintln!("kueri halaman visite: {kueri}");
    // Terukur pada eksekusi pertama 2026-12-11: 11 kueri.
    assert_eq!(kueri, 11);

    let mut n = 0;
    periksa("catat visite", Anggaran::Tulis, move || {
        n += 1;
        let isi = [
            ("dokter_id", (n as i64).to_string()),
            ("tanggal", "2026-12-10".to_owned()),
        ];
        async move {
            app.post("/visite")
                .acting_as(pengguna)
                .form(isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok(())
}

/// Linimasa CPPT: baca riwayat pasien yang panjang tetap terbatas.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_linimasa(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-pelayanan-linimasa").await?;
    let (app, pengguna) = (&app, &pengguna);

    let baca = move || async move {
        app.get("/api/pelayanan/cppt/timeline/000001")
            .acting_as(pengguna)
            .await
            .assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(
        SEDIKIT,
        BANYAK,
        move |rentang: Range<usize>| async move {
            for n in rentang {
                app::modules::pasien::catat_riwayat(
                    None,
                    "000001",
                    "Budi Santoso",
                    &json!({ "type": "so_perawat_tambah", "no_rawat": format!("UKU{n:06}") }),
                )
                .await?;
            }
            Ok(())
        },
        baca,
    )
    .await?;
    eprintln!("kueri linimasa CPPT: {kueri}");
    // Terukur pada eksekusi pertama 2026-12-11: 3 kueri.
    assert_eq!(kueri, 3);

    periksa("linimasa CPPT", Anggaran::Baca, baca).await;
    Ok(())
}

/// Simpan rujukan dokter: header dan detailnya ditulis, status dokter selesai.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_rujukan(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-pelayanan-rujukan").await?;
    let (app, pengguna) = (&app, &pengguna);
    siapkan_kunjungan(app, pengguna, 900_001..900_002).await?;
    let isi = json!({
        "no_rawat": "UKU900001",
        "nomor_rm": "000001",
        "penjamin": "UMUM",
        "tujuan_rujukan": "0202R011",
        "opsi_rujukan": "1",
    });

    let hitung = hitung_query::mulai();
    app.post("/pelayanan/soap-dokter/rujukan")
        .acting_as(pengguna)
        .form(isi.clone())
        .await
        .assert_redirect()
        .assert_session_has("success", "Rujukan berhasil disimpan ke database");
    let jumlah = hitung.total();
    eprintln!("kueri satu kali simpan rujukan: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 11 kueri.
    assert_eq!(jumlah, 11, "terukur pada eksekusi pertama 2026-12-11: 11 kueri");

    let mut n = 2_000_000usize;
    periksa("simpan rujukan", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["no_rawat"] = json!(format!("UKU{n:06}"));
        async move {
            siapkan_kunjungan(app, pengguna, n..n + 1).await?;
            app.post("/pelayanan/soap-dokter/rujukan")
                .acting_as(pengguna)
                .form(isi)
                .await
                .assert_redirect()
                .assert_session_has("success", "Rujukan berhasil disimpan ke database");
            Ok::<(), laravel::Error>(())
        }
    })
    .await;
    Ok(())
}
