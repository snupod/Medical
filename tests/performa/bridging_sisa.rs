//! Suite performa sisa modul `bridging`: panel kunjungan (`bridging_kunjungan`). Dijalankan
//! terpisah di mode release:
//!
//! ```shell
//! cargo test --release --test performa -- --ignored --nocapture
//! ```
//!
//! Angka jumlah kueri di sini adalah **perkiraan, wajib diverifikasi saat eksekusi pertama**;
//! selisihnya diluruskan pada saat itu (aturan pemilik, catatan #011).

use std::ops::Range;

use laravel::model::create;
use laravel::testing::prelude::*;

use app::testing::performa::{Anggaran, kueri_konstan, periksa};

use crate::bridging::dukungan;

/// Tanggal kunjungan yang diukur; seeding dan pengukuran memakai tanggal yang sama.
const TANGGAL: &str = "2026-12-11";

/// Jumlah baris data yang dibandingkan: sedikit dan banyak.
const SEDIKIT: usize = 5;
const BANYAK: usize = 50;

/// Satu kunjungan panel untuk nomor `i` beserta SEP dan antrean Satu Sehatnya; semuanya
/// merujuk induk yang sama supaya kueri pelengkap benar-benar membawa banyak baris.
#[allow(clippy::too_many_lines)]
async fn siapkan_kunjungan(
    pasien_id: i64,
    poli_id: i64,
    dokter_id: i64,
    penjamin_id: i64,
    i: usize,
) -> laravel::Result<()> {
    let nomor = format!("PRF-BRKG-{i}");
    let kunjungan = create!(app::modules::pendaftaran::Pendaftaran {
        tanggal_kujungan: format!("{TANGGAL} 08:00:00"),
        nomor_rm: "RM-PRF".to_owned(),
        pasien_id: Some(pasien_id),
        nomor_register: nomor.clone(),
        poli_id: Some(poli_id),
        dokter_id: Some(dokter_id),
        Penjamin: Some(penjamin_id),
        antrian: Some(format!("A-{}", i + 1)),
        final_hasil: true,
    })
    .await?;

    create!(app::modules::bridging::Sep {
        no_sep: format!("SEPPRF{i:06}"),
        no_kartu: "0002742905000912".to_owned(),
        pasien_id: Some(pasien_id),
        pendaftaran_id: Some(kunjungan.id),
        no_rm: Some("RM-PRF".to_owned()),
        nama_pasien: "Pasien Performa Panel".to_owned(),
        tanggal_sep: jiff::civil::date(2026, 12, 11),
        jenis_pelayanan: "rajal".to_owned(),
        kelas_rawat: Some("3".to_owned()),
        kode_diagnosa: None,
        kode_poli: Some("UMU".to_owned()),
        kode_dokter: None,
        no_rujukan: None,
        ppk_rujukan: None,
        tgl_rujukan: None,
        asal_rujukan: "1".to_owned(),
        status: "terbit".to_owned(),
        status_bridging: "sukses".to_owned(),
        catatan: None,
        dibuat_oleh: None,
    })
    .await?;

    create!(app::modules::bridging::KemkesSinkron {
        resource: "Encounter".to_owned(),
        kunci_lokal: format!("kunjungan:{}", kunjungan.id),
        ref_id: None,
        status_request: "menunggu".to_owned(),
        payload: None,
        respons: None,
        kode_http: None,
        kirim_pada: None,
        percobaan: 0,
    })
    .await?;

    Ok(())
}

/// Halaman panel kunjungan: kueri tetap untuk 5 dan 50 kunjungan (bebas N+1) dan latensi
/// dalam anggaran baca.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_bridging_kunjungan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("ukur-bridging-kunjungan@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna, "Pasien Performa Panel", "0002742905000912").await?;
    let (poli, dokter, penjamin) = dukungan::induk_kunjungan().await?;

    let (app, pengguna) = (&app, &pengguna);
    let induk = (pasien.id, poli, dokter, penjamin);

    let siapkan = |rentang: Range<usize>| async move {
        for i in rentang {
            siapkan_kunjungan(induk.0, induk.1, induk.2, induk.3, i).await?;
        }
        Ok(())
    };
    let aksi = || async {
        app.get(format!("/bridging?tanggal={TANGGAL}"))
            .acting_as(pengguna)
            .await
            .assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(SEDIKIT, BANYAK, siapkan, aksi).await?;
    assert_eq!(kueri, 13, "terukur pada eksekusi pertama 2026-12-11: 13 kueri");

    periksa("halaman panel kunjungan", Anggaran::Baca, || async {
        app.get(format!("/bridging?tanggal={TANGGAL}"))
            .acting_as(pengguna)
            .await
            .assert_ok();
    })
    .await;

    Ok(())
}
