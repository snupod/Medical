//! Test pendengar rujukan PCare: fungsi listener dipanggil langsung dengan event yang dibangun
//! manual (bukan menunggu dispatch), transport di-tiruan, dan jejak yang tercatat diverifikasi.
//! Payload pengiriman dipegang jejak transport (`bridging_logs.request`), jadi kecocokannya
//! dengan `add_rujukan` lama (`kunjungan/v1`) diuji di sini.

use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::modules::akses::User;
use serde_json::{Value, json};

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Kredensial VClaim (dipinjam PCare, seperti lama satu sumber `set_bpjs`) dan segmen layanan
/// PCare untuk tiruan HTTP.
async fn kredensial_pcare() -> laravel::Result<()> {
    create!(app::modules::pengaturan::SetBpjs {
        kpfk: "0123R011".to_owned(),
        consid: "consid-uji".to_owned(),
        username: String::new(),
        password: String::new(),
        secret_key: "secret-uji".to_owned(),
        user_key: "userkey-uji".to_owned(),
        user_mjkn: None,
        password_mjkn: None,
        kedeputian_wilayah: None,
        kantor_cabang: None,
    })
    .await?;
    unsafe { std::env::set_var("BPJS_VCLAIM_URL", "https://vclaim-uji.example.com") };
    unsafe { std::env::set_var("BPJS_PCARE_SERVICE", "pcare-uji") };

    Ok(())
}

/// Kunjungan lengkap (pasien BPJS, poli, dokter berkode, antrean) untuk satu nomor register.
async fn kunjungan_rujukan(app: &Application, pengguna: &User, nomor: &str) -> laravel::Result<String> {
    let pasien = dukungan::pasien(app, pengguna, &format!("Pasien Rujukan {nomor}"), "0002742905000888").await?;
    let (poli, dokter, penjamin) = dukungan::induk_kunjungan().await?;
    dukungan::kunjungan_panel(pasien.id, nomor, "2026-12-11", "A-9", poli, dokter, penjamin).await?;

    Ok(nomor.to_owned())
}

/// Rujukan beserta revisinya pada satu nomor register; kembalikan id header.
async fn rujukan(nomor_register: &str, tanggal_rujukan: jiff::civil::Date, tujuan: &str) -> laravel::Result<i64> {
    let header = create!(app::modules::pelayanan::Rujukan {
        nomor_rm: "RM-UJI".to_owned(),
        nomor_register: nomor_register.to_owned(),
        penjamin: Some("BPJS".to_owned()),
        tanggal_rujukan: Some(tanggal_rujukan),
    })
    .await?;

    create!(app::modules::pelayanan::RujukanDetail {
        pelayanan_rujukan_id: header.id,
        jenis_rujukan: Some("sakit".to_owned()),
        tujuan_rujukan: Some(tujuan.to_owned()),
        opsi_rujukan: Some("1".to_owned()),
        kategori_rujukan: Some("2".to_owned()),
        alasan_tacc: Some("Pasien minta jadwal".to_owned()),
        sub_spesialis: Some("0001".to_owned()),
        sarana: Some("1".to_owned()),
        tujuan_rujukan_spesialis: Some(tujuan.to_owned()),
    })
    .await?;

    Ok(header.id)
}

/// Rujukan khusus (IGD) mengganti blok subspesialis dengan blok khusus.
async fn rujukan_khusus(
    nomor_register: &str,
    tanggal_rujukan: jiff::civil::Date,
    tujuan: &str,
) -> laravel::Result<i64> {
    let header = create!(app::modules::pelayanan::Rujukan {
        nomor_rm: "RM-UJI".to_owned(),
        nomor_register: nomor_register.to_owned(),
        penjamin: Some("BPJS".to_owned()),
        tanggal_rujukan: Some(tanggal_rujukan),
    })
    .await?;

    create!(app::modules::pelayanan::RujukanDetail {
        pelayanan_rujukan_id: header.id,
        jenis_rujukan: Some("sakit".to_owned()),
        tujuan_rujukan: Some(tujuan.to_owned()),
        opsi_rujukan: Some("2".to_owned()),
        igd_rujukan_khusus: Some("hd".to_owned()),
        subspesialis_khusus: Some("0002".to_owned()),
        tujuan_rujukan_khusus: Some(tujuan.to_owned()),
    })
    .await?;

    Ok(header.id)
}

/// SOAP dokter satu kunjungan beserta ICD utama dan dua obatnya, bentuk lama.
async fn soap_dokter(nomor_register: &str) -> laravel::Result<()> {
    create!(app::modules::pelayanan::SoapDokter {
        nomor_rm: "RM-UJI".to_owned(),
        nama: "Pasien Rujukan Uji".to_owned(),
        no_rawat: nomor_register.to_owned(),
        seks: "L".to_owned(),
        penjamin: "BPJS".to_owned(),
        table_data: Some(r#"{"keluhanList":[{"keluhan":"Demam","durasi":"2 hari"}]}"#.to_owned()),
        sistol: Some("120".to_owned()),
        distol: Some("80".to_owned()),
        suhu: Some("36.8".to_owned()),
        nadi: Some("90".to_owned()),
        rr: Some("20".to_owned()),
        tinggi: Some("170".to_owned()),
        berat: Some("70".to_owned()),
        lingkar_perut: Some("85".to_owned()),
        anamnesa: Some("Demam sejak 2 hari".to_owned()),
        plan: Some("Istirahat dan minum obat".to_owned()),
    })
    .await?;
    create!(app::modules::pelayanan::SoapDokterIcd {
        nomor_rm: "RM-UJI".to_owned(),
        nama: "Pasien Rujukan Uji".to_owned(),
        no_rawat: nomor_register.to_owned(),
        seks: "L".to_owned(),
        penjamin: "BPJS".to_owned(),
        nama_icd10: Some("Amoebiasis".to_owned()),
        kode_icd10: Some("A06".to_owned()),
    })
    .await?;
    for nama_obat in ["Paracetamol", "Amoxicillin"] {
        create!(app::modules::pelayanan::SoapDokterObat {
            nomor_rm: "RM-UJI".to_owned(),
            nama: "Pasien Rujukan Uji".to_owned(),
            no_rawat: nomor_register.to_owned(),
            seks: "L".to_owned(),
            penjamin: "BPJS".to_owned(),
            penanda: "reguler".to_owned(),
            nama_obat: nama_obat.to_owned(),
            instruksi: String::new(),
            signa: "1x1".to_owned(),
            satuan_gudang: "tablet".to_owned(),
            penggunaan: "dip!".to_owned(),
        })
        .await?;
    }

    Ok(())
}

/// Event rujukan pelayanan manual atas nomor dan tujuan yang dipilih.
fn event(nomor: &str, tujuan: &str) -> laravel::event::Event<app::modules::pelayanan::RujukanPelayananDikirim> {
    laravel::event::Event::__new(std::sync::Arc::new(app::modules::pelayanan::RujukanPelayananDikirim {
        nomor_register: nomor.to_owned(),
        tujuan: tujuan.to_owned(),
    }))
}

/// Jejak terakhir sistem rujukan PCare.
async fn jejak_terakhir() -> laravel::Result<app::modules::bridging::BridgingLog> {
    app::modules::bridging::BridgingLog::query()
        .filter(app::modules::bridging::BridgingLog::sistem.eq("bpjs-pcare"))
        .order_by(app::modules::bridging::BridgingLog::id.desc())
        .first()
        .await
        .map(|log| log.expect("jejak rujukan ada"))
}

/// Alur utuh: rujukan pasien BPJS dikirim ke `pcare-uji/kunjungan/v1` lewat tiruan VClaim dan
/// jejaknya mencatat jawaban 200 beserta durasinya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn alur_pendengar_rujukan_dikirim(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    kredensial_pcare().await?;
    let pengguna = dukungan::bridging("rujukan-alur@example.com").await?;
    let nomor = kunjungan_rujukan(&app, &pengguna, "REG-RJK-1").await?;
    rujukan(&nomor, jiff::civil::date(2026, 12, 18), "0123R011").await?;
    soap_dokter(&nomor).await?;

    let http = client::fake().with(
        "vclaim-uji.example.com/pcare-uji/*",
        json!({ "metaData": { "code": "200", "message": "ok" }, "response": "terenkripsi" }),
    );

    app::modules::bridging::rujukan_pelayanan_dikirim(event(&nomor, "0123R011")).await;

    let log = jejak_terakhir().await?;
    assert_eq!(log.sistem, "bpjs-pcare");
    assert!(
        log.endpoint
            .as_deref()
            .is_some_and(|e| e.ends_with("pcare-uji/kunjungan/v1")),
        "endpoint jejak jalur kunjungan/v1 di bawah segmen layanan"
    );
    assert_eq!(log.kode_http, Some(200));
    assert!(log.durasi_ms.is_some());
    assert!(log.request.is_some(), "payload tersimpan pada jejak");
    http.assert_sent_count(1);

    Ok(())
}

/// Payload cocok dengan `add_rujukan` lama: identitas kunjungan, vital SOAP, ICD, terapi, dan
/// blok `rujukLanjut` spesialis beserta tacc-nya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn sukses_pendengar_rujukan_payload(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    kredensial_pcare().await?;
    let pengguna = dukungan::bridging("rujukan-payload@example.com").await?;
    let nomor = kunjungan_rujukan(&app, &pengguna, "REG-RJK-2").await?;
    rujukan(&nomor, jiff::civil::date(2026, 12, 18), "0123R011").await?;
    soap_dokter(&nomor).await?;
    let _http = client::fake().with(
        "vclaim-uji.example.com/pcare-uji/*",
        json!({ "metaData": { "code": "200", "message": "ok" } }),
    );

    app::modules::bridging::rujukan_pelayanan_dikirim(event(&nomor, "0123R011")).await;

    let log = jejak_terakhir().await?;
    let payload: Value = log.request.expect("payload jejak ada");
    assert_eq!(payload["noKunjungan"], json!(null));
    assert_eq!(payload["noKartu"], json!("0002742905000888"));
    assert_eq!(payload["tglDaftar"], json!("11-12-2026"));
    assert_eq!(payload["kdPoli"], json!("UMU"));
    assert_eq!(payload["kdDokter"], json!("DOK-UJI"));
    assert_eq!(payload["keluhan"], json!("Demam sejak 2 hari"));
    assert_eq!(payload["kdSadar"], json!("04"));
    assert_eq!(payload["sistole"], json!(120));
    assert_eq!(payload["diastole"], json!(80));
    assert_eq!(payload["beratBadan"], json!(70));
    assert_eq!(payload["tinggiBadan"], json!(170));
    assert_eq!(payload["respRate"], json!(20));
    assert_eq!(payload["heartRate"], json!(90));
    assert_eq!(payload["lingkarPerut"], json!(85));
    assert_eq!(payload["suhu"], json!("36.8"));
    assert_eq!(payload["anamnesa"], json!("Demam sejak 2 hari"));
    assert_eq!(payload["kdStatusPulang"], json!("4"));
    assert_eq!(payload["tglPulang"], json!("18-12-2026"));
    assert_eq!(payload["kdDiag1"], json!("A06"));
    assert_eq!(payload["kdDiag2"], json!(null));
    assert_eq!(payload["kdPrognosa"], json!("01"));
    assert_eq!(payload["alergiMakan"], json!("00"));
    assert_eq!(payload["terapiObat"], json!("Paracetamol, Amoxicillin"));
    assert_eq!(payload["terapiNonObat"], json!("Istirahat dan minum obat"));
    assert_eq!(payload["bmhp"], json!(""));
    assert_eq!(payload["kdTacc"], json!(2));
    assert_eq!(payload["alasanTacc"], json!("Pasien minta jadwal"));
    assert_eq!(payload["rujukLanjut"]["kdppk"], json!("0123R011"));
    assert_eq!(payload["rujukLanjut"]["tglEstRujuk"], json!("18-12-2026"));
    assert_eq!(payload["rujukLanjut"]["subSpesialis"]["kdSubSpesialis1"], json!("0001"));
    assert_eq!(payload["rujukLanjut"]["subSpesialis"]["kdSarana"], json!("1"));
    assert_eq!(payload["rujukLanjut"]["khusus"], json!(null));

    Ok(())
}

/// Rujukan khusus (IGD): blok `khusus` menggantikan `subSpesialis`, kdppk memakai tujuan khusus,
/// tacc tanpa nilai menjadi -1 seperti lama.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn sukses_pendengar_rujukan_payload_khusus(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    kredensial_pcare().await?;
    let pengguna = dukungan::bridging("rujukan-khusus@example.com").await?;
    let nomor = kunjungan_rujukan(&app, &pengguna, "REG-RJK-3").await?;
    rujukan_khusus(&nomor, jiff::civil::date(2026, 12, 18), "0123R012").await?;

    let _http = client::fake().with(
        "vclaim-uji.example.com/pcare-uji/*",
        json!({ "metaData": { "code": "201", "message": "dibuat" } }),
    );

    app::modules::bridging::rujukan_pelayanan_dikirim(event(&nomor, "0123R012")).await;

    let log = jejak_terakhir().await?;
    assert_eq!(log.kode_http, Some(200), "jawaban tiruan selalu HTTP 200");
    let payload: Value = log.request.expect("payload jejak ada");
    assert_eq!(payload["rujukLanjut"]["kdppk"], json!("0123R012"));
    assert_eq!(payload["rujukLanjut"]["subSpesialis"], json!(null));
    assert_eq!(payload["rujukLanjut"]["khusus"]["kdKhusus"], json!("hd"));
    assert_eq!(payload["rujukLanjut"]["khusus"]["kdSubSpesialis"], json!("0002"));
    assert_eq!(payload["rujukLanjut"]["khusus"]["catatan"], json!("Rujukan Khusus"));
    assert_eq!(payload["kdTacc"], json!(-1), "tanpa kategori tacc");
    assert_eq!(payload["keluhan"], json!("Rujukan"), "tanpa SOAP, keluhan bawaan");

    Ok(())
}

/// Tanpa kredensial BPJS maupun segmen layanan: tidak ada yang dikirim, jejaknya menandai
/// belum dikonfigurasi dengan penjelasan keduanya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn gagal_pendengar_rujukan_tanpa_kredensial(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    let pengguna = dukungan::bridging("rujukan-gagal@example.com").await?;
    let nomor = kunjungan_rujukan(&app, &pengguna, "REG-RJK-4").await?;
    rujukan(&nomor, jiff::civil::date(2026, 12, 18), "0123R011").await?;

    // Env dibersihkan tepat sebelum kejadian dikirim: test paralel lain memasang env
    // yang sama di awal testnya, membersihkan di awal test ini kalah balapan.
    unsafe { std::env::remove_var("BPJS_VCLAIM_URL") };
    unsafe { std::env::remove_var("BPJS_PCARE_SERVICE") };
    app::modules::bridging::rujukan_pelayanan_dikirim(event(&nomor, "0123R011")).await;

    let log = jejak_terakhir().await?;
    assert_eq!(log.endpoint.as_deref(), Some("(belum dikonfigurasi)"));
    assert_eq!(log.kode_http, None);
    let respons: Value = log.response.expect("penjelasan jejak ada");
    let pesan = respons["pesan"].as_str().unwrap_or_default();
    assert!(
        pesan.contains("Kredensial BPJS belum lengkap"),
        "pesan kredensial: {pesan}"
    );
    assert!(pesan.contains("BPJS_PCARE_SERVICE"), "pesan segmen layanan: {pesan}");

    Ok(())
}

/// Kunjungan atau rujukan yang hilang hanya menghasilkan jejak gagal dengan kode 0; alur
/// klinik tetap lanjut tanpa pengiriman.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn gagal_pendengar_rujukan_data_hilang(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    kredensial_pcare().await?;
    let pengguna = dukungan::bridging("rujukan-hilang@example.com").await?;

    // Kunjungan tidak ada sama sekali.
    app::modules::bridging::rujukan_pelayanan_dikirim(event("REG-RJK-TAK-ADA", "0123R011")).await;
    let log = jejak_terakhir().await?;
    assert_eq!(log.kode_http, Some(0), "tidak ada pengiriman sungguhan");
    let respons: Value = log.response.expect("penjelasan jejak ada");
    assert!(
        respons["pesan"]
            .as_str()
            .unwrap_or_default()
            .contains("Kunjungan tidak ditemukan"),
        "pesan kunjungan hilang: {respons}"
    );

    // Kunjungan ada tetapi rujukannya belum tersimpan.
    let nomor = kunjungan_rujukan(&app, &pengguna, "REG-RJK-5").await?;
    app::modules::bridging::rujukan_pelayanan_dikirim(event(&nomor, "0123R011")).await;
    let log = jejak_terakhir().await?;
    let respons: Value = log.response.expect("penjelasan jejak ada");
    assert!(
        respons["pesan"]
            .as_str()
            .unwrap_or_default()
            .contains("Rujukan tidak ditemukan"),
        "pesan rujukan hilang: {respons}"
    );

    Ok(())
}

/// Penolakan BPJS tidak menggagalkan listener: jejak pengiriman tetap tercatat lengkap dan
/// penolakannya hanya dilaporkan pada log.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn peringatan_pendengar_rujukan_ditolak_bpjs(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    kredensial_pcare().await?;
    let pengguna = dukungan::bridging("rujukan-ditolak@example.com").await?;
    let nomor = kunjungan_rujukan(&app, &pengguna, "REG-RJK-6").await?;
    rujukan(&nomor, jiff::civil::date(2026, 12, 18), "0123R011").await?;

    let http = client::fake().with(
        "vclaim-uji.example.com/pcare-uji/*",
        json!({ "metaData": { "code": "400", "message": "RUJUKAN SUDAH ADA" } }),
    );

    app::modules::bridging::rujukan_pelayanan_dikirim(event(&nomor, "0123R011")).await;

    let log = jejak_terakhir().await?;
    assert_eq!(log.kode_http, Some(200), "HTTP 200 dengan metaData ditolak");
    let respons: Value = log.response.expect("jawaban jejak ada");
    assert_eq!(respons["metaData"]["message"], json!("RUJUKAN SUDAH ADA"));
    http.assert_sent_count(1);

    Ok(())
}
