//! Test proses `rawat_inap_mutasi`: catat perpindahan kamar dan baca daftarnya.

use app::modules::rawat_inap::{Kamar, TempatTidur};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    super::dukungan::aplikasi_uji()
}

/// Mutasi dengan id kamar master mengambil nama kamar dari master; halamannya memuat daftar
/// mutasi dan pilihan kamar.
#[laravel::test(app = aplikasi_uji)]
async fn alur_rawat_inap_mutasi(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("mutasi-alur@example.com").await?;

    // Kamar tujuan kedua dari master yang sama.
    let kamar_dua = create!(Kamar {
        rawat_inap_ruangan_id: master.ruangan,
        nama_kamar: "Melati 2".to_owned(),
        kelas: 3,
    })
    .await?;

    app.post("/rawat-inap/mutasi")
        .acting_as(&pengguna)
        .json(json!({
            "kamar_asal_id": master.kamar.to_string(),
            "kamar_tujuan_id": kamar_dua.id.to_string(),
            "kelas_asal": "3",
            "kelas_tujuan": "3",
            "tanggal": "2026-12-14",
            "alasan": "Kamar asal diperbaiki",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Mutasi ruang tersimpan.");

    let baris: (Option<String>, String) =
        db::query!("SELECT kamar_asal, kamar_tujuan FROM mutasi_ruangs ORDER BY id DESC LIMIT 1")
            .select_as()
            .await?
            .into_iter()
            .next()
            .expect("mutasi");
    assert_eq!(baris.0.as_deref(), Some("Melati 1"), "nama kamar asal dari master");
    assert_eq!(baris.1, "Melati 2");

    let halaman = app.get("/rawat-inap/mutasi").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("daftar.data", 1)
        .equals("daftar.data.0.kamar_tujuan", "Melati 2")
        .has_count("kamars", 2);

    Ok(())
}

/// Kamar asal sama dengan tujuan ditolak, tujuan kosong ditolak, dan kamar asal yang tak ada
/// ditolak pada validasinya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_rawat_inap_mutasi_kamar_sama(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("mutasi-gagal@example.com").await?;

    app.post("/rawat-inap/mutasi")
        .acting_as(&pengguna)
        .json(json!({
            "kamar_asal_id": master.kamar.to_string(),
            "kamar_tujuan_id": master.kamar.to_string(),
            "tanggal": "2026-12-14",
        }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Kamar asal sama dengan kamar tujuan; tidak ada mutasi.");

    app.post("/rawat-inap/mutasi")
        .acting_as(&pengguna)
        .json(json!({ "tanggal": "2026-12-14" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Kamar tujuan wajib diisi.");

    app.post("/rawat-inap/mutasi")
        .acting_as(&pengguna)
        .from("/rawat-inap/mutasi")
        .form(json!({
            "kamar_asal_id": "9999",
            "kamar_tujuan": "Melati 3",
            "tanggal": "2026-12-14",
        }))
        .await
        .assert_redirect()
        .assert_redirect_back_with_errors(&["kamar_asal_id"]);

    let jumlah: i64 = laravel::db::query!("SELECT COUNT(*) FROM mutasi_ruangs")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0);

    Ok(())
}

/// Mutasi berulang tanpa kegagalan tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_rawat_inap_mutasi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (_master, pengguna) = siapkan("mutasi-hening@example.com").await?;

    app.post("/rawat-inap/mutasi")
        .acting_as(&pengguna)
        .json(json!({
            "kamar_tujuan": "Melati 1",
            "kelas_tujuan": "3",
            "tanggal": "2026-12-14",
        }))
        .await
        .assert_redirect()
        .assert_session_missing("error");

    let jumlah: i64 = laravel::db::query!("SELECT COUNT(*) FROM mutasi_ruangs")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1);

    let _ = TempatTidur::query();
    Ok(())
}

/// Pindah kelas lewat mutasi berkamar master: kelas asal dan tujuan serta alasannya tercatat
/// pada barisnya dan tampil di halaman mutasi.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_rawat_inap_mutasi_pindah_kelas(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("mutasi-sukses@example.com").await?;

    let kamar_tujuan = create!(Kamar {
        rawat_inap_ruangan_id: master.ruangan,
        nama_kamar: "Anggrek Sukses 2".to_owned(),
        kelas: 2,
    })
    .await?;

    app.post("/rawat-inap/mutasi")
        .acting_as(&pengguna)
        .json(json!({
            "kamar_asal_id": master.kamar.to_string(),
            "kamar_tujuan_id": kamar_tujuan.id.to_string(),
            "kelas_asal": "3",
            "kelas_tujuan": "2",
            "tanggal": "2026-12-15",
            "alasan": "Naik kelas perawatan mutasi-sukses",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Mutasi ruang tersimpan.");

    let baris: (
        Option<String>,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        String,
    ) = db::query!(
        "SELECT kamar_asal, kamar_tujuan, kelas_asal, kelas_tujuan, alasan, CAST(tanggal AS CHAR)
             FROM mutasi_ruangs WHERE alasan = 'Naik kelas perawatan mutasi-sukses'"
    )
    .select_as()
    .await?
    .into_iter()
    .next()
    .expect("mutasi");
    assert_eq!(baris.0.as_deref(), Some("Melati 1"), "nama kamar asal dari master");
    assert_eq!(baris.1, "Anggrek Sukses 2", "nama kamar tujuan dari master");
    assert_eq!(baris.2.as_deref(), Some("3"));
    assert_eq!(baris.3.as_deref(), Some("2"));
    assert_eq!(baris.4.as_deref(), Some("Naik kelas perawatan mutasi-sukses"));
    assert_eq!(baris.5, "2026-12-15");

    let halaman = app.get("/rawat-inap/mutasi").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("daftar.data.0.kamar_tujuan", "Anggrek Sukses 2")
        .equals("daftar.data.0.kelas_tujuan", "2")
        .has_count("kamars", 2);

    Ok(())
}
