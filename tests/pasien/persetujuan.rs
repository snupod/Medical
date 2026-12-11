//! Test proses `pasien_persetujuan`: tanda tangan persetujuan umum — data untuk PDF, arsip PDF di
//! disk privat, dan penandaan sudah menandatangani.

use base64::Engine;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{daftarkan, pasien, siapkan};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Isi PDF kecil yang sah sebagai base64.
fn pdf_base64() -> String {
    base64::engine::general_purpose::STANDARD.encode(b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\n%%EOF")
}

/// Data pasien dan klinik diambil, PDF arsipnya tersimpan di disk privat, lalu pasien ditandai
/// sudah menandatangani dan halaman daftar menunjukkannya.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pasien_persetujuan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-persetujuan@example.com").await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;
    let id = pasien(&no_rm).await?.id;
    let disk = laravel::storage::fake("local")?;

    app.post("/api/pasien/get-patient-data-pdf")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": id }))
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "data": {
                "pasien": { "nama": "Budi Santoso", "no_rm": no_rm, "tanggal_lahir": "1990-05-17", "alamat": "Jl. Merdeka No. 1" },
                "klinik": { "nama": "Klinik", "alamat": "", "logo_path": "default.png" },
            },
        }));

    let simpan = app.post("/api/pasien/save-pdf-to-server")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": id, "pdf_file": format!("data:application/pdf;base64,{}", pdf_base64()), "filename": "general_consent_2026-12-09_Budi Santoso.pdf" }))
        .await;
    simpan
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "PDF berhasil disimpan" }));
    let jalur = simpan.json()["path"].as_str().expect("jalur ada").to_owned();
    assert!(
        jalur.starts_with("consent_forms/general_consent_2026-12-09_BudiSantoso-") && jalur.ends_with(".pdf"),
        "{jalur}"
    );
    disk.assert_contents(&jalur, b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\n%%EOF")
        .await;

    app.post("/api/pasien/update-gen-const")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": id }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Status tanda tangan berhasil diperbarui" }));

    let budi = pasien(&no_rm).await?;
    assert!(budi.gen_const);
    assert_eq!(budi.user_input.as_deref(), Some("Pegawai Admin"));

    let halaman = app.get("/pasien").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("pasiensData.data.0.gen_const", true);

    Ok(())
}

/// Nama berkas dengan jalur atau huruf tidak lazim disanitasi; awalan data URL boleh kapital.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_persetujuan_nama_disanitasi(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-persetujuan-sanitasi@example.com").await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;
    let id = pasien(&no_rm).await?.id;
    laravel::storage::fake("local")?;

    let simpan = app.post("/api/pasien/save-pdf-to-server")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": id, "pdf_file": format!("DATA:APPLICATION/PDF;BASE64,{}", pdf_base64()), "filename": "../../jh../persetujuan Budi.pdf" }))
        .await;
    simpan.assert_ok().assert_json_path("success", true);

    let jalur = simpan.json()["path"].as_str().expect("jalur ada").to_owned();
    assert!(
        jalur.starts_with("consent_forms/persetujuanBudi-") && jalur.ends_with(".pdf"),
        "{jalur}"
    );
    assert!(
        !jalur.contains(".."),
        "jalur relatif tetap di bawah direktori arsip: {jalur}"
    );

    Ok(())
}

/// Berkas yang ditolak menjawab 422 dengan `success: false`: ekstensi bukan PDF, isi bukan base64,
/// dan nama yang habis tersanitasi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pasien_persetujuan_berkas_ditolak(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-persetujuan-ditolak@example.com").await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;
    let id = pasien(&no_rm).await?.id;
    laravel::storage::fake("local")?;

    for (isi, nama, pesan) in [
        (pdf_base64(), "persetujuan.exe", "Hanya file PDF yang diizinkan."),
        (
            "bukan-base64-$$".to_owned(),
            "persetujuan.pdf",
            "File PDF tidak valid (bukan base64).",
        ),
        (pdf_base64(), "---.pdf", "Nama file tidak valid."),
    ] {
        app.post("/api/pasien/save-pdf-to-server")
            .acting_as(&pengguna)
            .json(json!({ "pasien_id": id, "pdf_file": isi, "filename": nama }))
            .await
            .assert_status(422)
            .assert_json(json!({ "success": false, "message": pesan }));
    }

    Ok(())
}

/// Pasien yang tidak ada ditolak validasi; tamu tidak dilayani.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pasien_persetujuan_pasien_tak_ada(app: Application) -> laravel::Result<()> {
    let (_induk, pengguna) = siapkan("pasien-persetujuan-tak-ada@example.com").await?;

    app.post("/api/pasien/get-patient-data-pdf")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": 9999 }))
        .await
        .assert_invalid(&["pasien_id"]);

    app.post("/api/pasien/update-gen-const")
        .json(json!({ "pasien_id": 1 }))
        .await
        .assert_unauthorized();

    Ok(())
}

/// Peran dengan `pasien.view` saja boleh mengambil data, tetapi tidak menyimpan PDF atau menandai
/// tanda tangan.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pasien_persetujuan_tanpa_izin(app: Application) -> laravel::Result<()> {
    let (induk, _admin) = siapkan("pasien-persetujuan-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "pasien-persetujuan-perawat@example.com").await?;
    let no_rm = daftarkan(&app, &_admin, &induk, "Budi Santoso", "3501").await?;
    let id = pasien(&no_rm).await?.id;

    app.post("/api/pasien/get-patient-data-pdf")
        .acting_as(&perawat)
        .json(json!({ "pasien_id": id }))
        .await
        .assert_ok();
    app.post("/api/pasien/save-pdf-to-server")
        .acting_as(&perawat)
        .json(json!({ "pasien_id": id, "pdf_file": pdf_base64(), "filename": "persetujuan.pdf" }))
        .await
        .assert_forbidden();
    app.post("/api/pasien/update-gen-const")
        .acting_as(&perawat)
        .json(json!({ "pasien_id": id }))
        .await
        .assert_forbidden();
    assert!(!pasien(&no_rm).await?.gen_const);

    Ok(())
}

/// Menyimpan arsip berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pasien_persetujuan_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-persetujuan-hening@example.com").await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;
    let id = pasien(&no_rm).await?.id;
    laravel::storage::fake("local")?;

    for _ in 0..2 {
        app.post("/api/pasien/save-pdf-to-server")
            .acting_as(&pengguna)
            .json(json!({ "pasien_id": id, "pdf_file": pdf_base64(), "filename": "persetujuan.pdf" }))
            .await
            .assert_ok()
            .assert_json_path("success", true);
    }

    Ok(())
}
