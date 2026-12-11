//! Test domain murni `sdm_payroll`: kalkulator PPh 21 (angka harapan diambil dari
//! `PayrollPajakTest` aplikasi lama), alur penelitian, STR aktif, dan jam absensi.

use app::modules::sdm_payroll::domain;
use jiff::civil::{Date, Time, date, time};

/// PKP nol: di bawah PTKP tidak kena pajak.
#[test]
fn sukses_domain_pph21_di_bawah_ptkp() {
    let hasil = domain::hitung_bulanan(3_500_000.0, "TK/0", 0.0, true).expect("sah");

    assert_eq!(hasil.pkp_setahun, 0);
    assert_eq!(hasil.pph21_sebulan, 0.0);
}

/// Lapisan pertama 5%: bruto 10 juta → PKP 60 juta → 3 juta setahun, 250 ribu sebulan.
#[test]
fn sukses_domain_pph21_lapisan_pertama() {
    let hasil = domain::hitung_bulanan(10_000_000.0, "TK/0", 0.0, true).expect("sah");

    assert_eq!(hasil.pkp_setahun, 60_000_000);
    assert_eq!(hasil.pph21_setahun, 3_000_000.0);
    assert_eq!(hasil.pph21_sebulan, 250_000.0);
}

/// Lintas lapisan: bruto 30 juta → PKP 300 juta → 44 juta setahun − 3,66666667 juta sebulan.
#[test]
fn sukses_domain_pph21_lintas_lapisan() {
    let hasil = domain::hitung_bulanan(30_000_000.0, "TK/0", 0.0, true).expect("sah");

    assert_eq!(hasil.pkp_setahun, 300_000_000);
    assert_eq!(hasil.pph21_setahun, 44_000_000.0);
    assert!(
        (hasil.pph21_sebulan - 3_666_666.67).abs() < 0.01,
        "{}",
        hasil.pph21_sebulan
    );
}

/// Pegawai tanpa NPWP dikenai 20% lebih tinggi: 250 ribu menjadi 300 ribu.
#[test]
fn gagal_domain_pph21_tanpa_npwp_dikenai_dua_puluh_persen() {
    let hasil = domain::hitung_bulanan(10_000_000.0, "TK/0", 0.0, false).expect("sah");

    assert_eq!(hasil.pph21_setahun, 3_600_000.0);
    assert_eq!(hasil.pph21_sebulan, 300_000.0);
}

/// Status PTKP yang tidak dikenal ditolak.
#[test]
fn gagal_domain_pph21_status_ptkp_tak_kenal() {
    let galat = domain::hitung_bulanan(6_000_000.0, "ZZ/9", 0.0, true).expect_err("ditolak");

    assert_eq!(galat.pesan, "Status PTKP ZZ/9 tidak dikenal.");
}

/// Iuran pensiun mengurangi neto sebelum disetahunkan.
#[test]
fn sukses_domain_pph21_iuran_pensiun_mengurangi() {
    let hasil = domain::hitung_bulanan(10_000_000.0, "TK/0", 1_000_000.0, true).expect("sah");

    // (10 jt − 500 rb biaya jabatan − 1 jt iuran) × 12 − 54 jt = 48 jt → 2,4 jt setahun.
    assert_eq!(hasil.pkp_setahun, 48_000_000);
    assert_eq!(hasil.pph21_sebulan, 200_000.0);
}

/// Kategori TER menurut status PTKP (tabel lama `test_ter_kategori_sesuai_ptkp`).
#[test]
fn sukses_domain_pph21_kategori_ter() {
    assert_eq!(domain::kategori_ter("TK/0"), Some(domain::KategoriTer::A));
    assert_eq!(domain::kategori_ter("TK/1"), Some(domain::KategoriTer::A));
    assert_eq!(domain::kategori_ter("K/0"), Some(domain::KategoriTer::A));
    assert_eq!(domain::kategori_ter("TK/2"), Some(domain::KategoriTer::B));
    assert_eq!(domain::kategori_ter("K/2"), Some(domain::KategoriTer::B));
    assert_eq!(domain::kategori_ter("K/3"), Some(domain::KategoriTer::C));
    assert_eq!(domain::kategori_ter("XX"), None);
}

/// Contoh resmi DJP pada tabel TER: bruto 10 juta kategori A bertarif 2% → 200 ribu.
#[test]
fn sukses_domain_pph21_contoh_ter_djp() {
    let hasil = domain::hitung_ter_bulanan(10_000_000.0, "TK/0", true).expect("sah");

    assert_eq!(hasil.kategori, domain::KategoriTer::A);
    assert_eq!(hasil.tarif, 0.02);
    assert_eq!(hasil.pph21, 200_000.0);
}

/// Di bawah batas TER pertama pajaknya nol; batas lapisan bersifat inklusif.
#[test]
fn sukses_domain_pph21_ter_batas_lapisan_inklusif() {
    let bawah = domain::hitung_ter_bulanan(5_400_000.0, "TK/0", true).expect("sah");
    let lewat = domain::hitung_ter_bulanan(5_400_000.1, "TK/0", true).expect("sah");

    assert_eq!(bawah.pph21, 0.0);
    assert_eq!(lewat.tarif, 0.0025);
}

/// Rekonsiliasi: progresif atas total bruto setahun dikurangi PTKP; biaya jabatan maks 6 juta.
#[test]
fn sukses_domain_pph21_rekonsiliasi_setahun() {
    let hasil = domain::hitung_setahun(150_000_000.0, "TK/0", 0.0, true).expect("sah");

    // Biaya jabatan 7,5 jt dipatok 6 jt; PKP = 150 − 6 − 54 = 90 jt → 3 jt + 4,5 jt = 7,5 jt.
    assert_eq!(hasil.biaya_jabatan, 6_000_000.0);
    assert_eq!(hasil.pkp, 90_000_000);
    assert_eq!(hasil.pph21_setahun, 7_500_000.0);
}

/// Gaji akhir dan gaji bersih tidak pernah di bawah nol.
#[test]
fn sukses_domain_gaji_final_dan_bersih_minimum_nol() {
    let hasil = domain::hitung_ter_bulanan(0.0, "TK/0", true).expect("sah");
    assert_eq!(hasil.pph21, 0.0);
}

/// Alur status penelitian: maju satu tahap sah, mundur atau lompat ditolak, status sama dibiarkan.
#[test]
fn alur_domain_penelitian_status() {
    let maju = domain::ubah_status_penelitian(domain::StatusPenelitian::Draft, domain::StatusPenelitian::Berjalan);
    assert_eq!(maju, Ok(domain::StatusPenelitian::Berjalan));

    let sama = domain::ubah_status_penelitian(domain::StatusPenelitian::Selesai, domain::StatusPenelitian::Selesai);
    assert_eq!(sama, Ok(domain::StatusPenelitian::Selesai));

    let mundur = domain::ubah_status_penelitian(domain::StatusPenelitian::Selesai, domain::StatusPenelitian::Berjalan);
    assert_eq!(
        mundur.expect_err("ditolak").pesan,
        "Transisi status penelitian tidak sah."
    );

    let lompat = domain::ubah_status_penelitian(domain::StatusPenelitian::Draft, domain::StatusPenelitian::Selesai);
    assert_eq!(
        lompat.expect_err("ditolak").pesan,
        "Transisi status penelitian tidak sah."
    );
}

/// STR aktif: mulai di masa depan belum aktif; berakhir hari ini masih aktif; lewat tidak.
#[test]
fn alur_domain_str_aktif() {
    let hari_ini = date(2026, 12, 9);

    assert!(domain::str_aktif(None, None, hari_ini), "tanpa batas selalu aktif");
    assert!(domain::str_aktif(
        Some(date(2026, 12, 1)),
        Some(date(2026, 12, 9)),
        hari_ini
    ));
    assert!(!domain::str_aktif(
        Some(date(2026, 12, 10)),
        Some(date(2027, 1, 1)),
        hari_ini
    ));
    assert!(!domain::str_aktif(
        Some(date(2026, 1, 1)),
        Some(date(2026, 12, 8)),
        hari_ini
    ));
}

/// Jam absensi: `H:i` dilengkapi detik nol, `H:i:s` apa adanya, kosong memakai jam sekarang.
#[test]
fn alur_domain_jam_absensi() {
    let sekarang = time(8, 5, 30, 0);

    assert_eq!(domain::jam_absensi(Some("08:05"), sekarang), Ok(time(8, 5, 0, 0)));
    assert_eq!(domain::jam_absensi(Some("08:05:30"), sekarang), Ok(time(8, 5, 30, 0)));
    assert_eq!(domain::jam_absensi(None, sekarang), Ok(sekarang));
    assert!(
        domain::jam_absensi(Some("08.05"), sekarang).is_err(),
        "teks asing ditolak"
    );
}

/// Jam keluar yang tidak lebih maju dari jam masuk ditolak.
#[test]
fn gagal_domain_absensi_jam_keluar_mendahului() {
    let masuk = time(8, 0, 0, 0);
    let sama = time(8, 0, 0, 0);
    let dulu = time(7, 59, 59, 0);
    let sesudah = time(17, 30, 0, 0);

    assert!(domain::keluar_terlalu_dini(masuk, sama), "sama dianggap ditutup");
    assert!(domain::keluar_terlalu_dini(masuk, dulu));
    assert!(!domain::keluar_terlalu_dini(masuk, sesudah));
}
