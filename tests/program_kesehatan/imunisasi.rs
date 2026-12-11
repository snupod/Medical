//! Test proses `program_kesehatan_imunisasi`: riwayat vaksin dan jadwal IDAI.

use app::modules::program_kesehatan::{ImunisasiJadwal, ImunisasiRiwayat};
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{pasien, siapkan};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

fn form_riwayat(pasien_id: i64) -> serde_json::Value {
    json!({ "pasien_id": pasien_id.to_string(), "vaksin": "HB-0", "dosis_ke": "1", "tanggal": "2026-12-09", "tempat": "Posyandu" })
}

/// Riwayat tersalin dari master pasien; halaman menampilkan riwayat dan jadwal.
#[laravel::test(app = aplikasi_uji)]
async fn alur_program_kesehatan_imunisasi(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-imunisasi@example.com").await?;
    let pasien_id = pasien("Anak Vaksin").await?;
    app.post("/prog/imunisasi")
        .acting_as(&pengguna)
        .from("/prog/imunisasi")
        .form(form_riwayat(pasien_id))
        .await
        .assert_redirect()
        .assert_session_has("success", "Riwayat imunisasi berhasil dicatat.");
    let riwayat = ImunisasiRiwayat::query().first().await?.expect("riwayat ada");
    assert_eq!(riwayat.nama_pasien.as_deref(), Some("Anak Vaksin"));

    app.get("/prog/imunisasi")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    Ok(())
}

/// Jadwal IDAI ditambahkan beserta usia minimalnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_program_kesehatan_imunisasi_jadwal(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-imunisasi-jadwal@example.com").await?;
    app.post("/prog/imunisasi/jadwal")
        .acting_as(&pengguna)
        .from("/prog/imunisasi")
        .form(json!({ "vaksin": "MR", "dosis_ke": "1", "usia_bulan_min": "9", "keterangan": "IDAI 2024" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Jadwal imunisasi berhasil ditambahkan.");
    let jadwal = ImunisasiJadwal::query().first().await?.expect("jadwal ada");
    assert_eq!((jadwal.vaksin.as_str(), jadwal.usia_bulan_min), ("MR", 9));
    Ok(())
}

/// Dosis ganda pada pasien yang sama ditolak; jadwal vaksin+dosis yang sama ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_program_kesehatan_imunisasi_dosis_ganda(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("prog-imunisasi-ganda@example.com").await?;
    let pasien_id = pasien("Anak Ganda").await?;
    app.post("/prog/imunisasi")
        .acting_as(&pengguna)
        .from("/prog/imunisasi")
        .form(form_riwayat(pasien_id))
        .await
        .assert_redirect();
    app.post("/prog/imunisasi")
        .acting_as(&pengguna)
        .from("/prog/imunisasi")
        .form(form_riwayat(pasien_id))
        .await
        .assert_redirect()
        .assert_session_has("error", "Dosis vaksin ini sudah tercatat untuk pasien tersebut.");
    app.post("/prog/imunisasi/jadwal")
        .acting_as(&pengguna)
        .from("/prog/imunisasi")
        .form(json!({ "vaksin": "HB-0", "dosis_ke": "1", "usia_bulan_min": "0" }))
        .await
        .assert_redirect();
    app.post("/prog/imunisasi/jadwal")
        .acting_as(&pengguna)
        .from("/prog/imunisasi")
        .form(json!({ "vaksin": "HB-0", "dosis_ke": "1", "usia_bulan_min": "0" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Jadwal vaksin dan dosis tersebut sudah ada.");
    assert_eq!(ImunisasiRiwayat::query().count().await?, 1);
    Ok(())
}

/// Tanpa izin `imunisasi.create` ditolak 403; tanpa peringatan pada alur yang sah.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_program_kesehatan_imunisasi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("prog-imunisasi-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Kasir", "prog-imunisasi-kasir@example.com").await?;
    app.post("/prog/imunisasi")
        .acting_as(&perawat)
        .form(form_riwayat(1))
        .await
        .assert_forbidden();

    let pengguna = siapkan("prog-imunisasi-hening@example.com").await?;
    let pasien_id = pasien("Anak Hening").await?;
    app.post("/prog/imunisasi")
        .acting_as(&pengguna)
        .from("/prog/imunisasi")
        .form(form_riwayat(pasien_id))
        .await
        .assert_redirect();
    assert_eq!(ImunisasiRiwayat::query().count().await?, 1);
    Ok(())
}
