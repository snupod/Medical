//! Suite performa proses modul `kasir`. Dijalankan terpisah di mode release:
//!
//! ```shell
//! cargo test --release --test performa -- --ignored --nocapture
//! ```
//!
//! Angka jumlah kueri di sini adalah **perkiraan, wajib diverifikasi saat eksekusi pertama**;
//! selisihnya diluruskan pada saat itu (aturan pemilik, catatan #011).

use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::hitung_query;
use app::testing::performa::{Anggaran, periksa};

#[path = "../kasir/dukungan.rs"]
#[allow(dead_code)]
pub(crate) mod dukungan;

/// Catat pembayaran faktur: validasi, perhitungan subtotal dan kembalian, kunci atomik, dan
/// penulisan faktur beserta rinciannya.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_kasir_bayar(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("ukur-kasir-bayar@example.com").await?;
    let tanggal = jiff::civil::date(2026, 12, 9);
    dukungan::faktur_dan_rincian("TND-UKUR-0001", "000001", tanggal).await?;
    let isi = json!({
        "kode_faktur": "TND-UKUR-0001",
        "no_rm": "000001",
        "nama": "Pasien Uji Kasir",
        "poli": "Poli Umum",
        "jenis_perawatan": "Rawat Jalan",
        "penjamin": "Umum",
        "data": json!({ "tindakan": [ { "harga": 50000, "total": 50000 } ] }).to_string(),
        "total": 50000,
        "payment_method_1": "cash",
        "payment_nominal_1": 60000,
    });

    let hitung = hitung_query::mulai();
    app.post("/kasir/add")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali membayar faktur: {jumlah}");
    assert_eq!(jumlah, 7, "terukur pada eksekusi pertama 2026-12-11: 7 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("membayar faktur", Anggaran::Tulis, || {
        let isi = isi.clone();
        async move {
            // Faktur yang sama sudah dibayar; pengukuran hanya latensinya, bukan hasilnya.
            app.post("/kasir/add").acting_as(pengguna).json(isi.clone()).await;
        }
    })
    .await;

    Ok(())
}

/// Baca daftar transaksi kasir halaman pertama.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_kasir_daftar(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("ukur-kasir-daftar@example.com").await?;
    let tanggal = jiff::civil::date(2026, 12, 9);
    for i in 0..5 {
        dukungan::faktur_dan_rincian(&format!("TND-UKUR-D{i}"), &format!("{i:06}"), tanggal).await?;
    }

    let hitung = hitung_query::mulai();
    app.get("/kasir").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali halaman daftar kasir: {jumlah}");
    assert_eq!(jumlah, 6, "terukur pada eksekusi pertama 2026-12-11: 6 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman daftar kasir", Anggaran::Baca, || async {
        app.get("/kasir").acting_as(pengguna).await.assert_ok();
    })
    .await;

    Ok(())
}

/// Rekap dan penutupan kas satu tanggal.
///
/// Angka kueri masih perkiraan — wajib diverifikasi dan diluruskan saat eksekusi pertama.
#[ignore]
#[laravel::test]
async fn performa_kasir_tutup(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("ukur-kasir-tutup@example.com").await?;
    let tanggal = jiff::civil::date(2026, 12, 9);
    dukungan::kasir_harian(tanggal, 50_000.0, "cash", 50_000.0).await?;

    let hitung = hitung_query::mulai();
    app.post("/kasir/tutup")
        .acting_as(&pengguna)
        .json(json!({ "tanggal": "2026-12-09", "kas_awal": 100000, "kas_aktual": 150000 }))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali tutup kas: {jumlah}");
    assert_eq!(
        jumlah, 5,
        "perkiraan, wajib diverifikasi saat eksekusi pertama: izin (2); baca faktur (1); \
         cek penutupan (1); tulis penutupan (1); tanggal (0)"
    );

    let (app, pengguna) = (&app, &pengguna);
    periksa("tutup kas", Anggaran::Tulis, || async {
        app.post("/kasir/tutup")
            .acting_as(pengguna)
            .json(json!({ "tanggal": "2026-12-09", "kas_awal": 100000, "kas_aktual": 150000 }))
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Angsuran piutang: kueri keduanya konstan antara banyak baris angsuran.
///
/// Angka kueri masih perkiraan — wajib diverifikasi dan diluruskan saat eksekusi pertama.
#[ignore]
#[laravel::test]
async fn performa_kasir_piutang(app: Application) -> laravel::Result<()> {
    use app::modules::kasir::Piutang;

    let pengguna = dukungan::kasir("ukur-kasir-piutang@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;

    let hitung = hitung_query::mulai();
    app.post("/dana/piutang")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id, "total": 1000000 }))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali membuat piutang: {jumlah}");
    assert_eq!(
        jumlah, 5,
        "perkiraan, wajib diverifikasi saat eksekusi pertama: izin (2); nomor dokumen (1); tulis (1); kunci nomor (1)"
    );

    let piutang = Piutang::query()
        .order_by(Piutang::id.desc())
        .first()
        .await?
        .expect("piutang ada");
    let (app, pengguna) = (&app, &pengguna);
    periksa("angsuran piutang", Anggaran::Tulis, move || async move {
        app.post(format!("/dana/piutang/{}/angsur", piutang.id))
            .acting_as(pengguna)
            .json(json!({ "nominal": 1000 }))
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Buat tagihan kunjungan final: rakit komponen dari tindakan, lab, radiologi, obat, dan
/// akomodasi kunjungan itu.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_kasir_tagihan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("ukur-kasir-tagihan@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    let kunjungan = dukungan::kunjungan(pasien.id).await?;

    let hitung = hitung_query::mulai();
    app.post("/pembayaran/tagihan")
        .acting_as(&pengguna)
        .json(json!({ "pendaftaran_id": kunjungan }))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali membuat tagihan: {jumlah}");
    assert_eq!(jumlah, 19, "terukur pada eksekusi pertama 2026-12-11: 19 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("membuat tagihan", Anggaran::Tulis, || async {
        // Tagihan kunjungan yang sama dipakai ulang; pengukuran hanya latensinya.
        app.post("/pembayaran/tagihan")
            .acting_as(pengguna)
            .json(json!({ "pendaftaran_id": kunjungan }))
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Gabung billing rawat inap satu periode: tarif kamar manual, hitung hari, dan tulis baris.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_kasir_billing(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("ukur-kasir-billing@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    let kunjungan = dukungan::kunjungan(pasien.id).await?;
    let isi = json!({
        "pendaftaran_id": kunjungan,
        "tanggal_masuk": "2026-12-01",
        "tanggal_keluar": "2026-12-04",
        "tarif_per_hari": 300000,
        "total_visite": 150000,
        "total_tindakan": 500000,
        "total_obat": 100000,
    });

    let hitung = hitung_query::mulai();
    app.post("/billing")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali menggabung billing: {jumlah}");
    assert_eq!(jumlah, 3, "terukur pada eksekusi pertama 2026-12-11: 3 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("menggabung billing", Anggaran::Tulis, || {
        let isi = isi.clone();
        async move {
            app.post("/billing")
                .acting_as(pengguna)
                .json(isi)
                .await
                .assert_redirect();
        }
    })
    .await;

    Ok(())
}

/// Setor deposit pasien: saldo berjalan dibaca, nomor dokumen diambil, kartu ditulis.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_kasir_deposit(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("ukur-kasir-deposit@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;

    let hitung = hitung_query::mulai();
    app.post("/dana/deposit/setor")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": pasien.id, "nominal": 100000, "referensi": "Setoran ukur" }))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali setor deposit: {jumlah}");
    assert_eq!(jumlah, 7, "terukur pada eksekusi pertama 2026-12-11: 7 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("setor deposit", Anggaran::Tulis, || async {
        app.post("/dana/deposit/setor")
            .acting_as(pengguna)
            .json(json!({ "pasien_id": pasien.id, "nominal": 1000, "referensi": "Setoran ukur ulang" }))
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}

/// Terbitkan virtual account untuk tagihan terkunci: komponen tagihan dibaca, nomor diambil,
/// dan VA ditulis.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
async fn performa_kasir_va(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::kasir("ukur-kasir-va@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna).await?;
    let tagihan = dukungan::tagihan("261209-0299", true, 250_000.0).await?;

    let hitung = hitung_query::mulai();
    app.post("/dana/va/terbit")
        .acting_as(&pengguna)
        .json(json!({
            "pembayaran_tagihan_id": tagihan.id,
            "akun": "8889001",
            "bank": "BCA",
            "pasien_id": pasien.id,
        }))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali menerbitkan VA: {jumlah}");
    assert_eq!(jumlah, 7, "terukur pada eksekusi pertama 2026-12-11: 7 kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("menerbitkan VA", Anggaran::Tulis, || async {
        app.post("/dana/va/terbit")
            .acting_as(pengguna)
            .json(json!({
                "pembayaran_tagihan_id": tagihan.id,
                "akun": "8889001",
                "bank": "BCA",
                "pasien_id": pasien.id,
            }))
            .await
            .assert_redirect();
    })
    .await;

    Ok(())
}
