//! Test proses `rawat_inap_rekonsiliasi`: layar rekonsiliasi obat tiga titik lewat kontrak
//! penyedianya.

use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{PerekamTiruan, kunjungan_contoh, siapkan};
use app::modules::rawat_inap::PerekamRekonsiliasi;

fn aplikasi_uji() -> Application {
    super::dukungan::aplikasi_uji()
}

/// Rekonsiliasi satu titik tersimpan lewat penyedianya beserta daftar obat dan catatannya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_rawat_inap_rekonsiliasi(app: Application) -> laravel::Result<()> {
    let (_master, pengguna) = siapkan("rekonsiliasi-alur@example.com").await?;
    let (_pasien, kunjungan) = kunjungan_contoh(&app, &pengguna, "Pasien Rekonsiliasi", "3501000000000038").await?;
    let perekam = PerekamTiruan::pasang(&app).await?;

    app.post("/rawat-inap/rekonsiliasi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "titik": "admisi",
            "daftar": [
                { "name": "Paracetamol", "dosis": "500 mg", "rute": "oral" },
                { "name": "Amoxicillin", "dosis": "500 mg", "rute": "oral" },
            ],
            "catatan": "Obat rumah dikonfirmasi pasien.",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Rekonsiliasi pada titik admisi tersimpan.");

    {
        let terekam = perekam.terekam.lock().expect("pencatat");
        assert_eq!(terekam.len(), 1);
        assert_eq!(terekam[0].0, kunjungan.id);
        assert_eq!(
            terekam[0].1,
            app::modules::rawat_inap::domain::TitikRekonsiliasi::Admisi
        );
        assert_eq!(terekam[0].2.len(), 2);
        assert_eq!(terekam[0].2[0].0, "Paracetamol");
    }

    // Titik yang tidak dikenal ditolak.
    app.post("/rawat-inap/rekonsiliasi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "titik": "tengah",
            "daftar": [ { "name": "Obat", "dosis": "1", "rute": "oral" } ],
        }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Titik rekonsiliasi tidak dikenal.");

    Ok(())
}

/// Halaman rekonsiliasi memuat baris dari penyedia, pilihan kunjungan, dan daftar titiknya;
/// tanpa penyedia layanan (belum terpasang) halaman tidak dibuka diam-diam.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_rawat_inap_rekonsiliasi_halaman(app: Application) -> laravel::Result<()> {
    let (_master, pengguna) = siapkan("rekonsiliasi-halaman@example.com").await?;
    let (_pasien, kunjungan) = kunjungan_contoh(&app, &pengguna, "Pasien Layar", "3501000000000039").await?;
    let perekam = PerekamTiruan::pasang(&app).await?;

    // Rekam satu titik langsung lewat penyedia untuk isinya.
    perekam
        .catat(
            kunjungan.id,
            app::modules::rawat_inap::domain::TitikRekonsiliasi::Discharge,
            &[app::modules::rawat_inap::ObatRekonsiliasi {
                name: "Cetirizine".to_owned(),
                dosis: "10 mg".to_owned(),
                rute: "oral".to_owned(),
            }],
            None,
            pengguna.id,
        )
        .await
        .expect("rekam tiruan");

    let halaman = app
        .get(format!("/rawat-inap/rekonsiliasi?pendaftaran_id={}", kunjungan.id).as_str())
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("terpilih", 1)
        .equals("terpilih.0.titik", "discharge")
        .equals("titik.0.value", "admisi")
        .equals("titik.2.label", "Transfer")
        .has_count("pendaftarans", 1);

    Ok(())
}

/// Peran tanpa izin rekonsiliasi ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_rawat_inap_rekonsiliasi_tanpa_izin(app: Application) -> laravel::Result<()> {
    let (_master, _pengguna) = siapkan("rekonsiliasi-izin@example.com").await?;
    let _ = PerekamTiruan::baru();

    create!(app::modules::akses::User {
        name: "Tamu Rekonsiliasi".to_owned(),
        email: "rekonsiliasi-tamu@example.com".to_owned(),
        password: "rahasia-benar",
    })
    .await?;
    let tamu = app::modules::akses::User::query()
        .filter(app::modules::akses::User::email.eq("rekonsiliasi-tamu@example.com"))
        .first()
        .await?
        .expect("akun tamu");

    app.post("/rawat-inap/rekonsiliasi")
        .acting_as(&tamu)
        .json(json!({
            "pendaftaran_id": "1",
            "titik": "admisi",
            "daftar": [ { "name": "Obat", "dosis": "1", "rute": "oral" } ],
        }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Rekonsiliasi berulang tanpa kegagalan tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_rawat_inap_rekonsiliasi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (_master, pengguna) = siapkan("rekonsiliasi-hening@example.com").await?;
    let (_pasien, kunjungan) =
        kunjungan_contoh(&app, &pengguna, "Pasien Hening Rekonsiliasi", "3501000000000040").await?;
    let perekam = PerekamTiruan::pasang(&app).await?;

    app.post("/rawat-inap/rekonsiliasi")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "titik": "transfer",
            "daftar": [ { "name": "Obat Transfer", "dosis": "1", "rute": "IV" } ],
        }))
        .await
        .assert_redirect()
        .assert_session_missing("error");

    let terekam = perekam.terekam.lock().expect("pencatat");
    assert_eq!(
        terekam[0].1,
        app::modules::rawat_inap::domain::TitikRekonsiliasi::Transfer
    );

    Ok(())
}
