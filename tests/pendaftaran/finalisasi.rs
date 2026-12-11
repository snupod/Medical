//! Test proses `pendaftaran_finalisasi`: periksa, finalkan, dan batal finalkan kunjungan.

use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{GerbangPalsu, daftarkan_pasien, form_kunjungan, kunjungan, pasang_gerbang, pasien, siapkan};

fn aplikasi_uji() -> Application {
    super::dukungan::aplikasi_uji()
}

/// Periksa final menampilkan seluruh temuan; final dengan bypass tersimpan dan penerapannya
/// tercatat ke penyedia gerbang.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pendaftaran_finalisasi(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("final-alur@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Final", "3501000000000014").await?;
    let pasien_id = pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();
    let id = kunjungan(&no_rm).await?.id;

    // Gerbang tiruan: satu temuan yang bisa dilewati.
    let gerbang = pasang_gerbang(
        &app,
        GerbangPalsu::baru(vec![GerbangPalsu::temuan(
            "Interaksi obat",
            "Interaksi",
            "Ada interaksi obat yang perlu diperhatikan.",
            true,
        )]),
    )
    .await?;

    app.get(format!("/api/pendaftaran/{id}/periksa-final").as_str())
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "memblokir": true,
            "temuan": [ { "bypassable": true, "label": "Interaksi" } ],
        }));

    app.post(format!("/api/pendaftaran/{id}/final").as_str())
        .acting_as(&pengguna)
        .json(json!({ "temuan_bypass": [0], "alasan_bypass": "Dokter menyetujui kombinasi ini untuk pasien." }))
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "message": "Kunjungan difinalkan.",
            "stok_dikurangi": 2,
        }));

    let baris = kunjungan(&no_rm).await?;
    assert!(baris.final_hasil, "kunjungan berstatus final");
    assert_eq!(baris.final_hasil_oleh, Some(pengguna.id));
    assert_eq!(
        gerbang.diterapkan.lock().expect("pencatat").as_slice(),
        &[vec![0]],
        "bypass tercatat ke penyedia gerbang"
    );

    Ok(())
}

/// Temuan yang tidak dilewati menolak finalisasi dengan 405 dan pesan persisnya; aturan yang
/// tidak bisa dilewati menolak bypassnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendaftaran_finalisasi_diblokir(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("final-blokir@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Blokir", "3501000000000015").await?;
    let pasien_id = pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();
    let id = kunjungan(&no_rm).await?.id;

    pasang_gerbang(
        &app,
        GerbangPalsu::baru(vec![GerbangPalsu::temuan(
            "Stok tidak cukup",
            "Stok",
            "Stok obat tidak cukup.",
            false,
        )]),
    )
    .await?;

    app.post(format!("/api/pendaftaran/{id}/final").as_str())
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_status(405)
        .assert_json(json!({ "success": false, "message": "Finalisasi ditolak karena 1 pelanggaran keselamatan: Stok: Stok obat tidak cukup.." }));

    // Bypass yang menunjuk aturan yang tidak bisa dilewati juga ditolak.
    app.post(format!("/api/pendaftaran/{id}/final").as_str())
        .acting_as(&pengguna)
        .json(json!({ "temuan_bypass": [0], "alasan_bypass": "Sengaja melewati aturan stok ini." }))
        .await
        .assert_status(405)
        .assert_json(json!({ "success": false, "message": "Aturan 'Stok tidak cukup' tidak dapat dilewati." }));

    let final_sudah: i64 = db::query!("SELECT COUNT(*) FROM pendaftarans WHERE final_hasil = 1")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(final_sudah, 0, "tidak ada kunjungan yang menjadi final");

    Ok(())
}

/// Kunjungan yang sudah final tidak bisa difinalkan lagi; pembatalannya membebaskan status.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendaftaran_finalisasi_batal(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("final-batal@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Batal Final", "3501000000000016").await?;
    let pasien_id = pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();
    let id = kunjungan(&no_rm).await?.id;

    pasang_gerbang(&app, GerbangPalsu::baru(Vec::new())).await?;
    app.post(format!("/api/pendaftaran/{id}/final").as_str())
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_ok();

    app.post(format!("/api/pendaftaran/{id}/final").as_str())
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_status(405)
        .assert_json(json!({ "success": false, "message": "Kunjungan sudah difinalkan." }));

    app.post(format!("/api/pendaftaran/{id}/batal-final").as_str())
        .acting_as(&pengguna)
        .json(json!({ "alasan": "Finalisasi salah tombol." }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Finalisasi kunjungan dibatalkan." }));

    let baris = kunjungan(&no_rm).await?;
    assert!(!baris.final_hasil, "status final dilepas");

    // Batal final pada kunjungan yang belum final ditolak.
    app.post(format!("/api/pendaftaran/{id}/batal-final").as_str())
        .acting_as(&pengguna)
        .json(json!({ "alasan": "Sekali lagi saja untuk berjaga." }))
        .await
        .assert_status(405)
        .assert_json(json!({ "success": false, "message": "Kunjungan belum difinalkan." }));

    Ok(())
}

/// Bypass tanpa alasan tertulis ditolak dengan pesan persisnya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pendaftaran_finalisasi_alasan_kosong(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("final-alasan@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Alasan", "3501000000000017").await?;
    let pasien_id = pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();
    let id = kunjungan(&no_rm).await?.id;

    pasang_gerbang(
        &app,
        GerbangPalsu::baru(vec![GerbangPalsu::temuan(
            "Interaksi",
            "Interaksi",
            "Ada interaksi.",
            true,
        )]),
    )
    .await?;

    app.post(format!("/api/pendaftaran/{id}/final").as_str())
        .acting_as(&pengguna)
        .json(json!({ "temuan_bypass": [0], "alasan_bypass": "" }))
        .await
        .assert_status(405)
        .assert_json(
            json!({ "success": false, "message": "Bypass aturan keselamatan wajib disertai alasan tertulis." }),
        );

    Ok(())
}

/// Peran tanpa izin kunjungan final ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pendaftaran_finalisasi_tanpa_izin(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("final-izin@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Izin Final", "3501000000000018").await?;
    let pasien_id = pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();
    let id = kunjungan(&no_rm).await?.id;

    create!(app::modules::akses::User {
        name: "Tamu Final".to_owned(),
        email: "final-tamu@example.com".to_owned(),
        password: "rahasia-benar",
    })
    .await?;
    let tamu = app::modules::akses::User::query()
        .filter(app::modules::akses::User::email.eq("final-tamu@example.com"))
        .first()
        .await?
        .expect("akun tamu");

    app.post(format!("/api/pendaftaran/{id}/final").as_str())
        .acting_as(&tamu)
        .json(json!({}))
        .await
        .assert_forbidden();

    Ok(())
}

/// Kunjungan tanpa temuan (modul apotek belum terpasang) difinalkan tanpa peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pendaftaran_finalisasi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("final-hening@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Hening Final", "3501000000000019").await?;
    let pasien_id = pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();
    let id = kunjungan(&no_rm).await?.id;

    // Tanpa penyedia gerbang: kunjungan tanpa resep langsung final.
    app.post(format!("/api/pendaftaran/{id}/final").as_str())
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "stok_dikurangi": 0 }));

    Ok(())
}
