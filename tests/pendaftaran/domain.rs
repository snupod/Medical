//! Test logika murni modul `pendaftaran` (tanpa aplikasi dan database).

use app::modules::pendaftaran::domain as d;

/// Nomor register memakai format `RRR-KK-JJMM-DDMMYY`.
#[test]
fn nomor_register_mengikuti_format_lama() {
    assert_eq!(d::nomor_register("2026-12-14", "08:30", "01", 0), "001-01-0812-141226");
    // Jam lama: hanya digit diambil, dua digit pertama dipakai ("9:5" -> "95").
    assert_eq!(d::nomor_register("2026-12-14", "9:5", "02", 41), "042-02-9512-141226");
    assert_eq!(
        d::nomor_register("2025-01-05", "0705", "00", 999),
        "1000-00-0701-050125"
    );
}

/// Kode kelamin nomor register: `01` laki-laki, `02` perempuan, `00` bila tak diketahui.
#[test]
fn kode_kelamin_dari_namanya() {
    assert_eq!(d::kode_kelamin(Some("Laki-Laki")), "01");
    assert_eq!(d::kode_kelamin(Some("Perempuan")), "02");
    assert_eq!(d::kode_kelamin(Some("L")), "01");
    assert_eq!(d::kode_kelamin(Some("P")), "02");
    assert_eq!(d::kode_kelamin(None), "00");
    assert_eq!(d::kode_kelamin(Some("Tanpa Kelamin")), "00");
}

/// Pola antrian memerlukan prefix persis; nomor polos tanpa loket naik satu.
#[test]
fn pola_antrian_dan_nomor_polos() {
    assert_eq!(d::pola_antrian("A"), "^A-[0-9]+$");
    assert_eq!(d::pola_antrian("Loket B"), "^Loket B-[0-9]+$");
    assert_eq!(d::nomor_bare(0), "1");
    assert_eq!(d::nomor_bare(41), "42");
}

/// Prioritas papan: menunggu, hadir, lalu yang sudah diperiksa perawat.
#[test]
fn prioritas_papan_mengikuti_tahapan() {
    assert_eq!(d::prioritas_papan(1, 0), 1);
    // Seperti lama: status_panggil 0/1 selalu prioritas 1, apa pun status daftarnya.
    assert_eq!(d::prioritas_papan(2, 0), 1);
    assert_eq!(d::prioritas_papan(2, 2), 2);
    assert_eq!(d::prioritas_papan(2, 3), 3);
    assert_eq!(d::prioritas_papan(3, 3), 3);
}

/// Urutan menyelang-seling nomor antrian: `A-1`, `B-1`, `A-2`, `B-2`.
#[test]
fn komponen_antrian_menyelang_seling() {
    assert_eq!(d::komponen_antrian("A-1"), (Some(1), 0));
    assert_eq!(d::komponen_antrian("B-2"), (Some(2), 1));
    assert_eq!(
        d::komponen_antrian("12"),
        (Some(12), 25),
        "nomor polos masuk paling akhir"
    );
    assert_eq!(d::komponen_antrian(""), (None, 25));
}

/// Bypass finalisasi: indeks wajib menunjuk temuan yang bisa dilewati, alasan wajib bila ada
/// yang dilewati, dan indeks ganda dihitung sekali.
#[test]
fn bypass_finalisasi_diperiksa() {
    let temuan = vec![temuan("A", true), temuan("B", true), temuan("C", false)];

    // Tanpa bypass dan tanpa alasan: sah.
    assert_eq!(d::sah_bypass(&temuan, &[], None).expect("sah"), Vec::<usize>::new());

    // Bypass tanpa alasan ditolak.
    let galat = d::sah_bypass(&temuan, &[0], None).expect_err("alasan wajib");
    assert_eq!(galat.pesan, d::ALASAN_BYPASS_KOSONG);

    // Indeks ganda dihitung sekali; indeks di luar daftar ditolak.
    assert_eq!(
        d::sah_bypass(&temuan, &[0, 0, 1], Some("alasan tertulis")).expect("sah"),
        vec![0, 1]
    );
    let galat = d::sah_bypass(&temuan, &[9], Some("alasan tertulis")).expect_err("indeks asing");
    assert!(galat.pesan.contains("tidak menunjuk temuan"));

    // Aturan yang tidak bisa dilewati ditolak.
    let galat = d::sah_bypass(&temuan, &[2], Some("alasan tertulis")).expect_err("tidak boleh dilewati");
    assert_eq!(galat.pesan, "Aturan 'C' tidak dapat dilewati.");
}

/// Temuan yang tidak dilewati adalah yang memblokir; pesannya `label: pesan`.
#[test]
fn blokir_dan_pesan_penolakan() {
    let temuan = vec![temuan("Stok", true), temuan("Tanggal", false)];
    assert_eq!(d::yang_memblokir(&temuan, &[]).len(), 2);
    assert_eq!(d::yang_memblokir(&temuan, &[0]).len(), 1);
    assert_eq!(d::yang_memblokir(&temuan, &[0, 1]).len(), 0);

    let blokir = d::yang_memblokir(&temuan, &[0]);
    assert_eq!(
        d::pesan_penolakan(&blokir),
        "Finalisasi ditolak karena 1 pelanggaran keselamatan: Tanggal: periksa Tanggal."
    );
}

/// Jenis perawatan dinormalisasi dari nilai lama, dan halaman tujuannya mengikutinya.
#[test]
fn perawatan_dinormalisasi_dan_tujuannya() {
    assert_eq!(
        d::perawatan_dari_nilai(Some("Rawat Jalan")).as_deref(),
        Some("rawat_jalan")
    );
    assert_eq!(d::perawatan_dari_nilai(Some("ranap")).as_deref(), Some("rawat_inap"));
    assert_eq!(d::perawatan_dari_nilai(Some("IGD")).as_deref(), Some("igd"));
    assert_eq!(d::perawatan_dari_nilai(Some("aneh")), None);
    assert_eq!(d::perawatan_dari_nilai(None), None);

    assert_eq!(d::tujuan_setelah_daftar(Some("rawat_inap")), "/rawat-inap/tempat-tidur");
    assert_eq!(d::tujuan_setelah_daftar(Some("igd")), "/igd/triase");
    assert_eq!(
        d::tujuan_setelah_daftar(Some("ranap_kebidanan")),
        "/obstetri/persalinan"
    );
    assert_eq!(d::tujuan_setelah_daftar(None), "/pendaftaran");
}

/// Temuan contoh untuk test di atas.
fn temuan(label: &str, bisa_dilewati: bool) -> d::Temuan {
    d::Temuan {
        jenis: label.to_owned(),
        kode: label.to_owned(),
        label: label.to_owned(),
        pesan: format!("periksa {label}"),
        context: None,
        bisa_dilewati,
    }
}
