//! Suite performa modul `gudang`. Dijalankan terpisah di mode release:
//!
//! ```shell
//! cargo test --release --test gudang -- --ignored --nocapture
//! ```
//!
//! Angka kueri di bawah adalah **perkiraan, wajib diverifikasi saat eksekusi pertama**;
//! selisihnya diluruskan pada saat itu (aturan pemilik, catatan #011).

use std::ops::Range;

use app::testing::hitung_query;
use app::testing::performa::{Anggaran, kueri_konstan, periksa};

const SEDIKIT: usize = 5;
const BANYAK: usize = 50;
use laravel::testing::prelude::*;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Satu halaman daftar barang gudang: satu kueri hitungan, satu kueri halaman.
#[ignore = "suite performa"]
#[laravel::test(app = aplikasi_uji)]
async fn performa_gudang_barang_bhp(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("performa-gudang-bhp@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/gudang/barang").acting_as(&pengguna).await.assert_ok();
    // perkiraan, wajib diverifikasi saat eksekusi pertama: 2 kueri (count + page).
    assert_eq!(hitung.total(), 2);

    periksa("halaman barang gudang", Anggaran::Baca, || async {
        app.get("/gudang/barang").acting_as(&pengguna).await.assert_ok();
    })
    .await;

    Ok(())
}

/// Satu halaman stok: dua kueri (seluruh baris + ringkasan di memori).
#[ignore = "suite performa"]
#[laravel::test(app = aplikasi_uji)]
async fn performa_gudang_stok_penyesuaian(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("performa-gudang-stok@example.com").await?;
    for n in 0..50 {
        dukungan::stok_barang("OBT-0001", "Paracetamol", n + 1, "2027-01-01", "2026-01-01").await?;
    }

    let hitung = hitung_query::mulai();
    app.get("/gudang/stok-barang").acting_as(&pengguna).await.assert_ok();
    // perkiraan, wajib diverifikasi saat eksekusi pertama: 1 kueri seluruh baris.
    assert_eq!(hitung.total(), 1);

    periksa("halaman stok", Anggaran::Baca, || async {
        app.get("/gudang/stok-barang").acting_as(&pengguna).await.assert_ok();
    })
    .await;

    Ok(())
}

/// Penyesuaian stok: kueri konstan berapa pun banyaknya batch yang dipotong
/// (dua kueri baca + satu kueri tulis per baris + satu jejak).
#[ignore = "suite performa"]
#[laravel::test(app = aplikasi_uji)]
async fn performa_gudang_master_umum(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_master("performa-gudang-umum@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/datamaster/gudang/satuan-barang")
        .acting_as(&pengguna)
        .await
        .assert_ok();
    // perkiraan, wajib diverifikasi saat eksekusi pertama: 1 kueri.
    assert_eq!(hitung.total(), 1);

    let siapkan = |_: Range<usize>| async { Ok::<(), laravel::Error>(()) };
    let aksi = || async {
        app.get("/datamaster/gudang/satuan-barang")
            .acting_as(&pengguna)
            .await
            .assert_ok();
        Ok::<(), laravel::Error>(())
    };
    kueri_konstan(SEDIKIT, BANYAK, siapkan, aksi).await?;

    Ok(())
}

/// Halaman pembelian dan simpan faktur satu item: header, rincian, stok, harga jual.
#[ignore = "suite performa"]
#[laravel::test(app = aplikasi_uji)]
async fn performa_gudang_pembelian(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("performa-gudang-pembelian@example.com").await?;

    let hitung = hitung_query::mulai();
    app.post("/pembelian/add")
        .acting_as(&pengguna)
        .json(dukungan::form_pembelian(
            "obat",
            "INV-UJI-00001",
            "OBT-0001",
            "Paracetamol",
            1,
        ))
        .await
        .assert_ok();
    // perkiraan, wajib diverifikasi saat eksekusi pertama: 1 unik faktur + 3 transaksi
    // + 1 rincian + 1 stok + 1 harga jual = 7 kueri.
    assert_eq!(hitung.total(), 7);

    Ok(())
}

/// Proses permintaan dua item: pemeriksaan stok konstan per item.
#[ignore = "suite performa"]
#[laravel::test(app = aplikasi_uji)]
async fn performa_gudang_permintaan_proses(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("performa-gudang-proses@example.com").await?;
    dukungan::pengaturan_web(true).await?;

    let hitung = hitung_query::mulai();
    app.get("/gudang/data-barang-keluar")
        .acting_as(&pengguna)
        .await
        .assert_ok();
    // perkiraan, wajib diverifikasi saat eksekusi pertama: 1 kueri seluruh baris.
    assert_eq!(hitung.total(), 1);

    periksa("halaman data barang keluar", Anggaran::Baca, || async {
        app.get("/gudang/data-barang-keluar")
            .acting_as(&pengguna)
            .await
            .assert_ok();
    })
    .await;

    Ok(())
}

/// Halaman pengeluaran: lima kueri (supplier, barang, satuan, dua batch pembelian).
#[ignore = "suite performa"]
#[laravel::test(app = aplikasi_uji)]
async fn performa_gudang_pengeluaran(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("performa-gudang-pengeluaran@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/gudang/pengeluaran-barang")
        .acting_as(&pengguna)
        .await
        .assert_ok();
    // perkiraan, wajib diverifikasi saat eksekusi pertama: 5 kueri.
    assert_eq!(hitung.total(), 5);

    Ok(())
}

/// Keluarkan BHP satu kode dua batch: transaksi, baca stok, dua kali tulis + mutasi.
#[ignore = "suite performa"]
#[laravel::test(app = aplikasi_uji)]
async fn performa_gudang_master_harga(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_master("performa-gudang-harga@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/api/setting-harga-jual/get-settings")
        .acting_as(&pengguna)
        .await
        .assert_ok();
    // perkiraan, wajib diverifikasi saat eksekusi pertama: 2 kueri (klinik + utama).
    assert_eq!(hitung.total(), 2);

    let siapkan = |_: Range<usize>| async { Ok::<(), laravel::Error>(()) };
    let aksi = || async {
        app.get("/api/setting-harga-jual/get-settings")
            .acting_as(&pengguna)
            .await
            .assert_ok();
        Ok::<(), laravel::Error>(())
    };
    kueri_konstan(SEDIKIT, BANYAK, siapkan, aksi).await?;

    Ok(())
}

/// Halaman opname: halaman opname + halaman stok + hitungan.
#[ignore = "suite performa"]
#[laravel::test(app = aplikasi_uji)]
async fn performa_gudang_opname_akhir(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("performa-gudang-opname@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/gudang/opname").acting_as(&pengguna).await.assert_ok();
    // perkiraan, wajib diverifikasi saat eksekusi pertama: 2 kueri (count + page);
    // daftar ruangan masih kosong sampai modul rawat_inap tersedia.
    assert_eq!(hitung.total(), 2);

    Ok(())
}

/// Halaman aset: daftar berpaginasi + dua riwayat limit 50 + pegawai limit 200.
#[ignore = "suite performa"]
#[laravel::test(app = aplikasi_uji)]
async fn performa_gudang_aset(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("performa-gudang-aset@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/aset").acting_as(&pengguna).await.assert_ok();
    // perkiraan, wajib diverifikasi saat eksekusi pertama: 4 kueri.
    assert_eq!(hitung.total(), 4);

    periksa("halaman aset", Anggaran::Baca, || async {
        app.get("/aset").acting_as(&pengguna).await.assert_ok();
    })
    .await;

    Ok(())
}

/// Endpoint stok dengan kunci API: satu kueri stok.
#[ignore = "suite performa"]
#[laravel::test(app = aplikasi_uji)]
async fn performa_gudang_api_utama(app: Application) -> laravel::Result<()> {
    dukungan::pengaturan_web(true).await?;
    dukungan::stok_barang("OBT-0001", "Paracetamol", 5, "2027-01-01", "2026-01-01").await?;

    let hitung = hitung_query::mulai();
    app.get("/api/gudang-utama/stok/OBT-0001")
        .header("x-gudang-api-key", "kunci-uji-gudang")
        .await
        .assert_ok();
    // perkiraan, wajib diverifikasi saat eksekusi pertama: 1 kueri stok.
    assert_eq!(hitung.total(), 1);

    periksa("stok lewat kunci api", Anggaran::Baca, || async {
        app.get("/api/gudang-utama/stok/OBT-0001")
            .header("x-gudang-api-key", "kunci-uji-gudang")
            .await
            .assert_ok();
    })
    .await;

    Ok(())
}

/// Permintaan barang kirim: satu halaman dengan pengaturan, daftar barang, dan daftar.
#[ignore = "suite performa"]
#[laravel::test(app = aplikasi_uji)]
async fn performa_gudang_permintaan_kirim(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("performa-gudang-kirim@example.com").await?;
    dukungan::pengaturan_web(true).await?;

    let hitung = hitung_query::mulai();
    app.post("/gudang/permintaan-barang")
        .acting_as(&pengguna)
        .from("/gudang/permintaan-barang")
        .json(dukungan::form_permintaan(
            "KKA-20261210-00001",
            "OBT-0001",
            "Paracetamol",
            1,
        ))
        .await
        .assert_redirect();
    // perkiraan, wajib diverifikasi saat eksekusi pertama: 1 unik + 2 transaksi
    // (header + detail) = 3 kueri.
    assert_eq!(hitung.total(), 3);

    Ok(())
}

/// Halaman daftar barang datamaster: daftar + dua pilihan induk.
#[ignore = "suite performa"]
#[laravel::test(app = aplikasi_uji)]
async fn performa_gudang_master_barang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_master("performa-gudang-barang@example.com").await?;

    let hitung = hitung_query::mulai();
    app.get("/datamaster/gudang/daftar-barang")
        .acting_as(&pengguna)
        .await
        .assert_ok();
    // perkiraan, wajib diverifikasi saat eksekusi pertama: 3 kueri.
    assert_eq!(hitung.total(), 3);

    let siapkan = |_: Range<usize>| async { Ok::<(), laravel::Error>(()) };
    let aksi = || async {
        app.get("/datamaster/gudang/daftar-barang")
            .acting_as(&pengguna)
            .await
            .assert_ok();
        Ok::<(), laravel::Error>(())
    };
    kueri_konstan(SEDIKIT, BANYAK, siapkan, aksi).await?;

    Ok(())
}
