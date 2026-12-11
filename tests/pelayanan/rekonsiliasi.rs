//! Test proses `pelayanan_rekonsiliasi`: catat tiga titik lewat penyedia kontrak dan gerbang
//! kelengkapannya. Penyedia diuji langsung, tanpa mengandaikan id auto-increment.

use laravel::testing::prelude::*;

use app::modules::rawat_inap::PerekamRekonsiliasi;
use app::modules::rawat_inap::domain::TitikRekonsiliasi;
use app::modules::rawat_inap::kontrak::ObatRekonsiliasi;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

fn obat(nama: &str) -> ObatRekonsiliasi {
    ObatRekonsiliasi {
        name: nama.to_owned(),
        dosis: "3x500 mg".to_owned(),
        rute: "oral".to_owned(),
    }
}

/// Alur penuh: admisi dan transfer tercatat, gerbang kelengkapan menolak selama discharge
/// kosong, lalu lolos setelah discharge tercatat.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pelayanan_rekonsiliasi(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-rekons-alur@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "REK00000001").await?;
    let penyedia = app::modules::pelayanan::PerekamTitik;

    penyedia
        .catat(
            pendaftaran.id,
            TitikRekonsiliasi::Admisi,
            &[obat("Paracetamol")],
            None,
            pengguna.id,
        )
        .await?;
    penyedia
        .catat(
            pendaftaran.id,
            TitikRekonsiliasi::Transfer,
            &[obat("Amoxicillin")],
            Some("hari ketiga"),
            pengguna.id,
        )
        .await?;

    let baris = penyedia.daftar(Some(pendaftaran.id)).await?;
    assert_eq!(baris.as_array().map(Vec::len), Some(2));

    assert!(
        app::modules::pelayanan::rekonsiliasi::pastikan_lengkap(pendaftaran.id)
            .await
            .is_err(),
        "belum lengkap tanpa discharge"
    );
    penyedia
        .catat(
            pendaftaran.id,
            TitikRekonsiliasi::Discharge,
            &[obat("Paracetamol"), obat("Cetirizine")],
            None,
            pengguna.id,
        )
        .await?;
    app::modules::pelayanan::rekonsiliasi::pastikan_lengkap(pendaftaran.id).await?;

    Ok(())
}

/// Baris rekonsiliasi tersimpan dengan titik, isinya, dan catatannya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_rekonsiliasi_tersimpan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-rekons-sukses@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "REK00000002").await?;

    app::modules::pelayanan::rekonsiliasi::catat(
        pendaftaran.id,
        TitikRekonsiliasi::Admisi,
        &[obat("Metformin")],
        Some("dilanjutkan"),
        pengguna.id,
    )
    .await?;

    let baris = app::modules::pelayanan::rekonsiliasi::daftar(Some(pendaftaran.id)).await?;
    assert_eq!(baris[0]["titik"], "admisi");
    assert_eq!(baris[0]["daftar"][0]["name"], "Metformin");
    assert_eq!(baris[0]["catatan"], "dilanjutkan");

    Ok(())
}

/// Daftar kosong ditolak; baris tanpa rute ditolak — keduanya tanpa menulis baris.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_rekonsiliasi_daftar_kosong(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-rekons-gagal@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "REK00000003").await?;

    assert!(
        app::modules::pelayanan::rekonsiliasi::catat(pendaftaran.id, TitikRekonsiliasi::Admisi, &[], None, pengguna.id)
            .await
            .is_err(),
        "daftar kosong ditolak"
    );
    let bolong = ObatRekonsiliasi {
        name: "Aspirin".to_owned(),
        dosis: "80 mg".to_owned(),
        rute: String::new(),
    };
    assert!(
        app::modules::pelayanan::rekonsiliasi::catat(
            pendaftaran.id,
            TitikRekonsiliasi::Admisi,
            &[bolong],
            None,
            pengguna.id
        )
        .await
        .is_err(),
        "baris tanpa rute ditolak"
    );
    assert_eq!(dukungan::hitung("pelayanan_rekonsiliasi_obats").await?, 0);

    Ok(())
}

/// Perekaman ulang pada titik yang sama menimpa, bukan menduplikasi.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_rekonsiliasi_titik_sama(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-rekons-peringatan@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "REK00000004").await?;

    app::modules::pelayanan::rekonsiliasi::catat(
        pendaftaran.id,
        TitikRekonsiliasi::Admisi,
        &[obat("Paracetamol")],
        None,
        pengguna.id,
    )
    .await?;
    app::modules::pelayanan::rekonsiliasi::catat(
        pendaftaran.id,
        TitikRekonsiliasi::Admisi,
        &[obat("Ibuprofen")],
        Some("diperbarui"),
        pengguna.id,
    )
    .await?;
    assert_eq!(dukungan::hitung("pelayanan_rekonsiliasi_obats").await?, 1);

    let baris = app::modules::pelayanan::rekonsiliasi::daftar(Some(pendaftaran.id)).await?;
    assert_eq!(baris[0]["daftar"][0]["name"], "Ibuprofen");
    assert_eq!(baris[0]["catatan"], "diperbarui");

    Ok(())
}
