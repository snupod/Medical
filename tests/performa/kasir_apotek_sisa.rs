//! Suite performa titik kait lintas modul yang disambung menyusul #011: sumber batch stok
//! klinik ke apotek, status kasir faktur apotek, dan prop `group_lab` formulir laboratorium.
//! Dijalankan terpisah di mode release:
//!
//! ```shell
//! cargo test --release --test performa -- --ignored --nocapture
//! ```
//!
//! Angka jumlah kueri di sini adalah **perkiraan, wajib diverifikasi saat eksekusi pertama**;
//! selisihnya diluruskan pada saat itu (aturan pemilik, catatan #011).

use laravel::testing::prelude::*;

use app::testing::hitung_query;
use app::testing::performa::{Anggaran, periksa};

use crate::apotek::dukungan as apotek_dukungan;
use crate::kasir::dukungan as kasir_dukungan;
use crate::penunjang::dukungan as penunjang_dukungan;

/// Menambah stok apotek yang lahir dari pemotongan batch stok klinik FEFO: baca batch klinik,
/// potong beserta jejak penyesuaiannya, lalu lahirkan batch apotek beserta ledger mutasinya.
#[ignore]
#[laravel::test]
async fn performa_apotek_stok_batch_gudang(_app: Application) -> laravel::Result<()> {
    apotek_dukungan::stok_klinik("OBT-P01", "2027-06-30", 5).await?;

    let hitung = hitung_query::mulai();
    let lahir = app::modules::apotek::batch_gudang::ambil_dari_gudang(
        "OBT-P01",
        "Obat Ukur",
        2,
        "tablet",
        jiff::civil::date(2026, 12, 10),
    )
    .await?;
    let jumlah = hitung.total();
    eprintln!("kueri ambil batch stok klinik: {jumlah}");
    // perkiraan, wajib diverifikasi saat eksekusi pertama: baca batch klinik (1), potong satu
    // batch: baca 1 + ubah 1 + jejak penyesuaian 1 (3), lahirkan batch apotek + ledger (2).
    assert_eq!(jumlah, 6, "perkiraan, wajib diverifikasi saat eksekusi pertama");
    assert_eq!(lahir.len(), 1);

    periksa("ambil batch stok klinik ke apotek", Anggaran::Tulis, || async {
        app::modules::apotek::batch_gudang::ambil_dari_gudang(
            "OBT-P01",
            "Obat Ukur",
            1,
            "tablet",
            jiff::civil::date(2026, 12, 11),
        )
        .await
    })
    .await;

    Ok(())
}

/// Menandai faktur apotek terbayar dari sisi kasir: satu baca dan satu ubah berapa pun
/// barisnya (aplikasi lama hanya mengubah header faktur).
#[ignore]
#[laravel::test]
async fn performa_apotek_status_kasir(_app: Application) -> laravel::Result<()> {
    kasir_dukungan::faktur_apotek("RSP-PERF-0001", "000001", jiff::civil::date(2026, 12, 10)).await?;

    let hitung = hitung_query::mulai();
    app::modules::apotek::status_kasir::tandai_terbayar("RSP-PERF-0001").await?;
    let jumlah = hitung.total();
    eprintln!("kueri tandai faktur apotek terbayar: {jumlah}");
    // perkiraan, wajib diverifikasi saat eksekusi pertama: baca faktur (1), ubah header (1).
    assert_eq!(jumlah, 2, "perkiraan, wajib diverifikasi saat eksekusi pertama");

    periksa("tandai faktur apotek terbayar", Anggaran::Tulis, || async {
        app::modules::apotek::status_kasir::tandai_terbayar("RSP-PERF-0001").await
    })
    .await;

    Ok(())
}

/// Formulir order laboratorium dengan prop `group_lab`: hitungannya tetap berapa pun
/// groupnya (dua kueri master, satu kueri parameter penunjang).
#[ignore]
#[laravel::test]
async fn performa_penunjang_lab_order_group_lab(app: Application) -> laravel::Result<()> {
    let pengguna = penunjang_dukungan::siapkan("Lab", "ukur-lab-group@example.com").await?;
    let parameter = penunjang_dukungan::parameter("GLU", "Glukosa", true).await?;
    let group = laravel::model::create!(app::modules::master::GroupLab {
        nama: "Darah Lengkap".to_owned()
    })
    .await?;
    laravel::model::create!(app::modules::master::GroupLabItem {
        group_id: group.id,
        parameter_id: parameter.id,
        urutan: 1
    })
    .await?;

    let hitung = hitung_query::mulai();
    app.get("/pelayanan-penunjang/laboratorium/create")
        .acting_as(&pengguna)
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri formulir order laboratorium dengan group lab: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 13 kueri.
    assert_eq!(jumlah, 13, "terukur pada eksekusi pertama 2026-12-11: 13 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa(
        "formulir order laboratorium dengan group lab",
        Anggaran::Baca,
        || async move {
            app.get("/pelayanan-penunjang/laboratorium/create")
                .acting_as(pengguna)
                .await
                .assert_ok();
        },
    )
    .await;

    Ok(())
}
