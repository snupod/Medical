//! Test proses `bridging_kunjungan`: panel kunjungan (status SEP BPJS + Satu Sehat per
//! kunjungan) beserta aksi sinkron Satu Sehat-nya.

use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::modules::akses::User;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Siapkan pengguna berizin, pasien, kunjungan panel lengkap, dan SEP-nya; kembalikan id
/// kunjungan dan nomor registernya.
async fn siapkan_panel(app: &Application, pengguna: &User, nomor: &str, tanggal: &str) -> laravel::Result<i64> {
    let nama = format!("Pasien Panel {nomor}");
    let pasien = dukungan::pasien(app, pengguna, &nama, "0002742905000777").await?;
    let (poli, dokter, penjamin) = dukungan::induk_kunjungan().await?;
    let kunjungan = dukungan::kunjungan_panel(pasien.id, nomor, tanggal, "A-12", poli, dokter, penjamin).await?;

    create!(app::modules::bridging::Sep {
        no_sep: format!("SEP-{nomor}"),
        no_kartu: "0002742905000777".to_owned(),
        pasien_id: Some(pasien.id),
        pendaftaran_id: Some(kunjungan),
        no_rm: Some("RM-UJI".to_owned()),
        nama_pasien: nama,
        tanggal_sep: jiff::civil::date(2026, 12, 11),
        jenis_pelayanan: "rajal".to_owned(),
        kelas_rawat: Some("3".to_owned()),
        kode_diagnosa: Some("A06".to_owned()),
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

    Ok(kunjungan)
}

/// Tiruan Satu Sehat: token OAuth dan endpoint FHIR; pegang nilai baliknya sampai test selesai.
fn tiruan_satu_sehat() -> client::HttpFake {
    unsafe { std::env::set_var("SATUSEHAT_AUTH_URL", "https://satusehat-token.example.com/oauth2") };
    unsafe { std::env::set_var("SATUSEHAT_CLIENT_ID", "client-uji") };
    unsafe { std::env::set_var("SATUSEHAT_CLIENT_SECRET", "secret-uji") };
    client::fake()
        .with(
            "satusehat-token*",
            json!({ "access_token": "token-uji", "expires_in": 3600 }),
        )
        .with("api-satusehat-stg.kemkes.go.id/*", json!({ "id": "sumber-uji-1" }))
}

/// Alur utuh: panel menampilkan kunjungan lengkap dengan status bridgingnya, saringan kerja,
/// dan aksi sinkron mengirim Patient + Encounter sampai selesai.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
#[allow(clippy::await_holding_lock)]
async fn alur_bridging_kunjungan(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    let pengguna = dukungan::bridging("kunjungan-alur@example.com").await?;
    let kunjungan = siapkan_panel(&app, &pengguna, "REG-PANEL-1", "2026-12-11").await?;

    let halaman = app.get("/bridging?tanggal=2026-12-11").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has("daftar")
        .has("saring")
        .has("izin")
        .equals("daftar.data.0.nomor_register", "REG-PANEL-1")
        .equals("daftar.data.0.pasien.nama", "Pasien Panel REG-PANEL-1")
        .equals("daftar.data.0.poli", "Poli Umum Uji")
        .equals("daftar.data.0.dokter", "Dr. Uji Panel")
        .equals("daftar.data.0.penjamin", "BPJS Kesehatan")
        .equals("daftar.data.0.sep.no_sep", "SEP-REG-PANEL-1");

    // Sinkron: Patient dan Encounter diantrikan lalu dikirim ke tiruan FHIR sampai selesai.
    let _http = tiruan_satu_sehat();
    app.post(format!("/bridging/{kunjungan}/sinkron"))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Satu Sehat untuk REG-PANEL-1: selesai, selesai");

    let pasien = app::modules::pasien::Pasien::query()
        .filter(app::modules::pasien::Pasien::nama.eq("Pasien Panel REG-PANEL-1"))
        .first()
        .await?
        .expect("pasien ada");
    let antrean = app::modules::bridging::KemkesSinkron::query()
        .filter(
            app::modules::bridging::KemkesSinkron::kunci_lokal
                .is_in(&[format!("pasien:{}", pasien.id), format!("kunjungan:{kunjungan}")]),
        )
        .get()
        .await?;
    assert_eq!(antrean.len(), 2, "pasien dan kunjungan masing-masing satu entri");
    assert!(antrean.iter().all(|s| s.status_request == "selesai"));
    assert!(
        antrean.iter().all(|s| s.ref_id.as_deref() == Some("sumber-uji-1")),
        "ref id jawaban tersimpan"
    );

    // Saringan: kata kunci nomor register menemukan satu baris, yang tak cocok kosong.
    let ketemu = app
        .get("/bridging?tanggal=2026-12-11&q=REG-PANEL")
        .acting_as(&pengguna)
        .await;
    ketemu.assert_ok().assert_inertia().equals("daftar.total", 1);

    let kosong = app
        .get("/bridging?tanggal=2026-12-11&q=tak-ada-dong")
        .acting_as(&pengguna)
        .await;
    kosong.assert_ok().assert_inertia().equals("daftar.total", 0);

    Ok(())
}

/// Sinkron ulang kunjungan yang sudah selesai tetap idempoten: antrean tidak mengganda dan
/// keduanya kembali selesai.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_bridging_kunjungan_sinkron_ulang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("kunjungan-ulang@example.com").await?;
    let kunjungan = siapkan_panel(&app, &pengguna, "REG-PANEL-2", "2026-12-11").await?;
    let _http = tiruan_satu_sehat();

    app.post(format!("/bridging/{kunjungan}/sinkron"))
        .acting_as(&pengguna)
        .await
        .assert_redirect();
    app.post(format!("/bridging/{kunjungan}/sinkron"))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Satu Sehat untuk REG-PANEL-2: selesai, selesai");

    let antrean = app::modules::bridging::KemkesSinkron::query()
        .filter(app::modules::bridging::KemkesSinkron::kunci_lokal.eq(format!("kunjungan:{kunjungan}")))
        .get()
        .await?;
    assert_eq!(antrean.len(), 1, "entri kunjungan idempoten");
    assert_eq!(antrean[0].status_request, "selesai");

    Ok(())
}

/// Kunjungan tanpa pasien tetap bisa disinkronkan: hanya Encounter yang diantrikan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_bridging_kunjungan_tanpa_pasien(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("kunjungan-tanpa-pasien@example.com").await?;
    let (poli, dokter, penjamin) = dukungan::induk_kunjungan().await?;
    let kunjungan = create!(app::modules::pendaftaran::Pendaftaran {
        tanggal_kujungan: "2026-12-11 09:00:00".to_owned(),
        nomor_rm: "RM-UJI".to_owned(),
        nomor_register: "REG-PANEL-3".to_owned(),
        poli_id: Some(poli),
        dokter_id: Some(dokter),
        Penjamin: Some(penjamin),
        final_hasil: true,
    })
    .await?
    .id;

    let _http = tiruan_satu_sehat();
    app.post(format!("/bridging/{kunjungan}/sinkron"))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Satu Sehat untuk REG-PANEL-3: selesai");

    let antrean = app::modules::bridging::KemkesSinkron::query()
        .filter(app::modules::bridging::KemkesSinkron::kunci_lokal.eq(format!("kunjungan:{kunjungan}")))
        .get()
        .await?;
    assert_eq!(antrean.len(), 1);
    assert_eq!(antrean[0].resource, "Encounter");

    Ok(())
}

/// Sinkron kunjungan yang tidak ada menjawab flash galat; tanggal tak sah menghasilkan daftar
/// kosong, bukan galat, seperti `whereDate` aplikasi lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_bridging_kunjungan_tidak_ada(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("kunjungan-gagal@example.com").await?;

    app.post("/bridging/99999999/sinkron")
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("error", "Kunjungan tidak ditemukan.");

    let kosong = app.get("/bridging?tanggal=bukan-tanggal").acting_as(&pengguna).await;
    kosong.assert_ok().assert_inertia().equals("daftar.total", 0);

    Ok(())
}

/// Panel ditolak tanpa salah satu izin view-nya (sep.view atau bridging_satusehat.view).
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_bridging_kunjungan_tanpa_izin(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::tanpa_peran("kunjungan-tanpa-izin@example.com").await?;

    app.get("/bridging").acting_as(&pengguna).await.assert_forbidden();

    Ok(())
}
