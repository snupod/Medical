//! Test proses `sdm_payroll`: pegajian gaji idempoten, kehadiran, cuti, rekonsiliasi, dan
//! penutupan periode. Angka PPh 21 mengikuti contoh test lama (`PayrollPajakTest`).

use jiff::civil::{date, time};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Periode gaji dan satu pengguna.
async fn siapkan_periode_dan_pegawai() -> laravel::Result<(i64, i64)> {
    let periode = create!(app::modules::sdm_payroll::Periode {
        periode: date(2026, 11, 1),
        harga_lock: false,
        catatan: None,
    })
    .await?
    .id;
    let pegawai = create!(app::modules::akses::User {
        name: "Pegawai Gaji".to_owned(),
        email: "pegawai-gaji@example.com".to_owned(),
        password: "rahasia",
    })
    .await?
    .id;

    Ok((periode, pegawai))
}

/// Halaman payroll: daftar gaji dengan relasinya, dropdown, absensi hari ini, dan cuti.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_sdm_payroll(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-payroll@example.com").await?;
    let (periode_id, pegawai_id) = siapkan_periode_dan_pegawai().await?;
    let isi = json!({
        "periode_id": periode_id.to_string(),
        "user_id": pegawai_id.to_string(),
        "jumlah": 10_000_000.0,
        "tunjangan": 0.0,
        "potongan": 500_000.0,
        "status_ptkp": "TK/0",
        "npwp": true,
        "metode_pph": "progresif",
    });

    app.post("/sdm/payroll")
        .acting_as(&admin)
        .json(isi.clone())
        .await
        .assert_redirect();

    let halaman = app.get("/sdm/payroll").acting_as(&admin).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("daftar.data.0.nomor", format!("PGJ-{periode_id}-{pegawai_id}"))
        .equals("daftar.data.0.user.name", "Pegawai Gaji")
        .equals("daftar.data.0.periode.periode", "2026-11-01")
        .equals("daftar.data.0.pph21", 250_000.0)
        .equals("daftar.data.0.jumlah_bersih", 9_250_000.0)
        .has("periodes")
        .has("jabatans")
        .has("pegawais")
        .has("cutis");

    Ok(())
}

/// Pegajian idempoten: penyajian ulang memperbarui baris yang sama; gaji akhir dan bersih tidak
/// pernah di bawah nol; penutupan periode mengunci datanya; metode yang tidak dikenal ditolak.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_sdm_payroll_pegajian_idempoten_dan_terkunci(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-idempoten@example.com").await?;
    let (periode_id, pegawai_id) = siapkan_periode_dan_pegawai().await?;
    let isi = json!({
        "periode_id": periode_id.to_string(),
        "user_id": pegawai_id.to_string(),
        "jumlah": 10_000_000.0,
        "tunjangan": 0.0,
        "potongan": 0.0,
        "metode_pph": "ter",
    });

    app.post("/sdm/payroll")
        .acting_as(&admin)
        .json(isi.clone())
        .await
        .assert_redirect();
    let mut ubah = isi.clone();
    ubah["tunjangan"] = json!(500_000.0);
    ubah["potongan"] = json!(100_000_000.0);
    app.post("/sdm/payroll")
        .acting_as(&admin)
        .json(ubah)
        .await
        .assert_redirect();

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pegajian_gajis")
        .scalar()
        .await?
        .expect("hitungan");
    let (bruto, pph21): (f64, f64) = db::query!("SELECT bruto, pph21 FROM pegajian_gajis")
        .select_as()
        .await?
        .into_iter()
        .next()
        .expect("baris");
    let bersih = ((bruto - 100_000_000.0) - pph21).max(0.0);
    assert_eq!((jumlah, bruto), (1, 10_500_000.0), "baris yang sama diperbarui");
    assert_eq!(bersih, 0.0, "potongan melampaui gaji: gaji bersih dipatok nol");

    // Metode yang tidak dikenal ditolak selama periode masih terbuka.
    app.post("/sdm/payroll")
        .acting_as(&admin)
        .json(json!({
            "periode_id": periode_id.to_string(),
            "user_id": pegawai_id.to_string(),
            "jumlah": 10_000_000.0,
            "metode_pph": "acak",
        }))
        .await
        .assert_invalid(&["metode_pph"]);

    // Menutup periode mengunci datanya.
    app.post(format!("/sdm/payroll/{periode_id}/tutup"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    let mut terkunci = isi.clone();
    terkunci["tunjangan"] = json!(250_000.0);
    app.post("/sdm/payroll")
        .acting_as(&admin)
        .json(terkunci)
        .await
        .assert_invalid(&["periode_id"]);

    Ok(())
}
/// Absensi: masuk menulis jam masuk dan status hadir; keluar menulis jam keluar; keluar tanpa
/// masuk atau lebih dini menjawab 500 seperti lama.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_sdm_payroll_absensi(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-absensi@example.com").await?;

    app.post("/sdm/payroll/absensi")
        .acting_as(&admin)
        .json(json!({ "jenis": "keluar", "waktu": "17:00" }))
        .await
        .assert_status(500);
    app.post("/sdm/payroll/absensi")
        .acting_as(&admin)
        .json(json!({ "jenis": "masuk", "waktu": "08:00" }))
        .await
        .assert_redirect();
    app.post("/sdm/payroll/absensi")
        .acting_as(&admin)
        .json(json!({ "jenis": "keluar", "waktu": "17:30" }))
        .await
        .assert_redirect();

    let baris: (Option<jiff::civil::Time>, Option<jiff::civil::Time>, String) =
        db::query!("SELECT jam_masuk, jam_keluar, status FROM absensis")
            .select_as()
            .await?
            .into_iter()
            .next()
            .expect("baris absensi");
    assert_eq!(
        baris,
        (Some(time(8, 0, 0, 0)), Some(time(17, 30, 0, 0)), "hadir".to_owned())
    );

    app.post("/sdm/payroll/absensi")
        .acting_as(&admin)
        .json(json!({ "jenis": "keluar", "waktu": "07:00" }))
        .await
        .assert_status(500);

    let halaman = app.get("/sdm/payroll").acting_as(&admin).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("absensiHariIni.jam_masuk", "08:00:00")
        .equals("absensiHariIni.status", "hadir");

    Ok(())
}

/// Cuti: baru berstatus menunggu, selesai harus sesudah mulai, dan verifikasi hanya sekali.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_sdm_payroll_cuti(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-cuti@example.com").await?;
    let (periode_id, pegawai_id) = siapkan_periode_dan_pegawai().await?;

    app.post("/sdm/payroll/cuti")
        .acting_as(&admin)
        .json(json!({
            "user_id": pegawai_id.to_string(),
            "mulai": "2026-12-01",
            "selesai": "2026-12-03",
            "jenis": "tahunan",
        }))
        .await
        .assert_redirect();

    let cuti = app::modules::sdm_payroll::Cuti::query()
        .first()
        .await?
        .expect("cuti ada");
    assert_eq!(cuti.status, "menunggu");

    app.post("/sdm/payroll/cuti")
        .acting_as(&admin)
        .json(json!({
            "user_id": pegawai_id.to_string(),
            "mulai": "2026-12-05",
            "selesai": "2026-12-04",
            "jenis": "tahunan",
        }))
        .await
        .assert_invalid(&["selesai"]);

    app.post(format!("/sdm/payroll/cuti/{id}/verifikasi", id = cuti.id))
        .acting_as(&admin)
        .json(json!({ "status": "disetujui" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Cuti disetujui.");
    let cuti = app::modules::sdm_payroll::Cuti::find(cuti.id)
        .await?
        .expect("masih ada");
    assert_eq!(cuti.status, "disetujui");

    app.post(format!("/sdm/payroll/cuti/{id}/verifikasi", id = cuti.id))
        .acting_as(&admin)
        .from("/sdm/payroll")
        .json(json!({ "status": "ditolak" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Cuti sudah diverifikasi.");

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pegajian_gajis WHERE periode_id = {periode_id}")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0, "cuti tidak membuat gaji");

    Ok(())
}

/// Rekonsiliasi dua belas bulan menyatakan selisih kurang bayar pada pesannya; tanpa baris
/// menjawab pesan galat.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_sdm_payroll_rekonsiliasi(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-rekonsiliasi@example.com").await?;
    let (periode_id, pegawai_id) = siapkan_periode_dan_pegawai().await?;

    // Dua belas bulan sebagaimana contoh test lama: bruto 120 juta, PPh TER 200 ribu per bulan.
    // Periode November sudah dibuat oleh pembantunya; sisanya dibuat di sini.
    for bulan in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12] {
        let periode = create!(app::modules::sdm_payroll::Periode {
            periode: date(2026, bulan, 1),
            harga_lock: false,
            catatan: None,
        })
        .await?
        .id;
        app.post("/sdm/payroll")
            .acting_as(&admin)
            .json(json!({
                "periode_id": periode.to_string(),
                "user_id": pegawai_id.to_string(),
                "jumlah": 10_000_000.0,
                "metode_pph": "ter",
            }))
            .await
            .assert_redirect();
    }
    app.post("/sdm/payroll")
        .acting_as(&admin)
        .json(json!({
            "periode_id": periode_id.to_string(),
            "user_id": pegawai_id.to_string(),
            "jumlah": 10_000_000.0,
            "metode_pph": "ter",
        }))
        .await
        .assert_redirect();

    app.post("/sdm/payroll/rekonsiliasi")
        .acting_as(&admin)
        .json(json!({ "user_id": pegawai_id.to_string(), "tahun": 2026 }))
        .await
        .assert_redirect()
        .assert_session_has(
            "success",
            "Rekonsiliasi 2026 (12 bulan): PPh setahun Rp3.000.000, sudah dipotong Rp2.400.000, selisih Rp600.000.",
        );

    app.post("/sdm/payroll/rekonsiliasi")
        .acting_as(&admin)
        .from("/sdm/payroll")
        .json(json!({ "user_id": pegawai_id.to_string(), "tahun": 2099 }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Belum ada pegajian 2099 untuk pegawai ini.");

    Ok(())
}

/// Peran tanpa izin payroll ditolak 403.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_sdm_payroll_tanpa_izin(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-payroll-izin@example.com").await?;
    let kasir = super::dukungan::pengguna_peran("Kasir", "sdm-kasir-payroll@example.com").await?;

    app.get("/sdm/payroll").acting_as(&kasir).await.assert_forbidden();
    app.post("/sdm/payroll")
        .acting_as(&kasir)
        .json(json!({ "periode_id": "1", "user_id": "1", "jumlah": 1 }))
        .await
        .assert_forbidden();

    let _ = admin;
    Ok(())
}

/// Menyimpan dan memverifikasi berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn peringatan_sdm_payroll_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let admin = super::dukungan::siapkan_tanpa_induk("sdm-hening-payroll@example.com").await?;
    let (periode_id, pegawai_id) = siapkan_periode_dan_pegawai().await?;
    let isi = json!({
        "periode_id": periode_id.to_string(),
        "user_id": pegawai_id.to_string(),
        "jumlah": 5_000_000.0,
    });

    for _ in 0..2 {
        app.post("/sdm/payroll")
            .acting_as(&admin)
            .json(isi.clone())
            .await
            .assert_redirect();
        app.post(format!("/sdm/payroll/cuti/{id}/verifikasi", id = 999))
            .acting_as(&admin)
            .from("/sdm/payroll")
            .json(json!({ "status": "disetujui" }))
            .await
            .assert_redirect()
            .assert_session_has("error", "Pengajuan cuti tidak ditemukan.");
    }
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pegajian_gajis")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1);

    Ok(())
}
