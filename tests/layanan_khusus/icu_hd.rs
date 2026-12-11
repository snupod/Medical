//! Test proses `layanan_khusus_icu_hd`: penilaian ICU dan jadwal hemodialisa.

use app::modules::layanan_khusus::{HdJadwal, IcuPenilaian};
use jiff::civil::Date;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

fn form_icu(pasien_id: i64, skor: i32) -> serde_json::Value {
    json!({ "pasien_id": pasien_id.to_string(), "tanggal": "2026-12-09", "skor": skor.to_string() })
}

fn form_hd(pasien_id: i64, sesi: i32) -> serde_json::Value {
    json!({ "pasien_id": pasien_id.to_string(), "tanggal": "2026-12-09", "sesi": sesi.to_string() })
}

/// Penilaian ICU dengan kategori server dan jadwal HD beserta penyelesaiannya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_layanan_khusus_icu_hd(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-icu@example.com").await?;
    let pasien_id = pasien().await?.to_string();

    app.post("/icu")
        .acting_as(&pengguna)
        .from("/icu")
        .form(form_icu(pasien_id.parse()?, 25))
        .await
        .assert_redirect()
        .assert_session_has("success", "Penilaian ICU berhasil disimpan.");
    let nilai = IcuPenilaian::query().first().await?.expect("penilaian ada");
    assert_eq!(nilai.kategori, "ringan");
    assert_eq!(nilai.nama_pasien.as_deref(), Some("Pasien ICU"), "snapshot pasien ikut");

    app.get("/icu").acting_as(&pengguna).await.assert_ok().assert_inertia();

    app.post("/hd")
        .acting_as(&pengguna)
        .from("/hd")
        .form(form_hd(pasien_id.parse()?, 1))
        .await
        .assert_redirect()
        .assert_session_has("success", "Jadwal HD berhasil dibuat.");
    let id = HdJadwal::query().first().await?.expect("jadwal ada").id;
    app.post(format!("/hd/{id}/selesai"))
        .acting_as(&pengguna)
        .from("/hd")
        .await
        .assert_redirect()
        .assert_session_has("success", "Jadwal HD ditandai selesai.");
    assert_eq!(HdJadwal::find(id).await?.expect("jadwal ada").status, "selesai");
    Ok(())
}

/// Ventilator dengan skor di bawah 40 ditolak; kategori sedang dan berat ikut benar.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_layanan_khusus_icu_hd_kategori(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-icu-kategori@example.com").await?;
    let pasien_id = pasien().await?;
    let mut inkonsisten = form_icu(pasien_id, 30);
    inkonsisten["ventilator"] = "1".into();
    app.post("/icu")
        .acting_as(&pengguna)
        .from("/icu")
        .form(inkonsisten)
        .await
        .assert_redirect()
        .assert_session_has("error", "Inkonsisten klinis: ventilator membutuhkan skor minimal 40.");

    app.post("/icu")
        .acting_as(&pengguna)
        .from("/icu")
        .form(form_icu(pasien_id, 70))
        .await
        .assert_redirect();
    app.post("/icu")
        .acting_as(&pengguna)
        .from("/icu")
        .form(form_icu(pasien_id, 90))
        .await
        .assert_redirect();
    let kategori: Vec<String> = IcuPenilaian::query()
        .get()
        .await?
        .into_iter()
        .map(|n| n.kategori)
        .collect();
    assert_eq!(kategori, vec!["sedang", "berat"]);
    Ok(())
}

/// Jadwal ganda pada pasien, tanggal, dan sesi yang sama ditolak; sesi di luar 1-3 ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_icu_hd_ganda(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-hd-ganda@example.com").await?;
    let pasien_id = pasien().await?.to_string();
    app.post("/hd")
        .acting_as(&pengguna)
        .from("/hd")
        .form(form_hd(pasien_id.parse()?, 1))
        .await
        .assert_redirect();
    app.post("/hd")
        .acting_as(&pengguna)
        .from("/hd")
        .form(form_hd(pasien_id.parse()?, 1))
        .await
        .assert_redirect()
        .assert_session_has(
            "error",
            "Jadwal HD ganda: pasien sudah terjadwal pada tanggal dan sesi tersebut.",
        );
    app.post("/hd")
        .acting_as(&pengguna)
        .from("/hd")
        .form(form_hd(pasien_id.parse()?, 4))
        .await
        .assert_redirect_back_with_errors(&["sesi"]);
    assert_eq!(HdJadwal::query().count().await?, 1);
    Ok(())
}

/// Pembatalan hanya dari status terjadwal; tanpa izin kelola ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_layanan_khusus_icu_hd_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("lk-icu-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "lk-icu-perawat@example.com").await?;
    app.post("/icu")
        .acting_as(&perawat)
        .form(form_icu(1, 50))
        .await
        .assert_forbidden();

    let pengguna = siapkan("lk-icu-hening@example.com").await?;
    let pasien_id = pasien().await?.to_string();
    app.post("/hd")
        .acting_as(&pengguna)
        .from("/hd")
        .form(form_hd(pasien_id.parse()?, 2))
        .await
        .assert_redirect();
    let id = HdJadwal::query().first().await?.expect("jadwal ada").id;
    app.post(format!("/hd/{id}/batal"))
        .acting_as(&pengguna)
        .from("/hd")
        .await
        .assert_redirect()
        .assert_session_has("success", "Jadwal HD dibatalkan.");
    app.post(format!("/hd/{id}/selesai"))
        .acting_as(&pengguna)
        .from("/hd")
        .await
        .assert_redirect()
        .assert_session_has("error", "Hanya jadwal terjadwal yang dapat diselesaikan.");
    let _ = Date::constant(2026, 12, 9);
    Ok(())
}

/// Satu pasien untuk test ICU/HD; id diambil dari database.
async fn pasien() -> laravel::Result<i64> {
    let nomor: i64 = laravel::db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .unwrap_or(0);
    Ok(laravel::model::create!(app::modules::pasien::Pasien {
        uuid: format!("uuid-icu-{nomor}"),
        no_rm: format!("{:06}", nomor + 1),
        nama: "Pasien ICU".to_owned(),
        kewarganegaraan: "wni".to_owned(),
    })
    .await?
    .id)
}
