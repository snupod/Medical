//! Test proses `laporan_indikator`: hitung indikator hunian lewat rute dan aturan murninya.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;
use app::modules::laporan::SirsIndikator;
use app::modules::laporan::domain::{self, AcuanIndikator, Episode, KeadaanTidur};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: hitung satu tanggal menyimpan baris indikator, hitung ulang tanggal yang sama
/// memperbarui baris itu, dan halaman SIRS menunjukkannya sebagai indikator terakhir.
#[laravel::test(app = aplikasi_uji)]
async fn alur_laporan_indikator_hitung_tanggal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pelapor("indikator-alur@example.com").await?;

    app.post("/sirs/hitung")
        .acting_as(&pengguna)
        .json(json!({ "tanggal": "2026-12-15" }))
        .await
        .assert_redirect()
        .assert_session_where::<String>("success", |pesan| pesan.contains("Indikator 2026-12-15"));

    // Hitung ulang tanggal yang sama: tetap satu baris per tanggal.
    app.post("/sirs/hitung")
        .acting_as(&pengguna)
        .json(json!({ "tanggal": "2026-12-15" }))
        .await
        .assert_redirect();
    app.assert_database_count("sirs_indikators", 1).await;

    let baris = SirsIndikator::query()
        .filter(SirsIndikator::tanggal.eq(jiff::civil::date(2026, 12, 15)))
        .first()
        .await?
        .expect("indikator 2026-12-15 ada");
    // Database test kosong: tanpa tempat tidur dan episode semua angka nol, bukan galat.
    assert_eq!(baris.total_bed, 0);
    assert_eq!(baris.bor.as_ref().and_then(|b| b.to_f64()), Some(0.0));

    let halaman = app.get("/sirs").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("indikatorTerakhir.tanggal", "2026-12-15");

    Ok(())
}

/// Indikator hunian dari episode sintetis: angka BOR/ALOS/TOI/BTO diuji murni.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_laporan_indikator_murni(_app: Application) -> laravel::Result<()> {
    // Periode 1-10 Desember (10 hari); 20 bed, 15 terisi; dua episode: 5 hari dan 7 hari.
    let acuan = AcuanIndikator {
        tanggal: 20_361,
        awal_bulan: 20_352,
    };
    let tidur = KeadaanTidur {
        total_bed: 20,
        terisi: 15,
    };
    let episode = [
        Episode {
            masuk: 20_353,
            keluar: Some(20_358),
            meninggal: false,
        },
        Episode {
            masuk: 20_356,
            keluar: None,
            meninggal: false,
        },
    ];
    let hasil = domain::indikator(acuan, tidur, &episode, 1, 1, 1);

    // BOR 75%; hari perawatan 6 + 6 = 12 (kedua episode inklusif sampai tanggal acuan,
    // seperti hariPerawatan aplikasi lama); ALOS 12/1; TOI (200 - 12)/1; BTO 1/20.
    assert_eq!(hasil.bor, 75.0);
    assert_eq!(hasil.alos, 12.0);
    assert_eq!(hasil.toi, 188.0);
    assert_eq!(hasil.bto, 0.05);

    Ok(())
}

/// Tanggal acuan yang bukan tanggal kalender sah ditolak dan tidak menyimpan baris.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_laporan_indikator_tanggal_tak_sah(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pelapor("indikator-gagal@example.com").await?;

    app.post("/sirs/hitung")
        .acting_as(&pengguna)
        .json(json!({ "tanggal": "2026-13-40" }))
        .await
        .assert_status(422);

    app.assert_database_count("sirs_indikators", 0).await;

    Ok(())
}

/// Hitung indikator tanpa izin ditolak; episode yang mulai sebelum awal bulan dihitung dari
/// awal bulan, dan tanpa tempat tidur semua angka tetap nol tanpa pembagian nol.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_laporan_indikator_tanpa_izin(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::tanpa_peran("indikator-tanpa-izin@example.com").await?;

    app.post("/sirs/hitung")
        .acting_as(&pengguna)
        .json(json!({ "tanggal": "2026-12-15" }))
        .await
        .assert_forbidden();
    app.assert_database_count("sirs_indikators", 0).await;

    // Episode yang mulai sebelum awal bulan dihitung dari awal bulan.
    let acuan = AcuanIndikator {
        tanggal: 20_361,
        awal_bulan: 20_352,
    };
    let episode = [Episode {
        masuk: 20_340,
        keluar: None,
        meninggal: true,
    }];
    let hasil = domain::indikator(
        acuan,
        KeadaanTidur {
            total_bed: 10,
            terisi: 10,
        },
        &episode,
        1,
        1,
        1,
    );
    assert_eq!(hasil.alos, 10.0);

    // Tanpa tempat tidur dan tanpa episode: BOR/ALOS/TOI/BTO tetap 0.0.
    let kosong = domain::indikator(
        acuan,
        KeadaanTidur {
            total_bed: 0,
            terisi: 0,
        },
        &[],
        0,
        0,
        0,
    );
    assert_eq!(kosong.bor, 0.0);
    assert_eq!(kosong.alos, 0.0);
    assert_eq!(kosong.toi, 0.0);
    assert_eq!(kosong.bto, 0.0);

    Ok(())
}
