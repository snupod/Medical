//! Test proses `bridging_kemkes_laporan`: susun antrean periode dan kirim statusnya.

use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: susun antrean sirs periode, kirim tanpa konfigurasi menjadi menunggu, dan
/// halaman integrasi menampilkannya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn alur_bridging_kemkes_laporan(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    let pengguna = dukungan::bridging("kemkes-alur@example.com").await?;

    app.post("/integrasi/satu-sehat/antrean")
        .acting_as(&pengguna)
        .json(json!({
            "sistem": "sirs",
            "jenis": "RL1",
            "periode_awal": "2026-12-01",
            "payload": { "jenis": "RL1" }
        }))
        .await
        .assert_redirect();

    // Susun ulang periode yang sama tidak menggandakan baris.
    app.post("/integrasi/satu-sehat/antrean")
        .acting_as(&pengguna)
        .json(json!({
            "sistem": "sirs",
            "jenis": "RL1",
            "periode_awal": "2026-12-01",
            "payload": { "jenis": "RL1", "v": 2 }
        }))
        .await
        .assert_redirect();

    // Tersaring jenis dan periode: database test dipakai ulang antar-test, jadi hitungan
    // total tabel tidak bisa dipatok.
    let rl1 = app::modules::bridging::KemkesLaporanAntrean::query()
        .filter(app::modules::bridging::KemkesLaporanAntrean::jenis.eq("RL1"))
        .filter(app::modules::bridging::KemkesLaporanAntrean::periode_awal.eq(jiff::civil::date(2026, 12, 1)))
        .get()
        .await?;
    assert_eq!(rl1.len(), 1, "susun ulang tidak menggandakan baris");

    // Tanpa KEMKES_SIRS_URL, kirim berhenti pada status menunggu.
    unsafe { std::env::remove_var("KEMKES_SIRS_URL") };
    let antrean = app::modules::bridging::KemkesLaporanAntrean::query()
        .first()
        .await?
        .expect("antrean ada");
    let hasil = app::modules::bridging::kirim_laporan_kemkes(
        Some(&app::kernel::pelaku::Pelaku {
            nama: "Petugas Uji".to_owned(),
        }),
        antrean,
    )
    .await
    .expect("antrean diproses");
    assert_eq!(hasil.status_request, "menunggu");

    let halaman = app.get("/integrasi/satu-sehat").acting_as(&pengguna).await;
    halaman.assert_ok().assert_inertia().has("antrean").has("token");

    Ok(())
}

/// Sistem tak dikenal ditolak; kirim dengan konfigurasi menjadi terkirim.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn sukses_bridging_kemkes_laporan_kirim_sukses(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    let pengguna = dukungan::bridging("kemkes-kirim@example.com").await?;

    app.post("/integrasi/satu-sehat/antrean")
        .acting_as(&pengguna)
        .json(json!({ "sistem": "tidak_kenal", "jenis": "RL1", "periode_awal": "2026-12-01" }))
        .await
        .assert_status(422);

    // Antrean sendiri yang dikirim test ini (database test tidak berbagi antar-test).
    app.post("/integrasi/satu-sehat/antrean")
        .acting_as(&pengguna)
        .json(json!({
            "sistem": "sirs",
            "jenis": "RL1",
            "periode_awal": "2026-12-01",
            "payload": { "jenis": "RL1" }
        }))
        .await
        .assert_redirect();

    unsafe { std::env::set_var("KEMKES_SIRS_URL", "https://sirs-uji.example.com/api") };
    let _http = client::fake().with("sirs-uji.example.com/*", json!({ "status": "ok" }));

    let antrean = app::modules::bridging::KemkesLaporanAntrean::query()
        .order_by(app::modules::bridging::KemkesLaporanAntrean::id.desc())
        .first()
        .await?
        .expect("antrean ada");
    let hasil = app::modules::bridging::kirim_laporan_kemkes(
        Some(&app::kernel::pelaku::Pelaku {
            nama: "Petugas Uji".to_owned(),
        }),
        antrean,
    )
    .await
    .expect("antrean terkirim");
    assert_eq!(hasil.status_request, "terkirim");

    Ok(())
}

/// Kirim antrean tanpa payload ditolak.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn gagal_bridging_kemkes_laporan_tanpa_payload(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    let pengguna = dukungan::bridging("kemkes-gagal@example.com").await?;

    app.post("/integrasi/satu-sehat/antrean")
        .acting_as(&pengguna)
        .json(json!({ "sistem": "sitb", "jenis": "TB", "periode_awal": "2026-12-01" }))
        .await
        .assert_redirect();

    unsafe { std::env::set_var("KEMKES_SIRS_URL", "https://sirs-uji.example.com/api") };
    let antrean = app::modules::bridging::KemkesLaporanAntrean::query()
        .order_by(app::modules::bridging::KemkesLaporanAntrean::id.desc())
        .first()
        .await?
        .expect("antrean ada");

    let galat = app::modules::bridging::kirim_laporan_kemkes(
        Some(&app::kernel::pelaku::Pelaku {
            nama: "Petugas Uji".to_owned(),
        }),
        antrean,
    )
    .await
    .expect_err("tanpa payload");
    assert_eq!(galat.pesan, "Antrean tanpa payload tidak dapat dikirim.");

    Ok(())
}

/// Halaman antrean ditolak tanpa izin.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_bridging_kemkes_laporan_tanpa_izin(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::tanpa_peran("kemkes-tanpa-izin@example.com").await?;

    app.get("/integrasi/satu-sehat")
        .acting_as(&pengguna)
        .await
        .assert_forbidden();

    Ok(())
}

/// RL 4a (operasi): antrean tersusun untuk periode terpilih dengan payload baris dari modul
/// `pelayanan`; menyusun ulang periode yang sama tidak menggandakan baris.
#[laravel::test(app = aplikasi_uji)]
async fn alur_bridging_kemkes_laporan_rl4a(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("kemkes-rl4a@example.com").await?;

    for _ in 0..2 {
        app.post("/integrasi/satu-sehat/antrean/rl4")
            .acting_as(&pengguna)
            .json(json!({ "jenis": "rl4a", "dari": "2026-12-01", "sampai": "2026-12-31" }))
            .await
            .assert_redirect()
            .assert_session_has("success", "Antrean rl4a periode 2026-12-01–2026-12-31 disusun.");
    }

    let rl4a = app::modules::bridging::KemkesLaporanAntrean::query()
        .filter(app::modules::bridging::KemkesLaporanAntrean::jenis.eq("RL4a"))
        .filter(app::modules::bridging::KemkesLaporanAntrean::periode_awal.eq(jiff::civil::date(2026, 12, 1)))
        .get()
        .await?;
    assert_eq!(rl4a.len(), 1, "antrean RL4a idempoten");
    assert_eq!(rl4a[0].sistem, "sirs");
    assert_eq!(rl4a[0].status_request, "menunggu");
    let payload = rl4a[0].payload.clone().expect("payload ada");
    assert_eq!(payload["jenis"], "RL4a");
    assert_eq!(payload["periode"]["dari"], "2026-12-01");
    assert_eq!(payload["periode"]["sampai"], "2026-12-31");
    assert!(payload["baris"].is_array(), "baris dari pelayanan::rl4_operasi");

    Ok(())
}

/// RL 4b (kelahiran): sama untuk periode kelahiran, baris dari `pelayanan::rl4_kelahiran`.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_bridging_kemkes_laporan_rl4b(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("kemkes-rl4b@example.com").await?;

    app.post("/integrasi/satu-sehat/antrean/rl4")
        .acting_as(&pengguna)
        .json(json!({ "jenis": "rl4b", "dari": "2026-11-01", "sampai": "2026-11-30" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Antrean rl4b periode 2026-11-01–2026-11-30 disusun.");

    let rl4b = app::modules::bridging::KemkesLaporanAntrean::query()
        .filter(app::modules::bridging::KemkesLaporanAntrean::jenis.eq("RL4b"))
        .filter(app::modules::bridging::KemkesLaporanAntrean::periode_awal.eq(jiff::civil::date(2026, 11, 1)))
        .first()
        .await?
        .expect("antrean RL4b ada");
    assert_eq!(rl4b.sistem, "sirs");
    let payload = rl4b.payload.expect("payload ada");
    assert_eq!(payload["jenis"], "RL4b");
    assert!(payload["baris"].is_array(), "baris dari pelayanan::rl4_kelahiran");

    Ok(())
}

/// Jenis RL 4 yang tidak dikenal ditolak dengan pesan jelas, tanpa menulis baris.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_bridging_kemkes_laporan_rl4_jenis_tak_kenal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("kemkes-rl9@example.com").await?;

    app.post("/integrasi/satu-sehat/antrean/rl4")
        .acting_as(&pengguna)
        .json(json!({ "jenis": "rl9", "dari": "2026-12-01", "sampai": "2026-12-31" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Jenis RL 4 `rl9` tidak dikenal; yang sah rl4a dan rl4b.");

    let rl9 = app::modules::bridging::KemkesLaporanAntrean::query()
        .filter(app::modules::bridging::KemkesLaporanAntrean::jenis.eq("rl9"))
        .get()
        .await?;
    assert!(rl9.is_empty());

    Ok(())
}

/// Periode yang bukan tanggal ditolak pada field awalnya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_bridging_kemkes_laporan_rl4_periode_tak_sah(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("kemkes-rl4-salah-tanggal@example.com").await?;

    app.post("/integrasi/satu-sehat/antrean/rl4")
        .acting_as(&pengguna)
        .json(json!({ "jenis": "rl4a", "dari": "bukan-tanggal", "sampai": "2026-12-31" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Periode awal harus berbentuk YYYY-MM-DD.");

    Ok(())
}
