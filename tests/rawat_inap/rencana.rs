//! Test pembuatan rencana klinis rawat inap (`POST /rawat-inap/rencana`).

use app::modules::rawat_inap::Rencana;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{kunjungan_contoh, siapkan};

fn aplikasi_uji() -> Application {
    super::dukungan::aplikasi_uji()
}

/// Rencana klinis tersimpan berstatus `proses`; pasiennya diturunkan dari pendaftaran.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_rawat_inap_rencana_tersimpan(app: Application) -> laravel::Result<()> {
    let (_master, pengguna) = siapkan("rencana-sukses@example.com").await?;
    let (pasien, kunjungan) = kunjungan_contoh(&app, &pengguna, "Pasien Rencana", "3501000000000041").await?;

    app.post("/rawat-inap/rencana")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "jenis_ruang": "Reguler",
            "tanggal": "2026-12-15",
            "indikasi": "Observasi demam berdarah",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Rencana klinis tersimpan.");

    let rencana = Rencana::query()
        .filter(Rencana::pendaftaran_id.eq(kunjungan.id))
        .first()
        .await?
        .expect("rencana tersimpan");
    assert_eq!(rencana.pasien_id, Some(pasien.id));
    assert_eq!(rencana.status, "proses");
    assert_eq!(rencana.indikasi, "Observasi demam berdarah");
    assert_eq!(rencana.dibuat_oleh, Some(pengguna.id));

    Ok(())
}

/// Pasien kiriman yang berbeda dari pasien pendaftaran ditolak; tanpa izin planning ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_rawat_inap_rencana_pasien_tak_cocok(app: Application) -> laravel::Result<()> {
    let (_master, pengguna) = siapkan("rencana-gagal@example.com").await?;
    let (_pasien, kunjungan) = kunjungan_contoh(&app, &pengguna, "Pasien Rencana Gagal", "3501000000000042").await?;

    let lain = create!(app::modules::pasien::Pasien {
        uuid: "uuid-rencana-lain".to_owned(),
        no_rm: "910041".to_owned(),
        nama: "Pasien Lain".to_owned(),
        kewarganegaraan: "wni".to_owned(),
    })
    .await?;

    app.post("/rawat-inap/rencana")
        .acting_as(&pengguna)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "pasien_id": lain.id.to_string(),
            "tanggal": "2026-12-15",
            "indikasi": "Observasi demam berdarah",
        }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Pasien tidak cocok dengan pendaftaran.");

    let tamu = create!(app::modules::akses::User {
        name: "Tamu Rencana".to_owned(),
        email: "rencana-tamu@example.com".to_owned(),
        password: "rahasia-benar",
    })
    .await?;
    app.post("/rawat-inap/rencana")
        .acting_as(&tamu)
        .json(json!({
            "pendaftaran_id": kunjungan.id.to_string(),
            "tanggal": "2026-12-15",
            "indikasi": "Observasi demam berdarah",
        }))
        .await
        .assert_forbidden();

    Ok(())
}
