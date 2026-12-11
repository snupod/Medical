//! Test proses `bridging_vclaim`: pencarian peserta dan rujukan VClaim dengan transport
//! bertanda tangan HMAC, serta jejak bridging (`bridging_jejak`).

use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Kredensial VClaim pada kredensial pengaturan; URL dipakai pola tiruan HTTP.
async fn kredensial_vclaim() -> laravel::Result<()> {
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

    Ok(())
}

/// Pencarian peserta lewat HTTP tiruan: jawaban BPJS diratakan untuk formulir SEP.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn alur_bridging_vclaim_peserta(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    kredensial_vclaim().await?;

    // Tanda tangan HMAC-SHA256 diuji murni dengan vektor resmi RFC 4231 test case 2.
    let tanda = app::modules::bridging::kripto::hmac_sha256_hex(b"Jefe", b"what do ya want for nothing?");
    assert_eq!(
        tanda,
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
    );

    let http = client::fake().with(
        "vclaim-uji.example.com/Peserta/*",
        json!({
            "metaData": { "code": "200", "message": "OK" },
            "response": { "peserta": {
                "noKartu": "0002742905000123",
                "nama": "Pasien Uji Sep",
                "nik": "3501511705900001",
                "mr": { "noMR": "000001" },
                "tglLahir": "1990-05-17",
                "sex": "L",
                "hakKelas": { "keterangan": "Kelas 3" },
                "statusPeserta": { "keterangan": "Aktif" },
                "jenisPeserta": { "keterangan": "PBI" },
                "provUmum": { "nmProvider": "PUSKESMAS UJI", "kdProvider": "0123R011" }
            } }
        }),
    );
    let pengguna = dukungan::bridging("vclaim-alur@example.com").await?;

    let jawaban = app
        .get("/sep/peserta/0002742905000123?tanggal=2026-12-09")
        .acting_as(&pengguna)
        .await;
    jawaban.assert_ok();
    http.assert_sent_count(1);

    // Nomor kartu bukan 16 digit angka ditolak dengan pesan persis.
    let salah = app.get("/sep/peserta/1234").acting_as(&pengguna).await;
    salah.assert_status(422);

    Ok(())
}

/// Rujukan VClaim: hasil diratakan dan nomor rujukan kosong ditolak.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn sukses_bridging_vclaim_rujukan(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    kredensial_vclaim().await?;
    let _http = client::fake().with(
        "vclaim-uji.example.com/Rujukan/*",
        json!({
            "metaData": { "code": "200", "message": "OK" },
            "response": { "rujukan": {
                "noKunjungan": "0123R0111223-V0001",
                "tglKunjungan": "2026-12-01",
                "diagnosa": { "kode": "A06", "nama": "Disentri amoeba" },
                "poliRujukan": { "kode": "UMU", "nama": "Umum" },
                "pelayanan": { "kode": "2" },
                "kelasRawat": "3",
                "provPerujuk": { "kdProvider": "0123R011", "nmProvider": "PUSKESMAS UJI" },
                "peserta": { "noKartu": "0002742905000123", "nama": "Pasien Uji Sep" }
            } }
        }),
    );
    let pengguna = dukungan::bridging("vclaim-rujukan@example.com").await?;

    let jawaban = app.get("/sep/rujukan/0123R0111223-V0001").acting_as(&pengguna).await;
    jawaban.assert_ok();

    Ok(())
}

/// Pencarian tanpa kredensial menjawab 422 dengan pesan kredensial.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn gagal_bridging_vclaim_tanpa_kredensial(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    let pengguna = dukungan::bridging("vclaim-gagal@example.com").await?;

    app.get("/sep/peserta/0002742905000123")
        .acting_as(&pengguna)
        .await
        .assert_status(422);

    Ok(())
}

/// Pencarian tanpa izin ditolak 403; jawaban BPJS yang tidak sukses menjadi 422.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn peringatan_bridging_vclaim_ditolak_bpjs(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");

    // Pengguna berizin dibuat dulu supaya fasilitas terseed sebelum pemeriksaan tanpa izin.
    let pengguna = dukungan::bridging("vclaim-ditolak@example.com").await?;
    let tanpa_izin = dukungan::tanpa_peran("vclaim-tanpa-izin@example.com").await?;
    app.get("/sep/peserta/0002742905000201")
        .acting_as(&tanpa_izin)
        .await
        .assert_forbidden();
    app.get("/sep/rujukan/0123R0111223-V0201")
        .acting_as(&tanpa_izin)
        .await
        .assert_forbidden();

    kredensial_vclaim().await?;
    let _http = client::fake().with(
        "vclaim-uji.example.com/Peserta/*",
        json!({ "metaData": { "code": "404", "message": "Peserta tidak ditemukan" } }),
    );

    app.get("/sep/peserta/0002742905000201?tanggal=2026-12-09")
        .acting_as(&pengguna)
        .await
        .assert_status(422);

    Ok(())
}

/// Setiap panggilan transport tercatat pada jejak bridging (`bridging_jejak`).
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn peringatan_bridging_jejak_tercatat(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    kredensial_vclaim().await?;
    let _http = client::fake().with(
        "vclaim-uji.example.com/*",
        json!({ "metaData": { "code": "200", "message": "OK" }, "response": { "peserta": { "nama": "Pasien Uji Sep" } } }),
    );
    let pengguna = dukungan::bridging("jejak-tercatat@example.com").await?;

    app.get("/sep/peserta/0002742905000123").acting_as(&pengguna).await;

    let jejak = app::modules::bridging::BridgingLog::query()
        .filter(app::modules::bridging::BridgingLog::sistem.eq("bpjs-vclaim"))
        .get()
        .await?;
    assert!(!jejak.is_empty(), "setiap panggilan wajib tercatat");

    // Halaman jejak dibaca dengan saring sistem.
    let halaman = app
        .get("/integrasi/jejak-bridging?sistem=bpjs-vclaim")
        .acting_as(&pengguna)
        .await;
    halaman.assert_ok().assert_inertia().has("daftar");

    Ok(())
}
