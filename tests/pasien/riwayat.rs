//! Test proses `pasien_riwayat`: mencatat dan membaca riwayat pasien (linimasa CPPT).

use app::kernel::pelaku::Pelaku;
use app::modules::pasien::{BATAS_RIWAYAT, catat_riwayat};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{daftarkan, siapkan};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Dua entri dicatat modul lain lewat API publik, lalu halaman riwayat menyajikannya terbaru
/// dahulu dengan profesi, tindakan, dan nama pelaksananya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pasien_riwayat(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-riwayat@example.com").await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;
    let dokter = Pelaku {
        nama: "Dokter Siti".to_owned(),
    };

    catat_riwayat(
        Some(&dokter),
        &no_rm,
        "Budi Santoso",
        &json!({ "type": "soap_dokter_tambah", "no_rawat": "2026-0001", "dokter_name": "Dokter Siti", "klinik_name": "Klinik Sehat", "data": { "subjektif": "Demam" } }),
    )
    .await?;
    catat_riwayat(
        None,
        &no_rm,
        "Budi Santoso",
        &json!({ "type": "so_perawat_edit", "data": { "no_rawat": "2026-0002", "perawat_name": "Perawat Ika" } }),
    )
    .await?;

    let halaman = app.get(format!("/pasien/riwayat/{no_rm}")).acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("pasien.no_rm", no_rm.as_str())
        .equals("pasien.nama", "Budi Santoso")
        .equals("pasien.seks", induk.kelamin.to_string())
        .has_count("entries", 2)
        .equals("entries.0.profesi", "perawat")
        .equals("entries.0.aksi", "edit")
        .equals("entries.0.nomor_register", "2026-0002")
        .equals("entries.0.nama_perawat", "Perawat Ika")
        .equals(
            "entries.0.soap_details",
            json!([{ "tipe_soap": "subjective", "content": "-" }, { "tipe_soap": "objective", "content": "-" }]),
        )
        .equals("entries.1.profesi", "dokter")
        .equals("entries.1.aksi", "tambah")
        .equals("entries.1.nama_dokter", "Dokter Siti")
        .equals("entries.1.nama_klinik", "Klinik Sehat")
        .equals("entries.1.data.subjektif", "Demam");

    Ok(())
}

/// Halaman riwayat memuat paling banyak [`BATAS_RIWAYAT`] entri terbaru, berapa pun banyak riwayat
/// pasien (aturan: daftar selalu dibatasi; aplikasi lama memuat semuanya).
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_riwayat_dibatasi(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-riwayat-batas@example.com").await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;

    let baris: Vec<_> = (0..BATAS_RIWAYAT + 2)
        .map(|n| {
            laravel::db::values! {
                "no_rm": no_rm.clone(),
                "nama": "Budi Santoso",
                "history": format!(r#"{{"type":"rawat_inap","no_rawat":"2026-{n:04}"}}"#),
            }
        })
        .collect();
    db::table("pasien_histories").insert(baris).await?;

    let halaman = app.get(format!("/pasien/riwayat/{no_rm}")).acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("entries", BATAS_RIWAYAT)
        .equals(
            "entries.0.nomor_register",
            format!("2026-{:04}", BATAS_RIWAYAT + 1).as_str(),
        );

    Ok(())
}

/// Nomor rekam medis yang tidak ditemukan kembali ke daftar pasien dengan pesan; tamu ke login.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pasien_riwayat_tidak_ada(app: Application) -> laravel::Result<()> {
    let (_induk, pengguna) = siapkan("pasien-riwayat-tak-ada@example.com").await?;

    app.get("/pasien/riwayat/999999")
        .acting_as(&pengguna)
        .await
        .assert_redirect_to("/pasien")
        .assert_session_has("error", "Pasien tidak ditemukan");

    app.get("/pasien/riwayat/000001")
        .await
        .assert_redirect_contains("/login");

    Ok(())
}

/// Entri lama yang isinya bukan JSON tetap terbaca sebagai dokumen kosong tanpa menggagalkan halaman.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pasien_riwayat_isi_rusak(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-riwayat-rusak@example.com").await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;

    db::table("pasien_histories")
        .insert(laravel::db::values! { "no_rm": no_rm.clone(), "nama": "Budi Santoso", "history": "bukan json" })
        .await?;

    let halaman = app.get(format!("/pasien/riwayat/{no_rm}")).acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("entries", 1)
        .equals("entries.0.nomor_register", "-")
        .equals("entries.0.history", serde_json::Value::Null)
        .equals("entries.0.aksi", serde_json::Value::Null);

    Ok(())
}

/// Entri mencatat nama pasien, isi JSON utuh, dan stempel audit pengguna pencatatnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_riwayat_stempel_audit(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-riwayat-stempel@example.com").await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;
    let dokter = Pelaku {
        nama: "Dokter Siti".to_owned(),
    };

    catat_riwayat(
        Some(&dokter),
        &no_rm,
        "Budi Santoso",
        &json!({ "type": "soap_dokter_tambah" }),
    )
    .await?;
    catat_riwayat(None, &no_rm, "Budi Santoso", &json!({ "type": "so_perawat_edit" })).await?;

    let entri: Vec<(Option<String>, String, String)> =
        db::query!("SELECT user_input, nama, history FROM pasien_histories ORDER BY id")
            .select_as()
            .await?;
    assert_eq!(
        entri[0],
        (
            Some("Dokter Siti".to_owned()),
            "Budi Santoso".to_owned(),
            r#"{"type":"soap_dokter_tambah"}"#.to_owned()
        )
    );
    assert_eq!(entri[1].0, None, "proses tanpa pengguna tidak meninggalkan stempel");

    Ok(())
}
