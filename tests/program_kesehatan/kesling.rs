//! Test proses `program_kesehatan_kesling`: pemeriksaan kesehatan lingkungan.

use app::modules::program_kesehatan::KeslingPemeriksaan;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Pemeriksaan tersimpan beserta snapshot petugasnya dan tampil di halamannya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_program_kesehatan_kesling(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-kesling@example.com").await?;
    let petugas_id = app::testing::id_staff_dengan_peran("Admin", "prog-kesling-petugas@example.com")
        .await?
        .to_string();
    app.post("/prog/kesling")
        .acting_as(&pengguna)
        .from("/prog/kesling")
        .form(json!({
            "jenis": "air", "lokasi": "Sumur Desa Sukamaju", "tanggal": "2026-12-09",
            "hasil": "baik", "petugas_id": petugas_id,
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Pemeriksaan kesling berhasil dicatat.");

    let pemeriksaan = KeslingPemeriksaan::query()
        .filter(KeslingPemeriksaan::lokasi.eq("Sumur Desa Sukamaju"))
        .first()
        .await?
        .expect("pemeriksaan ada");
    assert!(
        pemeriksaan.petugas.as_deref().is_some_and(|p| !p.is_empty()),
        "petugas ikut master pegawai"
    );
    assert!(pemeriksaan.petugas_id.is_some());

    app.get("/prog/kesling")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    Ok(())
}

/// Tanpa pegawai, petugas mengikuti teks form.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_program_kesehatan_kesling_petugas_teks(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-kesling-teks@example.com").await?;
    app.post("/prog/kesling")
        .acting_as(&pengguna)
        .from("/prog/kesling")
        .form(json!({
            "jenis": "jamban", "lokasi": "Pasar Sidoarjo", "tanggal": "2026-12-08",
            "hasil": "cukup", "petugas": "Petugas Saniter",
        }))
        .await
        .assert_redirect();
    let pemeriksaan = KeslingPemeriksaan::query()
        .filter(KeslingPemeriksaan::lokasi.eq("Pasar Sidoarjo"))
        .first()
        .await?
        .expect("pemeriksaan ada");
    assert_eq!(pemeriksaan.petugas.as_deref(), Some("Petugas Saniter"));
    assert_eq!(pemeriksaan.petugas_id, None);
    Ok(())
}

/// Jenis dan hasil di luar daftar ditolak; tanpa lokasi ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_program_kesehatan_kesling_masukan(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-kesling-gagal@example.com").await?;
    app.post("/prog/kesling")
        .acting_as(&pengguna)
        .from("/prog/kesling")
        .form(json!({ "jenis": "sampah", "lokasi": "Lokasi", "tanggal": "2026-12-09", "hasil": "baik" }))
        .await
        .assert_redirect_back_with_errors(&["jenis"]);
    app.post("/prog/kesling")
        .acting_as(&pengguna)
        .from("/prog/kesling")
        .form(json!({ "jenis": "limbah", "lokasi": "Lokasi", "tanggal": "2026-12-09", "hasil": "hancur" }))
        .await
        .assert_redirect_back_with_errors(&["hasil"]);
    app.post("/prog/kesling")
        .acting_as(&pengguna)
        .from("/prog/kesling")
        .form(json!({ "jenis": "vektor", "tanggal": "2026-12-09", "hasil": "kurang" }))
        .await
        .assert_redirect_back_with_errors(&["lokasi"]);
    assert!(KeslingPemeriksaan::query().first().await?.is_none());
    Ok(())
}

/// Tanpa izin `kesling.create` ditolak 403; tanpa peringatan pada alur yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_program_kesehatan_kesling_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("prog-kesling-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "prog-kesling-perawat@example.com").await?;
    app.post("/prog/kesling")
        .acting_as(&perawat)
        .form(json!({ "jenis": "air", "lokasi": "L", "tanggal": "2026-12-09", "hasil": "baik" }))
        .await
        .assert_forbidden();

    let pengguna = siapkan("prog-kesling-hening@example.com").await?;
    app.post("/prog/kesling")
        .acting_as(&pengguna)
        .from("/prog/kesling")
        .form(json!({ "jenis": "vektor", "lokasi": "Rumah 12", "tanggal": "2026-12-09", "hasil": "kurang" }))
        .await
        .assert_redirect();
    assert_eq!(KeslingPemeriksaan::query().count().await?, 1);
    Ok(())
}
