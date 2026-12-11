//! Test pendengar PCare: fungsi listener dipanggil langsung dengan event yang dibangun manual
//! (bukan menunggu dispatch), transport di-tiruan, dan jejak yang tercatat diverifikasi.

use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::modules::akses::User;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Kredensial VClaim pada kredensial pengaturan; URL dipakai pola tiruan HTTP. Bentuk
/// masukannya sama dengan test `pencarian.rs`.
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

/// Kunjungan panel lengkap untuk satu nomor register; kembalikan nomornya.
async fn kunjungan_antrean(app: &Application, pengguna: &User, nomor: &str) -> laravel::Result<String> {
    let pasien = dukungan::pasien(app, pengguna, &format!("Pasien Antrean {nomor}"), "0002742905000888").await?;
    let (poli, dokter, penjamin) = dukungan::induk_kunjungan().await?;
    dukungan::kunjungan_panel(pasien.id, nomor, "2026-12-11", "A-7", poli, dokter, penjamin).await?;

    Ok(nomor.to_owned())
}

/// Event antrian pelayanan manual atas nomor dan kejadian yang dipilih.
fn event(nomor: &str, kejadian: &str) -> laravel::event::Event<app::modules::pelayanan::AntrianPelayananDiperbarui> {
    laravel::event::Event::__new(std::sync::Arc::new(
        app::modules::pelayanan::AntrianPelayananDiperbarui {
            nomor_register: nomor.to_owned(),
            no_rawat: format!("{nomor}/26/12"),
            kejadian: kejadian.to_owned(),
        },
    ))
}

/// Jejak terakhir sistem Antrean PCare.
async fn jejak_terakhir() -> laravel::Result<app::modules::bridging::BridgingLog> {
    app::modules::bridging::BridgingLog::query()
        .filter(app::modules::bridging::BridgingLog::sistem.eq("bpjs-antrean-pcare"))
        .order_by(app::modules::bridging::BridgingLog::id.desc())
        .first()
        .await
        .map(|log| log.expect("jejak antrean ada"))
}

/// Alur: kejadian `dilayani` dikirim ke `antrean/panggil` lewat tiruan VClaim dan jejaknya
/// mencatat jawaban 200.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn alur_pendengar_pcare_dilayani(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    kredensial_vclaim().await?;
    let pengguna = dukungan::bridging("pcare-alur@example.com").await?;
    let nomor = kunjungan_antrean(&app, &pengguna, "REG-PCARE-1").await?;

    let http = client::fake().with(
        "vclaim-uji.example.com/antrean/*",
        json!({ "metadata": { "code": 200, "message": "ok" } }),
    );

    app::modules::bridging::antrian_pelayanan_diperbarui(event(&nomor, "dilayani")).await;

    let log = jejak_terakhir().await?;
    assert_eq!(log.sistem, "bpjs-antrean-pcare");
    assert!(
        log.endpoint.as_deref().is_some_and(|e| e.ends_with("antrean/panggil")),
        "endpoint jejak jalur antrean/panggil"
    );
    assert_eq!(log.kode_http, Some(200));
    assert!(log.response.is_some());
    http.assert_sent_count(1);

    Ok(())
}

/// Pemetaan kejadian menjadi status PCare mengikuti aplikasi lama.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendengar_pcare_pemetaan_status(_app: Application) {
    assert_eq!(app::modules::bridging::status_pcare("hadir"), Some(1));
    assert_eq!(app::modules::bridging::status_pcare("selesai_perawat"), Some(1));
    assert_eq!(app::modules::bridging::status_pcare("dilayani"), Some(2));
    assert_eq!(app::modules::bridging::status_pcare("selesai_dokter"), Some(3));
    assert_eq!(app::modules::bridging::status_pcare("selesai_bidan"), Some(3));
    assert_eq!(app::modules::bridging::status_pcare("selesai_apotek"), None);
}

/// Tanpa kredensial: tidak ada yang dikirim, jejaknya menandai belum dikonfigurasi.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn gagal_pendengar_pcare_tanpa_kredensial(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    unsafe { std::env::remove_var("BPJS_VCLAIM_URL") };
    let pengguna = dukungan::bridging("pcare-gagal@example.com").await?;
    let nomor = kunjungan_antrean(&app, &pengguna, "REG-PCARE-2").await?;

    app::modules::bridging::antrian_pelayanan_diperbarui(event(&nomor, "selesai_dokter")).await;

    let log = jejak_terakhir().await?;
    assert_eq!(log.endpoint.as_deref(), Some("(belum dikonfigurasi)"));
    assert_eq!(log.kode_http, None);

    Ok(())
}

/// Kunjungan tidak ditemukan: jejak gagal tanpa pengiriman, alur klinik tetap lanjut.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn gagal_pendengar_pcare_kunjungan_hilang(_app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    kredensial_vclaim().await?;
    let _http = client::fake().with(
        "vclaim-uji.example.com/antrean/*",
        json!({ "metadata": { "code": 200, "message": "ok" } }),
    );

    app::modules::bridging::antrian_pelayanan_diperbarui(event("REG-PCARE-TAK-ADA", "dilayani")).await;

    let log = jejak_terakhir().await?;
    assert_eq!(log.kode_http, Some(0), "tidak ada pengiriman sungguhan");

    Ok(())
}

/// Kejadian di luar pemetaan tidak dikirim; jejaknya menandai dilewati.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn peringatan_pendengar_pcare_kejadian_tak_dipetakan(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    let pengguna = dukungan::bridging("pcare-lewati@example.com").await?;
    let nomor = kunjungan_antrean(&app, &pengguna, "REG-PCARE-3").await?;

    app::modules::bridging::antrian_pelayanan_diperbarui(event(&nomor, "selesai_apotek")).await;

    let log = jejak_terakhir().await?;
    assert_eq!(log.endpoint.as_deref(), Some("(tidak dikirim)"));

    Ok(())
}
