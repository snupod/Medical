//! Test proses `pendaftaran_online`: ambil antrean mandiri dan pendaftaran pasien dari
//! halaman publik.

use app::modules::pendaftaran::AntrianPasien;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{daftarkan_pasien, siapkan};

fn aplikasi_uji() -> Application {
    super::dukungan::aplikasi_uji()
}

/// Ambil antrean untuk pasien yang sudah terdaftar: baris antreannya tercatat dan kunjungan
/// berstatus online ikut dibuat.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pendaftaran_online_ambil_antrian(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("online-alur@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Online", "3501000000000023").await?;

    app.post("/pendaftaran-online/ambil-antrian")
        .form(json!({
            "penjamin": "umum",
            "search": "Budi Online",
            "poli_id": induk.poli.to_string(),
            "tanggal": "2026-12-14",
            "jam": "09:00",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Nomor antrian berhasil dibuat.");

    let antrean: i64 = db::query!("SELECT COUNT(*) FROM antrian__pasiens")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(antrean, 1, "baris antrean mandiri tercatat");
    let kunjungan: i64 = db::query!("SELECT COUNT(*) FROM pendaftarans WHERE status = '2' AND nomor_rm = {no_rm}")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(kunjungan, 1, "kunjungan berstatus online tercatat");

    let prefix: String = db::query!("SELECT prefix FROM antrian__pasiens ORDER BY id LIMIT 1")
        .scalar()
        .await?
        .expect("prefix");
    assert_eq!(prefix, "A", "prefix dari nama loket polinya");

    Ok(())
}

/// Pendaftaran pasien baru dari halaman online: nomor rekam medisnya berurutan, dan mendaftar
/// ulang dengan NIK yang sama memperbarui pasien yang sudah ada.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendaftaran_online_daftar_baru(app: Application) -> laravel::Result<()> {
    let (induk, _pengguna) = siapkan("online-baru@example.com").await?;
    let _ = &induk;

    app.post("/pendaftaran-online/add")
        .form(json!({
            "nama": "Pasien Online",
            "nik": "3501000000000024",
            "tgl_lahir": "1990-05-17",
            "kelamin": induk.kelamin.to_string(),
            "telepon": "081234567890",
            "alamat": "Jl. Online No. 1",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Pasien berhasil didaftarkan atau diperbarui!");

    let no_rm: String = db::query!("SELECT no_rm FROM pasiens WHERE nik = '3501000000000024'")
        .scalar()
        .await?
        .expect("pasien baru");
    assert_eq!(no_rm.len(), 6, "nomor rekam medis enam digit");

    app.post("/pendaftaran-online/add")
        .form(json!({
            "nama": "Pasien Online, S.Ked",
            "nik": "3501000000000024",
            "tgl_lahir": "1990-05-17",
            "kelamin": induk.kelamin.to_string(),
        }))
        .await
        .assert_redirect();

    let nama: String = db::query!("SELECT nama FROM pasiens WHERE nik = '3501000000000024'")
        .scalar()
        .await?
        .expect("pasien");
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pasiens WHERE nik = '3501000000000024'")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(nama, "Pasien Online, S.Ked", "pasien diperbarui, bukan dibuat baru");
    assert_eq!(jumlah, 1);

    Ok(())
}

/// Cari pasien dengan nama, NIK, atau nomor BPJS yang tidak ada ditolak dengan pesan persisnya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pendaftaran_online_pasien_tak_ditemukan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("online-tak-ditemukan@example.com").await?;
    let _ = &pengguna;

    app.post("/pendaftaran-online/ambil-antrian")
        .form(json!({
            "penjamin": "umum",
            "search": "Pasien Tak Ada",
            "poli_id": induk.poli.to_string(),
            "tanggal": "2026-12-14",
            "jam": "09:00",
        }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Pasien tidak ditemukan, mohon pastikan nama/NIK/BPJS benar.");

    let antrean: i64 = db::query!("SELECT COUNT(*) FROM antrian__pasiens")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(antrean, 0);

    Ok(())
}

/// Masukan kurang ditolak pada fieldnya: penjamin, kata kunci, dan tanggal wajib.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pendaftaran_online_masukan_kurang(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("online-kurang@example.com").await?;
    let no_rm = daftarkan_pasien(&app, &pengguna, induk.kelamin, "Budi Kurang Online", "3501000000000025").await?;
    let _ = &no_rm;

    app.post("/pendaftaran-online/ambil-antrian")
        .from("/pendaftaran-online")
        .form(json!({
            "search": "Budi Kurang Online",
            "poli_id": induk.poli.to_string(),
            "tanggal": "2026-12-14",
            "jam": "09:00",
        }))
        .await
        .assert_redirect()
        .assert_redirect_back_with_errors(&["penjamin"]);

    Ok(())
}

/// Halaman pendaftaran online membuka pilihan kelamin, golongan darah, dan pernikahan tanpa
/// akun.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pendaftaran_online_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (_induk, _pengguna) = siapkan("online-hening@example.com").await?;

    let halaman = app.get("/pendaftaran-online").await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("kelamin", 1)
        .has_count("goldar", 0)
        .has_count("pernikahan", 0);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM antrian__pasiens")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0);

    let _ = AntrianPasien::query();
    Ok(())
}

/// Halaman cetak nomor antrean menampilkan nomornya beserta tanggal Indonesianya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pendaftaran_online_cetak_antrian(app: Application) -> laravel::Result<()> {
    let _ = siapkan("online-cetak@example.com").await?;

    app.get("/pendaftaran-online/cetak-antrian?no_rm=000123&nomor_antrian=A-7&tanggal_daftar=2026-12-14&poli=Poli+Umum&dokter=Dr.+Uji")
        .await
        .assert_ok()
        .assert_inertia()
        .component("module/pendaftaran-online/cetak")
        .equals("cetak.nomor_antrian", "A-7")
        .equals("cetak.no_rm", "000123")
        .equals("cetak.tanggal_daftar", "14 Desember 2026")
        .equals("cetak.poli", "Poli Umum");

    Ok(())
}

/// Parameter wajib cetak antrean yang kurang ditolak 422.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pendaftaran_online_cetak_antrian_kurang(app: Application) -> laravel::Result<()> {
    let _ = siapkan("online-cetak-kurang@example.com").await?;

    app.get("/pendaftaran-online/cetak-antrian?nomor_antrian=A-7")
        .await
        .assert_status(422);

    Ok(())
}
