//! Test logika inti modul `penunjang` sebagai Rust murni, tanpa aplikasi dan tanpa database:
//! siklus status order, penilaian hasil terhadap rentang rujukan, pemilihan rentang, usia bulan,
//! kategori gizi, dan normalisasi angka.

use jiff::civil::date;

use app::modules::penunjang::domain::{
    self, BenderaNilai, KandidatRentang, Rentang, StatusHasilLab, StatusOrderLab, StatusOrderRadiologi,
};
use app::modules::penunjang::ke_angka;

/// Alur status order laboratorium: maju bebas, mundur satu langkah, batal sebelum final.
#[test]
fn alur_status_order_lab() {
    assert!(
        StatusOrderLab::Draf.boleh_ke(StatusOrderLab::SedangDiproses),
        "maju bebas"
    );
    assert!(
        StatusOrderLab::SedangDiproses.boleh_ke(StatusOrderLab::Dikirim),
        "mundur satu langkah"
    );
    assert!(
        !StatusOrderLab::SedangDiproses.boleh_ke(StatusOrderLab::Draf),
        "mundur dua langkah"
    );
    assert!(
        StatusOrderLab::Draf.boleh_ke(StatusOrderLab::Dibatalkan),
        "batal sebelum final"
    );
    assert!(
        !StatusOrderLab::Selesai.boleh_ke(StatusOrderLab::Dikirim),
        "final tidak diubah"
    );
    assert!(
        StatusOrderLab::Draf.boleh_ke(StatusOrderLab::Draf),
        "status sama dianggap sah"
    );
}

/// Penilai nilai: ambang kritis diperiksa lebih dahulu, lalu rentang normal.
#[test]
fn nilai_penilai_kritis_dahulu_lalu_normal() {
    let rentang = Rentang {
        nilai_min: Some(70.0),
        nilai_max: Some(110.0),
        nilai_min_kritis: Some(45.0),
        nilai_max_kritis: Some(300.0),
    };

    assert_eq!(rentang.nilai(90.0), BenderaNilai::Normal);
    assert_eq!(rentang.nilai(65.0), BenderaNilai::Rendah);
    assert_eq!(rentang.nilai(120.0), BenderaNilai::Tinggi);
    assert_eq!(rentang.nilai(40.0), BenderaNilai::KritisRendah);
    assert_eq!(rentang.nilai(350.0), BenderaNilai::KritisTinggi);

    let terbuka = Rentang {
        nilai_min: None,
        nilai_max: Some(5.0),
        nilai_min_kritis: None,
        nilai_max_kritis: None,
    };
    assert_eq!(
        terbuka.nilai(1.0),
        BenderaNilai::Normal,
        "sisi terbuka tidak menilai rendah"
    );
    assert!(BenderaNilai::KritisTinggi.kritis());
    assert!(BenderaNilai::Tinggi.abnormal());
    assert!(!BenderaNilai::Normal.abnormal());
}

/// Pemilihan rentang paling spesifik: jenis kelamin cocok lebih dahulu, lalu batas usia sempit;
/// rentang gender tidak dipakai bila jenis kelamin tidak diketahui.
#[test]
fn nilai_pilih_rentang_paling_spesifik() {
    let kandidat = [
        KandidatRentang {
            jenis_kelamin: None,
            usia_min_bulan: None,
            usia_max_bulan: None,
        },
        KandidatRentang {
            jenis_kelamin: Some("P".to_owned()),
            usia_min_bulan: Some(0),
            usia_max_bulan: Some(12),
        },
        KandidatRentang {
            jenis_kelamin: Some("L".to_owned()),
            usia_min_bulan: Some(0),
            usia_max_bulan: Some(6),
        },
    ];

    assert_eq!(
        domain::pilih_rentang(&kandidat, 3, Some("L")),
        Some(2),
        "rentang laki-laki lebih spesifik"
    );
    assert_eq!(
        domain::pilih_rentang(&kandidat, 3, Some("P")),
        Some(1),
        "rentang perempuan sesuai"
    );
    assert_eq!(
        domain::pilih_rentang(&kandidat, 3, None),
        Some(0),
        "jenis kelamin tidak diketahui tidak memakai rentang gender"
    );
    assert_eq!(
        domain::pilih_rentang(&kandidat, 9, Some("L")),
        Some(0),
        "di luar rentang gender yang sempit, kembali ke rentang umum"
    );
    assert_eq!(domain::pilih_rentang(&kandidat, 30, Some("L")), Some(0));
    assert_eq!(
        domain::pilih_rentang(&kandidat, 9, Some("P")),
        Some(1),
        "rentang perempuan 0-12 masih mencakup usia 9 bulan"
    );
}

/// Usia dalam bulan menghitung bulan penuh, dan tanggal lahir di masa depan menghasilkan nol.
#[test]
fn nilai_usia_bulan_bulan_penuh() {
    assert_eq!(domain::usia_bulan(date(1990, 5, 17), date(2026, 12, 10)), 438);
    assert_eq!(domain::usia_bulan(date(2026, 12, 10), date(2026, 12, 10)), 0);
    assert_eq!(
        domain::usia_bulan(date(2027, 1, 1), date(2026, 12, 10)),
        0,
        "tanggal lahir masa depan"
    );
    assert_eq!(
        domain::usia_bulan(date(2026, 11, 11), date(2026, 12, 10)),
        0,
        "belum bulan penuh"
    );
    assert_eq!(domain::usia_bulan(date(2026, 11, 10), date(2026, 12, 10)), 1);
}

/// Kategori gizi dari rasio terhadap median acuan.
#[test]
fn nilai_kategori_gizi_rasio() {
    assert_eq!(domain::kategori_gizi(0.9), domain::KategoriGizi::Normal);
    assert_eq!(domain::kategori_gizi(0.85), domain::KategoriGizi::Kurang);
    assert_eq!(domain::kategori_gizi(0.79), domain::KategoriGizi::Buruk);
}

/// Teks hasil dinormalkan menjadi angka: koma menjadi titik, spasi dibuang, teks bebas bukan
/// angka.
#[test]
fn nilai_ke_angka_teks_menjadi_angka() {
    assert_eq!(ke_angka("7,5"), Some(7.5));
    assert_eq!(ke_angka(" 12 500 "), Some(12500.0), "spasi dibuang seperti lama");
    assert_eq!(ke_angka("90"), Some(90.0));
    assert_eq!(ke_angka("<0,01"), None);
    assert_eq!(ke_angka("Negatif"), None);
    assert_eq!(ke_angka(""), None);
}

/// Siklus status radiologi: draf hanya ke diverifikasi atau dibatalkan, bacaan tidak kembali.
#[test]
fn nilai_status_radiologi_siklusnya() {
    assert!(StatusOrderRadiologi::Draf.boleh_ke(StatusOrderRadiologi::Diverifikasi));
    assert!(StatusOrderRadiologi::Draf.boleh_ke(StatusOrderRadiologi::Dibatalkan));
    assert!(!StatusOrderRadiologi::Draf.boleh_ke(StatusOrderRadiologi::SelesaiDibaca));
    assert!(StatusOrderRadiologi::Diverifikasi.boleh_ke(StatusOrderRadiologi::SelesaiDibaca));
    assert!(!StatusOrderRadiologi::SelesaiDibaca.boleh_ke(StatusOrderRadiologi::Draf));
    assert!(StatusOrderRadiologi::SelesaiDibaca.sudah_final());
    assert_eq!(
        domain::prioritas_dari("darurat").batas_jam(),
        1,
        "target baca darurat satu jam"
    );
    assert_eq!(domain::prioritas_dari("asal").bobot(), 1, "nilai asing dianggap rutin");
}

/// Nama hari menurut tanggal.
#[test]
fn nilai_nama_hari_tanggal() {
    assert_eq!(domain::nama_hari(date(2026, 12, 7)), "senin");
    assert_eq!(domain::nama_hari(date(2026, 12, 13)), "minggu");
    assert_eq!(domain::HARIS.len(), 7);
}

/// Status hasil laboratorium: hanya yang sudah final atau tidak valid yang terkunci.
#[test]
fn nilai_status_hasil_final() {
    assert!(!StatusHasilLab::BelumFinal.final_());
    assert!(StatusHasilLab::SudahFinal.final_());
    assert!(StatusHasilLab::TidakValid.final_());
    assert!(!StatusHasilLab::BelumAda.final_());
}
