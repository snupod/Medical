//! Test proses `program_kesehatan_surveilans`: master penyakit, laporan mingguan, alert KLB.

use app::modules::program_kesehatan::{StpLaporan, StpPenyakit};
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Master penyakit tersimpan; laporan di bawah ambang tidak menandai KLB.
#[laravel::test(app = aplikasi_uji)]
async fn alur_program_kesehatan_surveilans(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-survei@example.com").await?;
    app.post("/prog/surveilans/penyakit")
        .acting_as(&pengguna)
        .from("/prog/surveilans")
        .form(json!({ "kode": "A90", "nama": "DBD", "kategori": "tular vektor", "klb_ambang": "3" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Penyakit surveilans berhasil ditambahkan.");
    let penyakit = StpPenyakit::query().first().await?.expect("penyakit ada");

    app.post("/prog/surveilans")
        .acting_as(&pengguna)
        .from("/prog/surveilans")
        .form(json!({
            "penyakit_id": penyakit.id.to_string(), "tahun": "2026", "minggu_ke": "49",
            "suspek": "10", "konfirmasi": "2",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Laporan mingguan berhasil dicatat.");
    let laporan = StpLaporan::query().first().await?.expect("laporan ada");
    assert!(!laporan.klb, "di bawah ambang 3 tidak KLB");

    app.get("/prog/surveilans")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    Ok(())
}

/// Konfirmasi mencapai ambang menandai KLB; alert menampilkan laporan KLB minggu itu.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_program_kesehatan_surveilans_klb(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-survei-klb@example.com").await?;
    let penyakit_id = super::dukungan::penyakit("A80", "Polio", "tular tinja", 1).await?;
    app.post("/prog/surveilans")
        .acting_as(&pengguna)
        .from("/prog/surveilans")
        .form(json!({ "penyakit_id": penyakit_id.to_string(), "tahun": "2026", "minggu_ke": "50", "konfirmasi": "5" }))
        .await
        .assert_redirect();
    assert!(StpLaporan::query().first().await?.expect("laporan ada").klb);

    app.get("/prog/surveilans/alert?tahun=2026&minggu=50")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("alerts", 1);
    Ok(())
}

/// Minggu di luar 1-53 ditolak; kode penyakit ganda ditolak; laporan ulang bersifat idempoten.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_program_kesehatan_surveilans_minggu_dan_kode(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-survei-gagal@example.com").await?;
    app.post("/prog/surveilans/penyakit")
        .acting_as(&pengguna)
        .from("/prog/surveilans")
        .form(json!({ "kode": "A91", "nama": "DBD Varian", "kategori": "tular vektor" }))
        .await
        .assert_redirect();
    let penyakit_id = StpPenyakit::query()
        .first()
        .await?
        .expect("penyakit ada")
        .id
        .to_string();
    app.post("/prog/surveilans/penyakit")
        .acting_as(&pengguna)
        .from("/prog/surveilans")
        .form(json!({ "kode": "A91", "nama": "Ganda", "kategori": "lain" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Kode penyakit A91 sudah terdaftar.");
    app.post("/prog/surveilans")
        .acting_as(&pengguna)
        .from("/prog/surveilans")
        .form(json!({ "penyakit_id": penyakit_id, "tahun": "2026", "minggu_ke": "54" }))
        .await
        .assert_redirect_back_with_errors(&["minggu_ke"]);

    app.post("/prog/surveilans")
        .acting_as(&pengguna)
        .from("/prog/surveilans")
        .form(json!({ "penyakit_id": penyakit_id, "tahun": "2026", "minggu_ke": "49", "suspek": "1" }))
        .await
        .assert_redirect();
    app.post("/prog/surveilans")
        .acting_as(&pengguna)
        .from("/prog/surveilans")
        .form(json!({ "penyakit_id": penyakit_id, "tahun": "2026", "minggu_ke": "49", "suspek": "7" }))
        .await
        .assert_redirect();
    assert_eq!(
        StpLaporan::query().count().await?,
        1,
        "laporan ulang memperbarui, bukan menambah"
    );
    Ok(())
}

/// Tanpa izin `surveilans.create` ditolak 403; tanpa peringatan pada alur yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_program_kesehatan_surveilans_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("prog-survei-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Kasir", "prog-survei-kasir@example.com").await?;
    app.post("/prog/surveilans/penyakit")
        .acting_as(&perawat)
        .form(json!({ "kode": "B01", "nama": "Varicella", "kategori": "air" }))
        .await
        .assert_forbidden();

    let pengguna = siapkan("prog-survei-hening@example.com").await?;
    let penyakit_id = super::dukungan::penyakit("B02", "Herpes", "air", 1).await?;
    app.post("/prog/surveilans")
        .acting_as(&pengguna)
        .from("/prog/surveilans")
        .form(json!({ "penyakit_id": penyakit_id.to_string(), "tahun": "2026", "minggu_ke": "48" }))
        .await
        .assert_redirect();
    assert_eq!(StpLaporan::query().count().await?, 1);
    Ok(())
}
