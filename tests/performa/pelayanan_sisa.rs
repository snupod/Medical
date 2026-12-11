//! Ukur performa proses domain baru modul `pelayanan`: surat, rekonsiliasi, penilaian, CPPT,
//! triase, operasi, dan obstetri.
//!
//! Angka kueri test yang gagal pada eksekusi pertama 2026-12-11 terukur pada testnya.

use super::{Anggaran, hitung_query, periksa};
use app::modules::pelayanan;
use app::modules::rawat_inap::PerekamRekonsiliasi;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

/// Kunjungan pendaftaran contoh `nomor_register`; pasien kosong karena tiap aksi menoleransi
/// kunjungan tanpa pasien (kunci asingnya boleh kosong).
async fn kunjungan_uji(nomor_register: &str) -> laravel::Result<app::modules::pendaftaran::Pendaftaran> {
    create!(app::modules::pendaftaran::Pendaftaran {
        tanggal_kujungan: format!("{} 08:00:00", laravel::now().date()),
        nomor_rm: "000001".to_owned(),
        pasien_id: None,
        nomor_register: nomor_register.to_owned(),
        poli_id: None,
        dokter_id: None,
        Penjamin: None,
        antrian: Some("A-1".to_owned()),
        no_urut: None,
        alasan_batal: None,
        status: Some("1".to_owned()),
        biaya_registrasi: None,
        jenis_kunjungan: None,
        perawatan: None,
        tanggal_pulang: None,
        final_hasil_oleh: None,
        final_hasil_tanggal: None,
    })
    .await
}

/// Pengguna contoh untuk aksi domain; id-nya dari baris yang dibuat.
async fn pengguna_uji(n: usize) -> laravel::Result<app::modules::akses::User> {
    create!(app::modules::akses::User {
        name: format!("Petugas Ukur {n}"),
        email: format!("ukur-pelayanan-sisa-{n}@example.com"),
        password: "rahasia",
    })
    .await
}

/// Terbitkan surat sakit: cek ganda, baca kunjungan, pencacah nomor, dan penulisan barisnya.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_surat(_app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(0).await?;
    let pendaftaran = kunjungan_uji("SUU00000001").await?;
    let terbitkan = || async {
        pelayanan::surat::terbitkan(
            &pengguna,
            serde_json::from_value(json!({
                "pendaftaran_id": pendaftaran.id,
                "jenis": "sakit",
                "detail": { "mulai": "2026-12-11", "jumlah_hari": 2, "diagnosis": "Demam" },
            }))
            .expect("masukan sah"),
        )
        .await
        .map(|_| ())
    };

    let hitung = hitung_query::mulai();
    terbitkan().await?;
    // Terukur pada eksekusi pertama 2026-12-11: 4 kueri.
    eprintln!("kueri satu kali terbitkan surat: {}", hitung.total());
    assert_eq!(hitung.total(), 4);

    periksa("terbitkan surat", Anggaran::Tulis, terbitkan).await;
    Ok(())
}

/// Catat ketiga titik rekonsiliasi lalu bacanya lewat penyedia kontraknya.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_rekonsiliasi(_app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(7).await?;
    let pendaftaran = kunjungan_uji("REK00000009").await?;
    let penyedia = pelayanan::PerekamTitik;
    let obat = app::modules::rawat_inap::kontrak::ObatRekonsiliasi {
        name: "Paracetamol".to_owned(),
        dosis: "3x500 mg".to_owned(),
        rute: "oral".to_owned(),
    };
    let catat = || async {
        penyedia
            .catat(
                pendaftaran.id,
                app::modules::rawat_inap::domain::TitikRekonsiliasi::Admisi,
                std::slice::from_ref(&obat),
                None,
                pengguna.id,
            )
            .await?;
        penyedia
            .catat(
                pendaftaran.id,
                app::modules::rawat_inap::domain::TitikRekonsiliasi::Discharge,
                std::slice::from_ref(&obat),
                None,
                pengguna.id,
            )
            .await?;
        penyedia
            .catat(
                pendaftaran.id,
                app::modules::rawat_inap::domain::TitikRekonsiliasi::Transfer,
                std::slice::from_ref(&obat),
                None,
                pengguna.id,
            )
            .await?;
        penyedia.daftar(Some(pendaftaran.id)).await.map(|_| ())
    };

    let hitung = hitung_query::mulai();
    catat().await?;
    // Terukur pada eksekusi pertama 2026-12-11: tiga titik × (baca ganda 1 + tulis 1)
    // = 6, baca daftar 1; total 7 kueri.
    eprintln!("kueri tiga titik rekonsiliasi: {}", hitung.total());
    assert_eq!(hitung.total(), 7);

    periksa("rekonsiliasi tiga titik", Anggaran::Tulis, catat).await;
    Ok(())
}

/// Catat penilaian Morse dengan skor server.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_penilaian(_app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(1).await?;
    let pendaftaran = kunjungan_uji("PNL00000009").await?;
    let catat = || async {
        pelayanan::penilaian::catat(
            &pengguna,
            serde_json::from_value(json!({
                "pendaftaran_id": pendaftaran.id,
                "jenis_skala": "MORSE",
                "komponen": { "riwayat_jatuh": 0, "diagnosis": 1, "alat_bantu": 0, "heparin": 0, "gaya_berjalan": 1, "kesadaran": 0 },
            }))
            .expect("masukan sah"),
        )
        .await
        .map(|_| ())
    };

    let hitung = hitung_query::mulai();
    catat().await?;
    // Terukur pada eksekusi pertama 2026-12-11: 3 kueri.
    eprintln!("kueri satu kali catat penilaian: {}", hitung.total());
    assert_eq!(hitung.total(), 3);

    periksa("catat penilaian", Anggaran::Tulis, catat).await;
    Ok(())
}

/// Simpan, finalkan, dan verifikasi satu entri CPPT.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_cppt(_app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(2).await?;
    let pendaftaran = kunjungan_uji("CPT00000009").await?;
    let siklus = || async {
        let cppt = pelayanan::cppt::simpan(
            &pengguna,
            serde_json::from_value(json!({ "pendaftaran_id": pendaftaran.id, "rencana": "kontrol" }))
                .expect("masukan sah"),
        )
        .await?;
        let cppt = pelayanan::cppt::finalkan(cppt).await?;
        pelayanan::cppt::verifikasi(&pengguna, cppt).await.map(|_| ())
    };

    let hitung = hitung_query::mulai();
    siklus().await?;
    // perkiraan, wajib diverifikasi saat eksekusi pertama: simpan baca kunjungan (1) + buat (1);
    // final tulis (1); verifikasi baca kunjungan (1) + baca dokter (1) + tulis (1).
    eprintln!("kueri satu siklus CPPT: {}", hitung.total());
    assert_eq!(hitung.total(), 6);

    periksa("siklus CPPT", Anggaran::Tulis, siklus).await;
    Ok(())
}

/// Catat triase lengkap dengan GCS dan tanda vitalnya.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_triase(_app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(3).await?;
    let pendaftaran = kunjungan_uji("TRI00000009").await?;
    let catat = || async {
        pelayanan::triase::catat(
            &pengguna,
            serde_json::from_value(json!({
                "pendaftaran_id": pendaftaran.id,
                "gcs_mata": 4, "gcs_verbal": 5, "gcs_motorik": 6,
                "sistolik": 120, "diastolik": 80, "frek_nafas": 16, "frek_nadi": 80, "suhu": 36.8, "saturasi": 99,
                "tingkat": "non_urgent",
            }))
            .expect("masukan sah"),
        )
        .await
        .map(|_| ())
    };

    let hitung = hitung_query::mulai();
    catat().await?;
    // perkiraan, wajib diverifikasi saat eksekusi pertama: baca kunjungan (1), buat (1).
    eprintln!("kueri satu kali catat triase: {}", hitung.total());
    assert_eq!(hitung.total(), 2);

    periksa("catat triase", Anggaran::Tulis, catat).await;
    Ok(())
}

/// Jadwalkan lalu selesaikan satu operasi dengan laporannya.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_bedah(_app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(4).await?;
    let pendaftaran = kunjungan_uji("OPR00000009").await?;
    let siklus = || async {
        let operasi = pelayanan::bedah::jadwalkan(
            &pengguna,
            serde_json::from_value(json!({
                "pendaftaran_id": pendaftaran.id,
                "nama_operasi": "Apendektomi",
                "tanggal_mulai": "2026-12-11 08:00:00",
            }))
            .expect("masukan sah"),
        )
        .await?;
        let operasi = pelayanan::bedah::mulai(operasi).await?;
        pelayanan::bedah::selesaikan(
            operasi,
            serde_json::from_value(json!({
                "waktu_selesai": "2026-12-11 09:30:00",
                "laporan_operasi": "Selesai tanpa komplikasi.",
            }))
            .expect("masukan sah"),
        )
        .await
        .map(|_| ())
    };

    let hitung = hitung_query::mulai();
    siklus().await?;
    // perkiraan, wajib diverifikasi saat eksekusi pertama: jadwalkan baca kunjungan (1) + buat
    // (1); mulai tulis (1); selesai tulis (1).
    eprintln!("kueri satu siklus operasi: {}", hitung.total());
    assert_eq!(hitung.total(), 4);

    periksa("siklus operasi", Anggaran::Tulis, siklus).await;
    Ok(())
}

/// Catat persalinan lalu kelahiran bayinya.
#[ignore]
#[laravel::test]
async fn performa_pelayanan_obstetri(_app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_uji(5).await?;
    let pendaftaran = kunjungan_uji("OBS00000009").await?;
    let siklus = || async {
        let persalinan = pelayanan::obstetri::catat_persalinan(
            &pengguna,
            serde_json::from_value(json!({
                "pendaftaran_id": pendaftaran.id,
                "cara": "spontan",
                "tanggal_persalinan": "2026-12-10 08:00:00",
                "umur_gestasi_minggu": 39,
            }))
            .expect("masukan sah"),
        )
        .await?;
        pelayanan::obstetri::catat_kelahiran(
            serde_json::from_value(json!({
                "persalinan_id": persalinan.id,
                "nama_bayi": "Bayi Ukur",
                "jenis_kelamin": "L",
                "berat_gram": 3200,
            }))
            .expect("masukan sah"),
        )
        .await
        .map(|_| ())
    };

    let hitung = hitung_query::mulai();
    siklus().await?;
    // perkiraan, wajib diverifikasi saat eksekusi pertama: persalinan baca kunjungan (1) + buat
    // (1); kelahiran baca persalinan (1) + buat (1).
    eprintln!("kueri satu siklus obstetri: {}", hitung.total());
    assert_eq!(hitung.total(), 4);

    periksa("siklus obstetri", Anggaran::Tulis, siklus).await;
    Ok(())
}

/// Catat hasil audit satu paket: paket dan butir aktifnya dibaca, skor dihitung server, hasil
/// ditulis — berapa pun banyak butir, kuerinya tetap.
#[ignore]
#[laravel::test]
#[allow(clippy::too_many_lines)]
async fn performa_pelayanan_audit(_app: Application) -> laravel::Result<()> {
    use app::modules::pelayanan::{AuditBundle, AuditBundleItem};
    use laravel::db::values;

    laravel::db::table("audit_bundles")
        .insert(values! { nama: "Paket Ukur", kode: "UKUR", aktif: true })
        .await?;
    let paket: AuditBundle = AuditBundle::query()
        .filter(AuditBundle::kode.eq("UKUR"))
        .first()
        .await?
        .expect("paket ukur");
    let butir: Vec<_> = (0..12)
        .map(|n| {
            values! {
                audit_bundle_id: paket.id,
                pertanyaan: format!("Butir ukur {n}"),
                urutan: n as i8,
                aktif: true,
            }
        })
        .collect();
    laravel::db::table("audit_bundle_items").insert(butir).await?;
    assert_eq!(
        AuditBundleItem::query()
            .filter(AuditBundleItem::audit_bundle_id.eq(paket.id))
            .count()
            .await?,
        12
    );

    let pengguna = pengguna_uji(6).await?;
    // Id butir dibaca dari database, bukan diasumsikan dari pencacahnya.
    let ids: Vec<i64> = AuditBundleItem::query()
        .filter(AuditBundleItem::audit_bundle_id.eq(paket.id))
        .order_by(AuditBundleItem::urutan)
        .get()
        .await?
        .into_iter()
        .map(|b| b.id)
        .collect();
    let jawaban: Vec<serde_json::Value> = ids
        .iter()
        .enumerate()
        .map(|(n, id)| json!({ "item_id": id, "ya": n % 3 != 0 }))
        .collect();

    let catat = || async {
        pelayanan::audit::catat_hasil(
            &pengguna,
            serde_json::from_value(json!({
                "audit_bundle_id": paket.id,
                "tanggal": "2026-12-11",
                "lokasi": "Bangsal Ukur",
                "jawaban": jawaban,
            }))
            .expect("masukan sah"),
        )
        .await
        .map(|_| ())
    };

    let hitung = hitung_query::mulai();
    catat().await?;
    // perkiraan, wajib diverifikasi saat eksekusi pertama: baca paket (1), baca butir aktif
    // (1), buat hasil (1).
    eprintln!("kueri satu kali catat audit: {}", hitung.total());
    assert_eq!(hitung.total(), 3);

    periksa("catat audit bundle", Anggaran::Tulis, catat).await;
    Ok(())
}
