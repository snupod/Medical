//! Suite performa proses modul `bridging`. Dijalankan terpisah di mode release:
//!
//! ```shell
//! cargo test --release --test performa -- --ignored --nocapture
//! ```
//!
//! Angka jumlah kueri di sini adalah **perkiraan, wajib diverifikasi saat eksekusi pertama**;
//! selisihnya diluruskan pada saat itu (aturan pemilik, catatan #011).

use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::hitung_query;
use app::testing::performa::{Anggaran, periksa};

#[path = "../bridging/dukungan.rs"]
#[allow(dead_code)]
pub(crate) mod dukungan;

/// Terbitkan SEP: validasi, pengayaan pasien, pemeriksaan nomor ganda, dan penulisan baris.
///
/// Angka kueri masih perkiraan — wajib diverifikasi dan diluruskan saat eksekusi pertama.
#[ignore]
#[laravel::test]
async fn performa_bridging_sep(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("ukur-bridging-sep@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna, "Pasien Ukur Sep", "0002742905000001").await?;
    let isi = json!({
        "pasien_id": pasien.id,
        "no_sep": "0123R0111223V000010",
        "no_kartu": "0002742905000001",
        "nama_pasien": "Pasien Ukur Sep",
        "tanggal_sep": "2026-12-09",
        "jenis_pelayanan": "rajal",
    });

    let hitung = hitung_query::mulai();
    app.post("/sep")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali menerbitkan SEP: {jumlah}");
    assert_eq!(
        jumlah, 7,
        "perkiraan, wajib diverifikasi saat eksekusi pertama: izin (2); baca pasien (1); \
         cek nomor ganda (1); tulis (1); cache izin (1); tanggal (0); event (0)"
    );

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 10;
    periksa("menerbitkan SEP", Anggaran::Tulis, || {
        n += 1;
        let mut isi = isi.clone();
        isi["no_sep"] = json!(format!("0123R0111223V{n:06}"));
        async move {
            app.post("/sep").acting_as(pengguna).json(isi).await.assert_redirect();
        }
    })
    .await;

    Ok(())
}

/// Halaman daftar SEP halaman pertama.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_bridging_sep_daftar(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("ukur-bridging-daftar@example.com").await?;
    for i in 0..5 {
        dukungan::sep(&format!("0123R0111223V0002{i}"), None, "terbit", "menunggu").await?;
    }

    let hitung = hitung_query::mulai();
    app.get("/sep").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali halaman SEP: {jumlah}");
    assert_eq!(jumlah, 11, "terukur pada eksekusi pertama 2026-12-11: 11 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman SEP", Anggaran::Baca, || async {
        app.get("/sep").acting_as(pengguna).await.assert_ok();
    })
    .await;

    Ok(())
}

/// Himpun berkas klaim bulanan: cacah klaim dan penulisan berkasnya.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_bridging_klaim(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("ukur-bridging-klaim@example.com").await?;

    let hitung = hitung_query::mulai();
    app.post("/berkas-klaim/himpun")
        .acting_as(&pengguna)
        .json(json!({ "tahun": 2026, "bulan": 12, "jenis_pelayanan": 2 }))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali menghimpun berkas klaim: {jumlah}");
    assert_eq!(jumlah, 5, "terukur pada eksekusi pertama 2026-12-11: 5 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("menghimpun berkas klaim", Anggaran::Tulis, || async {
        app.post("/berkas-klaim/himpun")
            .acting_as(pengguna)
            .json(json!({ "tahun": 2026, "bulan": 12, "jenis_pelayanan": 2 }))
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Cari peserta VClaim lewat HTTP tiruan: kredensial dibaca, panggilan bertanda tangan
/// dikirim, dan jejaknya dicatat.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
#[allow(clippy::await_holding_lock)]
async fn performa_bridging_vclaim(app: Application) -> laravel::Result<()> {
    let _kunci_env = dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    create!(app::modules::pengaturan::SetBpjs {
        kpfk: "0123R011".to_owned(),
        consid: "consid-ukur".to_owned(),
        username: String::new(),
        password: String::new(),
        secret_key: "secret-ukur".to_owned(),
        user_key: "userkey-ukur".to_owned(),
        user_mjkn: None,
        password_mjkn: None,
        kedeputian_wilayah: None,
        kantor_cabang: None,
    })
    .await?;
    unsafe { std::env::set_var("BPJS_VCLAIM_URL", "https://vclaim-ukur.example.com") };
    let _http = client::fake().with(
        "vclaim-ukur.example.com/Peserta/*",
        json!({
            "metaData": { "code": "200", "message": "OK" },
            "response": { "peserta": {
                "noKartu": "0002742905000301",
                "nama": "Pasien Ukur VClaim",
                "nik": "3501511705900001",
                "mr": { "noMR": "000001" },
                "tglLahir": "1990-05-17",
                "sex": "L",
                "hakKelas": { "keterangan": "Kelas 3" },
                "statusPeserta": { "keterangan": "Aktif" },
                "jenisPeserta": { "keterangan": "PBI" },
                "provUmum": { "nmProvider": "PUSKESMAS UKUR", "kdProvider": "0123R011" }
            } }
        }),
    );
    let pengguna = dukungan::bridging("ukur-bridging-vclaim@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/sep/peserta/0002742905000301?tanggal=2026-12-09")
        .acting_as(&pengguna)
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali mencari peserta VClaim: {jumlah}");
    assert_eq!(jumlah, 6, "terukur pada eksekusi pertama 2026-12-11: 6 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("mencari peserta VClaim", Anggaran::Baca, || async {
        app.get("/sep/peserta/0002742905000301?tanggal=2026-12-09")
            .acting_as(pengguna)
            .await
            .assert_ok();
    })
    .await;

    Ok(())
}

/// Halaman jejak bridging tersaring sistem unik milik pengukuran ini.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_bridging_jejak(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("ukur-bridging-jejak@example.com").await?;
    for i in 0..5 {
        dukungan::jejak(
            "ukur-jejak-brg",
            &format!("https://vclaim-ukur.example.com/jejak-ukur/{i}"),
            Some(200),
        )
        .await?;
    }

    let hitung = hitung_query::mulai();
    app.get("/integrasi/jejak-bridging?sistem=ukur-jejak-brg")
        .acting_as(&pengguna)
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali halaman jejak bridging: {jumlah}");
    assert_eq!(jumlah, 7, "terukur pada eksekusi pertama 2026-12-11: 7 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman jejak bridging", Anggaran::Baca, || async {
        app.get("/integrasi/jejak-bridging?sistem=ukur-jejak-brg")
            .acting_as(pengguna)
            .await
            .assert_ok();
    })
    .await;

    Ok(())
}

/// Antrikan pasien untuk sinkronisasi Satu Sehat: payload Patient disusun dan antrean ditulis.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_bridging_satusehat(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("ukur-bridging-satusehat@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna, "Pasien Ukur Satusehat", "0002742905000302").await?;

    let hitung = hitung_query::mulai();
    app.post("/integrasi/satu-sehat/pasien")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id }))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali mengantrikan pasien Satu Sehat: {jumlah}");
    assert_eq!(jumlah, 6, "terukur pada eksekusi pertama 2026-12-11: 6 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("mengantrikan pasien Satu Sehat", Anggaran::Tulis, || async {
        app.post("/integrasi/satu-sehat/pasien")
            .acting_as(pengguna)
            .json(json!({ "pasien_id": pasien.id }))
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Susun antrean laporan Kemenkes satu periode: cek idempotensi dan tulis barisnya.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_bridging_kemkes_laporan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("ukur-bridging-kemkes@example.com").await?;

    let hitung = hitung_query::mulai();
    app.post("/integrasi/satu-sehat/antrean")
        .acting_as(&pengguna)
        .json(json!({
            "sistem": "sirs",
            "jenis": "RLUKUR0",
            "periode_awal": "2026-12-12",
            "payload": { "jenis": "RLUKUR0" }
        }))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali menyusun antrean Kemenkes: {jumlah}");
    assert_eq!(jumlah, 4, "terukur pada eksekusi pertama 2026-12-11: 4 kueri");

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("menyusun antrean Kemenkes", Anggaran::Tulis, move || {
        n += 1;
        let jenis = format!("RLUKUR{n}");
        async move {
            app.post("/integrasi/satu-sehat/antrean")
                .acting_as(pengguna)
                .json(json!({
                    "sistem": "sirs",
                    "jenis": jenis,
                    "periode_awal": "2026-12-12",
                    "payload": { "jenis": "RLUKUR" }
                }))
                .await
                .assert_redirect();
        }
    })
    .await;

    Ok(())
}

/// Grouping INA-CBG satu tagihan terkunci: tarif katalog dicari menurut kombinasi dan hasil
/// grouping ditulis. Kunci unik grouping per kunjungan+kode membuat tiap sampel memakai
/// kode katalog berbeda dari 60 baris yang disiapkan.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
#[allow(clippy::too_many_lines)]
async fn performa_bridging_inacbg(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("ukur-bridging-inacbg@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna, "Pasien Ukur Inacbg", "0002742905000303").await?;
    let kunjungan = dukungan::kunjungan(pasien.id).await?;
    let tagihan = dukungan::tagihan_kasir("261209-0399", kunjungan, true, 2_000_000.0).await?;
    for i in 0..60 {
        create!(app::modules::bridging::InacbgTarif {
            inacbg: format!("Q5P{i:02}"),
            regional: "9".to_owned(),
            kode_tarif: Some("AP".to_owned()),
            kelas_rawat: Some(3),
            jenis_pelayanan: Some(2),
            tarif_original: Some(laravel::numeric::Decimal::from(1_800_000)),
            tarif: laravel::numeric::Decimal::from(1_800_000),
        })
        .await?;
    }

    let hitung = hitung_query::mulai();
    app.post("/inacbg/grouping")
        .acting_as(&pengguna)
        .json(json!({
            "pembayaran_tagihan_id": tagihan.id,
            "inacbg": "Q5P00",
            "kelas_rawat": 3,
            "jenis_pelayanan": 2,
            "regional": "9",
        }))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali grouping INA-CBG: {jumlah}");
    assert_eq!(jumlah, 6, "terukur pada eksekusi pertama 2026-12-11: 6 kueri");

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("grouping INA-CBG", Anggaran::Tulis, move || {
        n += 1;
        let inacbg = format!("Q5P{n:02}");
        async move {
            app.post("/inacbg/grouping")
                .acting_as(pengguna)
                .json(json!({
                    "pembayaran_tagihan_id": tagihan.id,
                    "inacbg": inacbg,
                    "kelas_rawat": 3,
                    "jenis_pelayanan": 2,
                    "regional": "9",
                }))
                .await
                .assert_redirect();
        }
    })
    .await;

    Ok(())
}
