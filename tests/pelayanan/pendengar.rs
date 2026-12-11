//! Test pendengar modul `pelayanan` atas event pendaftaran: dikirim lewat `dispatch`, baris
//! `pelayanan_statuses` milik modul ini ikut berubah seperti penulisan langsung lama.

use laravel::testing::prelude::*;

use app::modules::pendaftaran::{PendaftaranDibatalkan, PendaftaranDipanggil, PendaftaranHadir, PendaftaranTercatat};

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Status kunjungan `nomor_register` dari database.
async fn status(nomor_register: &str) -> laravel::Result<(i32, i32, i32, i32)> {
    use app::modules::pelayanan::StatusKunjungan;

    let baris = StatusKunjungan::query()
        .filter(StatusKunjungan::nomor_register.eq(nomor_register))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("status hilang"))?;
    Ok((
        baris.status_daftar,
        baris.status_perawat,
        baris.status_dokter,
        baris.status_bidan,
    ))
}

/// Pendaftaran tercatat membuat baris status dengan status daftar 1, hadir menaikkannya 2.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_status_pendengar_tercatat_hadir(_app: Application) -> laravel::Result<()> {
    dukungan::siapkan("pelayanan-pendengar-sukses@example.com").await?;
    let kunjungan = dukungan::buat_kunjungan("KUNJ00000001").await?;

    PendaftaranTercatat {
        pendaftaran_id: 9001,
        pasien_id: 5001,
        nomor_register: "KUNJ00000001".to_owned(),
        tanggal: format!("{} 08:00:00", laravel::now().date()),
    }
    .dispatch()
    .await?;
    let (daftar, _, _, _) = status("KUNJ00000001").await?;
    assert_eq!(daftar, 1, "terdaftar");

    PendaftaranHadir {
        pendaftaran_id: 9001,
        nomor_register: "KUNJ00000001".to_owned(),
        tanggal: format!("{} 08:05:00", laravel::now().date()),
    }
    .dispatch()
    .await?;
    let (daftar, _, _, _) = status("KUNJ00000001").await?;
    assert_eq!(daftar, 2, "hadir");
    let _ = kunjungan;

    Ok(())
}

/// Panggilan tahap perawat dan dokter menaikkan statusnya; dokter hadir mengunci perawat.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_status_pendengar_dipanggil(_app: Application) -> laravel::Result<()> {
    dukungan::siapkan("pelayanan-pendengar-dipanggil@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000002").await?;

    PendaftaranDipanggil {
        nomor_register: "KUNJ00000002".to_owned(),
        tahap: "perawat".to_owned(),
    }
    .dispatch()
    .await?;
    let (_, perawat, _, _) = status("KUNJ00000002").await?;
    assert_eq!(perawat, 1);

    PendaftaranDipanggil {
        nomor_register: "KUNJ00000002".to_owned(),
        tahap: "dokter".to_owned(),
    }
    .dispatch()
    .await?;
    let (_, perawat, dokter, _) = status("KUNJ00000002").await?;
    assert_eq!(dokter, 1);
    assert_eq!(perawat, 3, "perawat dipaksa final");

    Ok(())
}

/// Pembatalan pendaftaran menghapus baris status dan kunjungan milik modul ini.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_status_pendengar_dibatalkan(_app: Application) -> laravel::Result<()> {
    dukungan::siapkan("pelayanan-pendengar-batal@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000003").await?;
    assert!(app::modules::pelayanan::StatusKunjungan::query().exists().await?);

    PendaftaranDibatalkan {
        nomor_register: "KUNJ00000003".to_owned(),
    }
    .dispatch()
    .await?;

    assert!(
        !app::modules::pelayanan::StatusKunjungan::query().exists().await?,
        "baris status terhapus"
    );
    assert!(
        !app::modules::pelayanan::Pelayanan::query().exists().await?,
        "baris kunjungan terhapus"
    );

    Ok(())
}

/// Sinyal antrean pelayanan dapat dikirim tanpa menggagalkan pemanggil; pendengarnya milik
/// modul `bridging` yang melaporkan kegagalannya sendiri.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_status_umumkan_antrian(_app: Application) -> laravel::Result<()> {
    dukungan::siapkan("pelayanan-pendengar-antrian@example.com").await?;

    app::modules::pelayanan::AntrianPelayananDiperbarui {
        nomor_register: "KUNJ00000004".to_owned(),
        no_rawat: "KUNJ00000004".to_owned(),
        kejadian: "selesai_dokter".to_owned(),
    }
    .dispatch()
    .await?;

    Ok(())
}
