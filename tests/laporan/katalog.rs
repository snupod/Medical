//! Test proses `laporan_katalog_rl`: katalog RL golongan penyakit dan pencocokan kode ICD-10.

use laravel::testing::prelude::*;

use super::dukungan;
use app::modules::laporan::RlGolonganPenyakit;
use app::modules::laporan::domain;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Katalog RL untuk pembangun RL 4a dan 4b; pencocokan kode ICD-10 murni.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_laporan_katalog_rl(_app: Application) -> laravel::Result<()> {
    let id = dukungan::baris_katalog("100104", 1, "Infeksius dan parasiter", "A00-A09").await?;
    assert!(id > 0);

    // Kode tunggal dan rentang sederhana cocok; rentang bercenteng belum dipecah.
    assert!(domain::icd_cocok("A00-A09", &domain::normalisasi_icd("A06.4").unwrap()));
    assert!(!domain::icd_cocok("A00-A09", "B15"));
    assert!(!domain::icd_cocok("A06.0-3.5-9", "A06"));

    // Kode tanpa dua digit tidak dinormalisasi.
    assert_eq!(domain::normalisasi_icd("A9"), None);

    Ok(())
}

/// Alur penuh: baris katalog satu formulir terbaca urut nomor daftarnya dari database, lalu
/// kode SOAP terklasifikasi ke golongan yang cocok persis satu.
#[laravel::test(app = aplikasi_uji)]
async fn alur_laporan_katalog_rl_cocok_icd(_app: Application) -> laravel::Result<()> {
    // Sisipkan urut 2 lebih dulu supaya urutan bacaan benar-benar oleh `urut`, bukan id.
    let id_b = dukungan::baris_katalog("RL4A-ALUR", 2, "Penyakit darah", "B15-B19").await?;
    let id_a = dukungan::baris_katalog("RL4A-ALUR", 1, "Infeksius dan parasiter", "A00-A09").await?;

    let katalog = RlGolonganPenyakit::query()
        .filter(RlGolonganPenyakit::form.eq("RL4A-ALUR"))
        .order_by(RlGolonganPenyakit::urut)
        .get()
        .await?;
    assert_eq!(katalog.len(), 2);
    assert_eq!(katalog[0].id, id_a);
    assert_eq!(katalog[1].id, id_b);
    assert_eq!(katalog[0].deskripsi, "Infeksius dan parasiter");

    let cocok: Vec<&RlGolonganPenyakit> = katalog
        .iter()
        .filter(|baris| {
            baris
                .kode_icd
                .as_deref()
                .is_some_and(|kode| domain::icd_cocok(kode, &domain::normalisasi_icd("A06.4").unwrap()))
        })
        .collect();
    assert_eq!(cocok.len(), 1);
    assert_eq!(cocok[0].id, id_a, "A06.4 masuk golongan A00-A09 saja");

    assert!(domain::icd_cocok("B15-B19", &domain::normalisasi_icd("B17.1").unwrap()));
    assert!(
        !katalog.iter().any(|baris| baris
            .kode_icd
            .as_deref()
            .is_some_and(|kode| domain::icd_cocok(kode, &domain::normalisasi_icd("C50.1").unwrap()))),
        "C50.1 tidak masuk golongan mana pun pada formulir ini"
    );

    Ok(())
}

/// Kode di luar rentang, kode tunggal yang berlainan, katalog kosong, dan kode tanpa dua
/// digit semuanya tidak cocok dan tidak dinormalisasi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_laporan_katalog_rl_icd_tak_cocok(_app: Application) -> laravel::Result<()> {
    assert!(!domain::icd_cocok("A00-A09", "A10"), "satu di atas batas atas rentang");
    assert!(
        !domain::icd_cocok("B15-B19", "A09"),
        "satu di bawah batas bawah rentang"
    );
    assert!(!domain::icd_cocok("A09", "A08"), "kode tunggal berlainan");
    assert!(!domain::icd_cocok("", "A09"), "katalog kosong tidak pernah cocok");
    assert_eq!(domain::normalisasi_icd("123"), None);
    assert_eq!(domain::normalisasi_icd(""), None);

    let kosong = RlGolonganPenyakit::query()
        .filter(RlGolonganPenyakit::form.eq("RL-TIDAK-ADA-UKUR"))
        .order_by(RlGolonganPenyakit::urut)
        .get()
        .await?;
    assert!(kosong.is_empty(), "formulir tanpa baris membaca sebagai daftar kosong");

    Ok(())
}

/// Rentang bercenteng belum dipecah (perilaku lama dipertahankan), dan huruf kecil
/// dinormalisasi terlebih dulu sehingga tetap dapat dicocokkan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_laporan_katalog_rl_rentang_bercenteng(_app: Application) -> laravel::Result<()> {
    assert!(!domain::icd_cocok("A06.0-3.5-9", "A06.0"));
    assert_eq!(domain::normalisasi_icd("a06.4").as_deref(), Some("A06"));
    assert!(domain::icd_cocok("A00-A09", &domain::normalisasi_icd("a06.4").unwrap()));

    Ok(())
}
