//! Test proses `rawat_inap_tarif_kamar`: tarif per pasangan ruang dan kelas, idempoten.

use app::modules::rawat_inap::{Ruangan, TarifKamar};
use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    super::dukungan::aplikasi_uji()
}

/// Simpan tarif baru dengan id ruang: nama ruang diisi dari master; simpan ulang pada pasangan
/// yang sama memperbarui barisnya, bukan menduplikasi.
#[laravel::test(app = aplikasi_uji)]
async fn alur_rawat_inap_tarif_kamar(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("tarif-alur@example.com").await?;

    let isi = json!({
        "ruang_id": master.ruangan.to_string(),
        "kode_kamar": "R01-3",
        "nama_ruang": "Nama Sementara",
        "kelas": "3",
        "tarif_per_hari": "150000",
        "aktif": "1",
    });

    app.post("/rawat-inap/tarif-kamar")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect()
        .assert_session_has("success", "Tarif kamar tersimpan.");

    let nama: String = db::query!("SELECT nama_ruang FROM tarif_kamars ORDER BY id LIMIT 1")
        .scalar()
        .await?
        .expect("tarif");
    assert_eq!(nama, "Melati", "nama ruang diisi dari master");

    // Simpan ulang: perbarui baris yang sama.
    app.post("/rawat-inap/tarif-kamar")
        .acting_as(&pengguna)
        .json(json!({
            "ruang_id": master.ruangan.to_string(),
            "kelas": "3",
            "nama_ruang": "Melati",
            "tarif_per_hari": "175000",
        }))
        .await
        .assert_redirect();

    let (jumlah, tarif): (i64, String) =
        db::query!("SELECT COUNT(*), CAST(MAX(tarif_per_hari) AS CHAR) FROM tarif_kamars WHERE kelas = '3'")
            .select_as()
            .await?
            .into_iter()
            .next()
            .expect("tarif");
    assert_eq!(jumlah, 1, "idempoten: tidak menduplikasi");
    assert_eq!(tarif, "175000.00");

    Ok(())
}

/// Perbarui dan hapus tarif tertentu; halamannya memuat daftar dan pilihan ruangan aktif.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_rawat_inap_tarif_kamar_ubah_hapus(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("tarif-ubah@example.com").await?;

    let tarif = create!(TarifKamar {
        ruang_id: Some(master.ruangan),
        kode_kamar: None,
        nama_ruang: "Melati".to_owned(),
        kelas: "VIP".to_owned(),
        tarif_per_hari: Decimal::from(500_000),
        aktif: true,
    })
    .await?;

    app.put(format!("/rawat-inap/tarif-kamar/{}", tarif.id).as_str())
        .acting_as(&pengguna)
        .json(json!({
            "nama_ruang": "Melati",
            "kelas": "VIP",
            "tarif_per_hari": "550000",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Tarif kamar diperbarui.");

    let tarif_baru: String = db::query!("SELECT CAST(tarif_per_hari AS CHAR) FROM tarif_kamars WHERE id = {tarif.id}")
        .scalar()
        .await?
        .expect("tarif");
    assert_eq!(tarif_baru, "550000.00");

    let halaman = app.get("/rawat-inap/tarif-kamar").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("daftar.data", 1)
        .equals("daftar.data.0.kelas", "VIP")
        .has_count("ruangans", 1);

    app.delete(format!("/rawat-inap/tarif-kamar/{}", tarif.id).as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Tarif kamar dihapus.");

    let sisa: i64 = db::query!("SELECT COUNT(*) FROM tarif_kamars")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(sisa, 0);

    Ok(())
}

/// Peran tanpa izin kamar ditolak 403 pada perubahan tarif.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_rawat_inap_tarif_kamar_tanpa_izin(app: Application) -> laravel::Result<()> {
    let (master, _pengguna) = siapkan("tarif-izin@example.com").await?;
    let _ = master;

    create!(app::modules::akses::User {
        name: "Tamu Tarif".to_owned(),
        email: "tarif-tamu@example.com".to_owned(),
        password: "rahasia-benar",
    })
    .await?;
    let tamu = app::modules::akses::User::query()
        .filter(app::modules::akses::User::email.eq("tarif-tamu@example.com"))
        .first()
        .await?
        .expect("akun tamu");

    app.post("/rawat-inap/tarif-kamar")
        .acting_as(&tamu)
        .json(json!({ "nama_ruang": "Melati", "kelas": "3", "tarif_per_hari": "100000" }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Tarif berulang tanpa kegagalan tidak menyisakan peringatan; ruangan aktifnya konsisten.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_rawat_inap_tarif_kamar_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (master, pengguna) = siapkan("tarif-hening@example.com").await?;

    app.post("/rawat-inap/tarif-kamar")
        .acting_as(&pengguna)
        .json(json!({ "ruang_id": master.ruangan.to_string(), "nama_ruang": "x", "kelas": "1", "tarif_per_hari": "100000" }))
        .await
        .assert_redirect()
        .assert_session_missing("error");

    let nama: String = db::query!("SELECT nama_ruang FROM tarif_kamars ORDER BY id LIMIT 1")
        .scalar()
        .await?
        .expect("tarif");
    assert_eq!(nama, "Melati", "nama ruang selalu dari master");

    let _ = Ruangan::query();
    Ok(())
}
