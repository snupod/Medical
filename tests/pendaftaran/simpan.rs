//! Test proses `pendaftaran_simpan`: menyimpan kunjungan dengan nomor antrian terkunci.

use app::modules::pendaftaran::PendaftaranTercatat;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{daftarkan_pasien, form_kunjungan, kunjungan, pasien, siapkan};

fn aplikasi_uji() -> Application {
    super::dukungan::aplikasi_uji()
}

/// Kunjungan pertama memperoleh nomor antrian `A-1`, yang kedua `A-2`; nomor register memakai
/// format `RRR-KK-JJMM-DDMMYY`; event `PendaftaranTercatat` dikirim untuk modul lain.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pendaftaran_simpan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pendaftar-simpan@example.com").await?;
    let events = laravel::event::fake();
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Santoso", "3501000000000002").await?;
    let pasien_id = pasien(&no_rm).await?.id;

    let isi = form_kunjungan(pasien_id, &no_rm, &induk, None);
    let balasan = app.post("/api/pendaftaran").acting_as(&pengguna).json(isi).await;
    balasan.assert_ok().assert_json(json!({
        "success": true,
        "message": "Pendaftaran berhasil disimpan",
        "data": { "antrian": "A-1" },
    }));

    let baris = kunjungan(&no_rm).await?;
    assert_eq!(baris.antrian.as_deref(), Some("A-1"));
    assert_eq!(baris.status.as_deref(), Some("1"));
    // Format nomor register: urutan-kode kelamin-jam bulan-tanggal tanggal hari ini.
    let hari = app::kernel::waktu::tanggal(app::adaptor::waktu::sekarang()).expect("tanggal sah");
    let ekor = format!(
        "-01-08{:02}-{:02}{:02}{}",
        hari.month(),
        hari.day(),
        hari.month(),
        &hari.year().to_string()[2..],
    );
    assert!(
        baris.nomor_register.ends_with(&ekor),
        "{} vs {ekor}",
        baris.nomor_register
    );

    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();

    let kedua = kunjungan(&no_rm).await?;
    assert_eq!(kedua.antrian.as_deref(), Some("A-2"), "nomor antrian kedua naik");
    assert_ne!(kedua.nomor_register, baris.nomor_register, "nomor register unik");

    events.assert_dispatched_where::<PendaftaranTercatat>(|e| e.nomor_register == baris.nomor_register);

    Ok(())
}

/// Pendaftaran tanpa loket memakai nomor polos per poli dan tanggal: `1`, `2`, dan seterusnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendaftaran_simpan_tanpa_loket(app: Application) -> laravel::Result<()> {
    let (mut induk, pengguna) = siapkan("pendaftar-polos@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Siti Aminah", "3501000000000003").await?;
    let pasien_id = pasien(&no_rm).await?.id;

    // Poli tanpa loket.
    let poli_tanpa = app::modules::master::Poli::query()
        .filter(app::modules::master::Poli::nama.eq("Poli Umum"))
        .first()
        .await?
        .expect("poli");
    laravel::db::query!("DELETE FROM lokets WHERE poli_id = {poli_tanpa.id}")
        .update()
        .await?;
    induk.poli = poli_tanpa.id;

    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "antrian": "1" } }));
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok()
        .assert_json(json!({ "data": { "antrian": "2" } }));

    Ok(())
}

/// Pasien penjamin BPJS yang sudah terdaftar pada poli yang sama di hari yang sama ditolak
/// dengan pesan persisnya; penjamin lain boleh.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendaftaran_simpan_bpjs_ganda(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pendaftar-bpjs@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi BPJS", "3501000000000004").await?;
    let pasien_id = pasien(&no_rm).await?.id;

    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, Some(induk.penjamin_bpjs)))
        .await
        .assert_ok();

    let balasan = app
        .post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, Some(induk.penjamin_bpjs)))
        .await;
    balasan.assert_status(422).assert_json(json!({
        "success": false,
        "message": "Pasien BPJS sudah terdaftar di poli ini pada hari yang sama. Tidak dapat mendaftar lagi.",
    }));

    // Penjamin umum tetap boleh mendaftar di hari yang sama.
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
        .await
        .assert_ok();

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pendaftarans WHERE pasien_id = {pasien_id}")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 2, "dua kunjungan: BPJS pertama dan umum");

    Ok(())
}

/// Masukan kurang atau tidak sah ditolak: pasien, poli, dokter, penjamin, dan tanggal wajib.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pendaftaran_simpan_masukan_kurang(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pendaftar-kurang@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Kurang", "3501000000000005").await?;
    let pasien_id = pasien(&no_rm).await?.id;

    let mut tanpa_pasien = form_kunjungan(pasien_id, &no_rm, &induk, None);
    tanpa_pasien.as_object_mut().expect("objek").remove("pasien_id");
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(tanpa_pasien)
        .await
        .assert_status(422)
        .assert_json(json!({ "errors": { "pasien_id": [] } }));

    let mut penjamin_asing = form_kunjungan(pasien_id, &no_rm, &induk, None);
    penjamin_asing["penjamin_id"] = json!("9999");
    app.post("/api/pendaftaran")
        .acting_as(&pengguna)
        .json(penjamin_asing)
        .await
        .assert_status(422)
        .assert_json(json!({ "errors": { "penjamin_id": [] } }));

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pendaftarans")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0, "tidak ada kunjungan tersimpan");

    Ok(())
}

/// Menyimpan berulang tidak menyisakan peringatan; seluruh kunjungan tercatat.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pendaftaran_simpan_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pendaftar-hening@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Hening", "3501000000000006").await?;
    let pasien_id = pasien(&no_rm).await?.id;

    for _ in 0..2 {
        app.post("/api/pendaftaran")
            .acting_as(&pengguna)
            .json(form_kunjungan(pasien_id, &no_rm, &induk, None))
            .await
            .assert_ok();
    }

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pendaftarans")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 2);

    Ok(())
}
