//! Test proses `pelayanan_visite`: pencatatan visite dokter, penyelesaian, dan pembatalan.

use laravel::testing::prelude::*;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: visite dicatat (terjadwal), ditandai selesai, dan visite lain dibatalkan; id
/// diambil dari database, bukan diandaikan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_pelayanan_visite(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-visite-alur@example.com").await?;
    let id_dokter = dukungan::buat_dokter("dr. Uji").await?;
    let isi = [
        ("dokter_id", id_dokter.to_string()),
        ("pasien_id", "5001".to_owned()),
        ("pendaftaran_id", "9001".to_owned()),
        ("tanggal", "2026-12-10".to_owned()),
        ("jam", "09:00".to_owned()),
        ("catatan", "visite pagi".to_owned()),
    ];
    app.post("/visite")
        .acting_as(&pengguna)
        .form(isi)
        .await
        .assert_redirect()
        .assert_session_has("success", "Visite berhasil dicatat.");

    let daftar = app.get("/visite").acting_as(&pengguna).await;
    daftar
        .assert_ok()
        .assert_inertia()
        .has_count("daftar.data", 1)
        .equals("daftar.data.0.status", "terjadwal")
        .equals("daftar.data.0.dokter", "dr. Uji");

    let id = app::modules::pelayanan::Visite::query()
        .order_by(app::modules::pelayanan::Visite::id.desc())
        .first()
        .await?
        .expect("visite tersimpan")
        .id;

    app.post(format!("/visite/{id}/selesai"))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Visite ditandai selesai.");

    app.post("/visite")
        .acting_as(&pengguna)
        .form([
            ("dokter_id", id_dokter.to_string()),
            ("tanggal", "2026-12-11".to_owned()),
            ("catatan", "visite sore".to_owned()),
        ])
        .await
        .assert_redirect();
    let kedua = app::modules::pelayanan::Visite::query()
        .filter(app::modules::pelayanan::Visite::tanggal.eq(jiff::civil::date(2026, 12, 11)))
        .first()
        .await?
        .expect("visite kedua tersimpan")
        .id;
    app.post(format!("/visite/{kedua}/batal"))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Visite dibatalkan.");

    Ok(())
}

/// Visite dua kali pada dokter, tanggal, dan pendaftaran yang sama ditolak dengan pesan lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_visite_duplikat(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-visite-gagal@example.com").await?;
    let id_dokter = dukungan::buat_dokter("dr. Uji").await?;
    let isi = [
        ("dokter_id", id_dokter.to_string()),
        ("pendaftaran_id", "9001".to_owned()),
        ("tanggal", "2026-12-10".to_owned()),
    ];
    let isi_kedua = isi.clone();

    app.post("/visite")
        .acting_as(&pengguna)
        .form(isi)
        .await
        .assert_redirect();
    app.post("/visite")
        .acting_as(&pengguna)
        .form(isi_kedua)
        .await
        .assert_redirect()
        .assert_session_has(
            "error",
            "Visite dokter tersebut sudah terjadwal pada tanggal dan pendaftaran yang sama.",
        );

    Ok(())
}

/// Selesai dan batal hanya berlaku dari status terjadwal.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_visite_bukan_terjadwal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-visite-peringatan@example.com").await?;
    let id_dokter = dukungan::buat_dokter("dr. Uji").await?;

    app.post("/visite")
        .acting_as(&pengguna)
        .form([
            ("dokter_id", id_dokter.to_string()),
            ("tanggal", "2026-12-10".to_owned()),
        ])
        .await
        .assert_redirect();
    let id = app::modules::pelayanan::Visite::query()
        .order_by(app::modules::pelayanan::Visite::id.desc())
        .first()
        .await?
        .expect("visite tersimpan")
        .id;

    app.post(format!("/visite/{id}/selesai"))
        .acting_as(&pengguna)
        .await
        .assert_redirect();
    app.post(format!("/visite/{id}/selesai"))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("error", "Hanya visite berstatus terjadwal yang dapat diselesaikan.");
    app.post(format!("/visite/{id}/batal"))
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("error", "Hanya visite berstatus terjadwal yang dapat dibatalkan.");

    Ok(())
}

/// Halaman daftar saring tanggal: visite tanggal lain tidak tampil.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_visite_saring_tanggal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-visite-saring@example.com").await?;
    let id_dokter = dukungan::buat_dokter("dr. Uji").await?;

    app.post("/visite")
        .acting_as(&pengguna)
        .form([
            ("dokter_id", id_dokter.to_string()),
            ("tanggal", "2026-12-10".to_owned()),
        ])
        .await
        .assert_redirect();
    app.post("/visite")
        .acting_as(&pengguna)
        .form([
            ("dokter_id", id_dokter.to_string()),
            ("tanggal", "2026-12-11".to_owned()),
        ])
        .await
        .assert_redirect();

    let daftar = app.get("/visite?tanggal=2026-12-10").acting_as(&pengguna).await;
    daftar
        .assert_ok()
        .assert_inertia()
        .has_count("daftar.data", 1)
        .equals("daftar.data.0.tanggal", "2026-12-10");

    Ok(())
}
