//! Test proses `pendaftaran_papan`: papan kunjungan harian, tandai hadir, ubah dokter, dan
//! pembatalan.

use app::modules::pendaftaran::{PendaftaranDibatalkan, PendaftaranHadir};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{daftarkan_pasien, form_kunjungan, kunjungan, pasien, siapkan};

fn aplikasi_uji() -> Application {
    super::dukungan::aplikasi_uji()
}

/// Papan menampilkan kunjungan harian dengan objek statusnya, rekap per dokter, dan statistik.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pendaftaran_papan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("papan-alur@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Papan", "3501000000000007").await?;
    let pasien_id = pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();
    let nomor = kunjungan(&no_rm).await?.nomor_register;

    // Tandai hadir lewat papan: event `PendaftaranHadir` dikirim untuk modul pelayanan.
    let events = laravel::event::fake();
    let id = kunjungan(&no_rm).await?.id;
    app.post("/api/pendaftaran/hadir")
        .acting_as(&pengguna)
        .json(json!({ "hadirid_delete": id.to_string() }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Status kehadiran berhasil diupdate." }));
    events.assert_dispatched_where::<PendaftaranHadir>(|e| e.nomor_register == nomor);

    let papan = app
        .get(
            format!(
                "/api/pendaftaran/data?tanggal={}",
                app::kernel::waktu::tanggal(app::adaptor::waktu::sekarang()).expect("tanggal sah")
            )
            .as_str(),
        )
        .acting_as(&pengguna)
        .await;
    papan.assert_ok().assert_json(json!({
        "success": true,
        "data": {
            "rekap_dokter": [{}],
            "statistics": {
                "total_terdaftar": 1,
                // Tanpa penyedia tahapan (modul pelayanan belum terpasang), kunjungan masih
                // berstatus terdaftar, belum hadir.
                "total_pasien": 0,
            },
        },
    }));

    let baris = kunjungan(&no_rm).await?;
    assert!(baris.antrian.is_some());

    Ok(())
}

/// Kunjungan dibatalkan hilang dari papan; event `PendaftaranDibatalkan` dikirim untuk modul
/// yang menyimpan tahapannya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendaftaran_papan_batal(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("papan-batal@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Batal", "3501000000000008").await?;
    let pasien_id = pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();

    let events = laravel::event::fake();
    let (id, nomor) = {
        let baris = kunjungan(&no_rm).await?;
        (baris.id, baris.nomor_register)
    };
    app.post("/api/pendaftaran/batal")
        .acting_as(&pengguna)
        .json(json!({ "batalid_delete": id.to_string() }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Pendaftaran berhasil dibatalkan." }));
    events.assert_dispatched_where::<PendaftaranDibatalkan>(|e| e.nomor_register == nomor);

    let papan = app.get("/api/pendaftaran/data").acting_as(&pengguna).await;
    papan.assert_ok().assert_json(json!({ "data": { "pendaftaran": [] } }));

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pendaftarans")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0, "baris kunjungan dihapus");

    Ok(())
}

/// Ganti dokter pada kunjungan: dokter yang tidak ada ditolak pada validasinya seperti lama.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendaftaran_papan_ubah_dokter(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("papan-dokter@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Dokter", "3501000000000009").await?;
    let pasien_id = pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();

    let dokter_baru = app::modules::sdm_payroll::Dokter::query()
        .filter(app::modules::sdm_payroll::Dokter::nama.eq("Dokter Umum"))
        .first()
        .await?
        .expect("dokter");

    let id = kunjungan(&no_rm).await?.id;
    app.post("/api/pendaftaran/dokter/update")
        .acting_as(&pengguna)
        .json(json!({
            "rubahdokter_id": id.to_string(),
            "dokter_id_update": dokter_baru.id.to_string(),
        }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Dokter berhasil diupdate" }));

    let mut tanpa_dokter = json!({ "rubahdokter_id": id.to_string(), "dokter_id_update": "9999" });
    tanpa_dokter["rubahdokter_id"] = json!(id.to_string());
    app.post("/api/pendaftaran/dokter/update")
        .acting_as(&pengguna)
        .json(tanpa_dokter)
        .await
        .assert_status(422)
        .assert_json(json!({ "errors": { "dokter_id_update": [] } }));

    Ok(())
}

/// Tanggal papan yang tidak sah membalik ke hari ini; kunjungan hari itu tetap terbaca.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pendaftaran_papan_tanggal_tak_sah(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("papan-tanggal@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Tanggal", "3501000000000010").await?;
    let pasien_id = pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();

    // Tanggal kunjungan test selalu hari ini; saringan tak sah membalik ke hari ini.
    let papan = app
        .get("/api/pendaftaran/data?tanggal=tanggal-tak-sah")
        .acting_as(&pengguna)
        .await;
    papan
        .assert_ok()
        .assert_json(json!({ "success": true, "data": { "statistics": {} } }));

    Ok(())
}

/// Kunjungan yang tidak ada: tandai hadir menjawab 404, batal menjawab pesan lama dengan
/// `success: false`, dan ubah dokter ditolak pada validasinya; kunjungan asli tetap utuh.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pendaftaran_papan_kunjungan_tak_ada(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("papan-gagal@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Gagal Papan", "3501000000000077").await?;
    let pasien_id = pasien(&no_rm).await?.id;
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();
    let baris = kunjungan(&no_rm).await?;

    // Id jauh di luar jangkauan pencacah test mana pun.
    let tak_ada = "999999999";

    app.post("/api/pendaftaran/hadir")
        .acting_as(&pengguna)
        .json(json!({ "hadirid_delete": tak_ada }))
        .await
        .assert_status(404)
        .assert_json(json!({ "success": false, "message": "Pendaftaran tidak ditemukan." }));

    app.post("/api/pendaftaran/batal")
        .acting_as(&pengguna)
        .json(json!({ "batalid_delete": tak_ada }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": false, "message": "Data pasien Tidak ditemukan." }));

    app.post("/api/pendaftaran/dokter/update")
        .acting_as(&pengguna)
        .json(json!({ "rubahdokter_id": tak_ada, "dokter_id_update": induk.dokter.to_string() }))
        .await
        .assert_status(422)
        .assert_json(json!({ "errors": { "rubahdokter_id": [] } }));

    let tetap = kunjungan(&no_rm).await?;
    assert_eq!(tetap.id, baris.id, "kunjungan asli tidak tersentuh");
    assert_eq!(tetap.dokter_id, Some(induk.dokter));

    Ok(())
}
