//! Test proses `bridging_satusehat`: token cache di kunci token dan antrean pasien.

use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: antrikan pasien, kirim lewat HTTP tiruan, dan statusnya selesai.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn alur_bridging_satusehat(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    let pengguna = dukungan::bridging("satusehat-alur@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna, "Pasien Sehat Uji", "0002742905000999").await?;

    app.post("/integrasi/satu-sehat/pasien")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Pasien diantrikan untuk sinkronisasi Satu Sehat.");

    // Antrean idempoten: antrikan lagi tidak menggandakan baris.
    app.post("/integrasi/satu-sehat/pasien")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id }))
        .await
        .assert_redirect();

    // Tersaring kunci: database test dipakai ulang antar-test, jadi hitungan total tabel
    // tidak bisa dipatok.
    let antrean_pasien = app::modules::bridging::KemkesSinkron::query()
        .filter(app::modules::bridging::KemkesSinkron::resource.eq("Patient"))
        .filter(app::modules::bridging::KemkesSinkron::kunci_lokal.eq(format!("pasien:{}", pasien.id)))
        .get()
        .await?;
    assert_eq!(antrean_pasien.len(), 1, "pasien diantrikan idempoten");

    // Token OAuth di tiruan lalu kirim antrean ke endpoint FHIR tiruan.
    let http = client::fake()
        .with(
            "satusehat-token*",
            json!({ "access_token": "token-uji", "expires_in": 3600 }),
        )
        .with("api-satusehat-stg.kemkes.go.id/*", json!({ "id": "pasien-uji-1" }));
    unsafe { std::env::set_var("SATUSEHAT_AUTH_URL", "https://satusehat-token.example.com/oauth2") };
    unsafe { std::env::set_var("SATUSEHAT_CLIENT_ID", "client-uji") };
    unsafe { std::env::set_var("SATUSEHAT_CLIENT_SECRET", "secret-uji") };

    // Pengiriman lewat aksi modul; halaman antrean menampilkan statusnya.
    let antrean = app::modules::bridging::KemkesSinkron::query()
        .first()
        .await?
        .expect("antrean ada");
    let hasil = app::modules::bridging::kirim_antrean(
        Some(&app::kernel::pelaku::Pelaku {
            nama: "Petugas Uji".to_owned(),
        }),
        antrean,
    )
    .await
    .expect("antrean terkirim");
    assert_eq!(hasil.status_request, "selesai");
    assert_eq!(hasil.ref_id.as_deref(), Some("pasien-uji-1"));
    http.assert_sent_count(2);

    // Token tersimpan pada kunci token untuk dipakai ulang.
    let kunci = app::modules::bridging::KunciToken::query()
        .filter(app::modules::bridging::KunciToken::sistem.eq("satusehat"))
        .first()
        .await?
        .expect("kunci token ada");
    assert_eq!(kunci.access_token.as_deref(), Some("token-uji"));

    Ok(())
}

/// Token dipakai ulang selama masih berlaku, tanpa panggil OAuth kedua.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn sukses_bridging_satusehat_token_dipakai_ulang(_app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    let http = client::fake().with(
        "satusehat-token*",
        json!({ "access_token": "token-kesatu", "expires_in": 3600 }),
    );
    unsafe { std::env::set_var("SATUSEHAT_AUTH_URL", "https://satusehat-token.example.com/oauth2") };
    unsafe { std::env::set_var("SATUSEHAT_CLIENT_ID", "client-uji") };
    unsafe { std::env::set_var("SATUSEHAT_CLIENT_SECRET", "secret-uji") };

    let pertama = app::modules::bridging::token_satusehat().await?;
    let kedua = app::modules::bridging::token_satusehat().await?;
    assert_eq!(pertama, kedua);
    http.assert_sent_count(1);

    Ok(())
}

/// Kredensial Satu Sehat yang belum lengkap menggagalkan pembaharuan token dengan pesan lama.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn gagal_bridging_satusehat_kredensial_kurang(_app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    unsafe { std::env::remove_var("SATUSEHAT_AUTH_URL") };

    let galat = app::modules::bridging::token_satusehat()
        .await
        .expect_err("kredensial kurang");
    assert_eq!(
        galat.pesan,
        "Konfigurasi Satu Sehat belum lengkap. Isi auth_url, client_id, dan client_secret."
    );

    Ok(())
}

/// Antrean yang sudah terkirim tidak menggandakan pemeriksaan; payload pasien terbentuk.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn peringatan_bridging_satusehat_payload_pasien(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    let pengguna = dukungan::bridging("satusehat-payload@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna, "Pasien Payload", "0002742905000777").await?;

    let antrean = app::modules::bridging::antri_pasien(&pasien).await?;
    let payload = antrean.payload.expect("payload ada");
    assert_eq!(payload["resourceType"], "Patient");
    assert_eq!(payload["name"][0]["text"], "Pasien Payload");
    assert_eq!(payload["gender"], "male");

    Ok(())
}
