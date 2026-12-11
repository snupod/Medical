//! Aturan sdm_payroll yang murni: kalkulator PPh 21 (TER dan progresif), alur status penelitian,
//! STR aktif, dan jam absensi. Tanpa framework; waktu "sekarang" diberikan pemanggil.

use jiff::civil::{Date, Time};

use crate::kernel::galat::{Galat, JenisGalat};

/// PTKP setahun (rupiah) per status kawin/tanggungan (PP 58/2023).
const PTKP: [(&str, i64); 8] = [
    ("TK/0", 54_000_000),
    ("TK/1", 58_500_000),
    ("TK/2", 63_000_000),
    ("TK/3", 67_500_000),
    ("K/0", 58_500_000),
    ("K/1", 63_000_000),
    ("K/2", 67_500_000),
    ("K/3", 72_000_000),
];

/// Batas biaya jabatan: 5%, maks Rp500 ribu sebulan dan Rp6 juta setahun.
const BIAYA_JABATAN_PERSEN: f64 = 0.05;
const BIAYA_JABATAN_MAKS_BULAN: f64 = 500_000.0;
const BIAYA_JABATAN_MAKS_TAHUN: f64 = 6_000_000.0;

/// Tarif progresif Pasal 17 UU HPP: [batas_atas_lapisan, tarif].
const LAPISAN: [(i64, f64); 5] = [
    (60_000_000, 0.05),
    (250_000_000, 0.15),
    (500_000_000, 0.25),
    (5_000_000_000, 0.30),
    (i64::MAX, 0.35),
];

/// Kategori tarif efektif rata-rata (TER) menurut status PTKP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KategoriTer {
    A,
    B,
    C,
}

impl KategoriTer {
    fn tabel(self) -> &'static [(i64, f64)] {
        match self {
            Self::A => &TER_A,
            Self::B => &TER_B,
            Self::C => &TER_C,
        }
    }
}

/// Kategori TER menurut status PTKP awal tahun pajak; `None` bila statusnya tidak dikenal.
pub fn kategori_ter(status: &str) -> Option<KategoriTer> {
    match status {
        "TK/0" | "TK/1" | "K/0" => Some(KategoriTer::A),
        "TK/2" | "TK/3" | "K/1" | "K/2" => Some(KategoriTer::B),
        "K/3" => Some(KategoriTer::C),
        _ => None,
    }
}

/// Status PTKP yang sah.
pub fn status_valid() -> Vec<String> {
    PTKP.iter().map(|(status, _)| (*status).to_owned()).collect()
}

fn ptkp(status: &str) -> Option<i64> {
    PTKP.iter().find(|(nama, _)| *nama == status).map(|(_, nilai)| *nilai)
}

/// Hasil PPh 21 sebulan dengan tarif TER.
#[derive(Debug, PartialEq)]
pub struct HasilTer {
    pub kategori: KategoriTer,
    pub tarif: f64,
    pub pph21: f64,
}

/// Hitung PPh 21 sebulan memakai TER atas penghasilan bruto sebulan (gaji + tunjangan, termasuk
/// bonus/THR bulan itu), tanpa pengurang biaya jabatan/PTKP. Pegawai tanpa NPWP dikenai 20% lebih
/// tinggi.
pub fn hitung_ter_bulanan(bruto: f64, status: &str, npwp: bool) -> Result<HasilTer, Galat> {
    let kategori = kategori_ter(status).ok_or_else(|| status_tak_kenal(status))?;
    if bruto < 0.0 {
        return Err(Galat::baru(JenisGalat::TidakValid, "Bruto tidak boleh negatif."));
    }
    let tarif = tarif_ter(kategori, bruto);
    let mut pajak = bruto * tarif;
    if !npwp && pajak > 0.0 {
        pajak *= 1.2;
    }

    Ok(HasilTer {
        kategori,
        tarif,
        pph21: bulatkan_dua(pajak),
    })
}

/// Hasil PPh 21 bulanan dihitung progresif dari PKP disetahunkan.
#[derive(Debug, PartialEq)]
pub struct HasilProgresif {
    pub ptkp: i64,
    pub biaya_jabatan: f64,
    pub pkp_setahun: i64,
    pub pph21_setahun: f64,
    pub pph21_sebulan: f64,
}

/// Hitung PPh 21 sebulan dari penghasilan bruto sebulan: biaya jabatan 5% (maks Rp500 ribu),
/// kurangi iuran pensiun, disetahunkan, kurangi PTKP, dibulatkan turun ke ribuan, tarif progresif,
/// lalu dibagi dua belas.
pub fn hitung_bulanan(bruto: f64, status: &str, iuran_pensiun: f64, npwp: bool) -> Result<HasilProgresif, Galat> {
    let ptkp = ptkp(status).ok_or_else(|| status_tak_kenal(status))?;
    if bruto < 0.0 || iuran_pensiun < 0.0 {
        return Err(Galat::baru(
            JenisGalat::TidakValid,
            "Bruto dan iuran pensiun tidak boleh negatif.",
        ));
    }

    let biaya_jabatan = (bruto * BIAYA_JABATAN_PERSEN).min(BIAYA_JABATAN_MAKS_BULAN);
    let neto = (bruto - biaya_jabatan - iuran_pensiun).max(0.0);
    let pkp = pkp_setahun(neto * 12.0, ptkp);
    let mut pph_setahun = progresif(pkp);
    if !npwp && pph_setahun > 0.0 {
        pph_setahun *= 1.2;
    }

    Ok(HasilProgresif {
        ptkp,
        biaya_jabatan: bulatkan_dua(biaya_jabatan),
        pkp_setahun: pkp,
        pph21_setahun: bulatkan_dua(pph_setahun),
        pph21_sebulan: bulatkan_dua(pph_setahun / 12.0),
    })
}

/// Hasil PPh 21 setahun untuk rekonsiliasi masa pajak terakhir.
#[derive(Debug, PartialEq)]
pub struct HasilTahunan {
    pub ptkp: i64,
    pub biaya_jabatan: f64,
    pub pkp: i64,
    pub pph21_setahun: f64,
}

/// Hitung PPh 21 setahun dari total bruto + iuran setahun: biaya jabatan 5% (maks Rp6 juta),
/// kurangi PTKP, tarif progresif. Tanpa NPWP +20%.
pub fn hitung_setahun(bruto_setahun: f64, status: &str, iuran_setahun: f64, npwp: bool) -> Result<HasilTahunan, Galat> {
    let ptkp = ptkp(status).ok_or_else(|| status_tak_kenal(status))?;
    if bruto_setahun < 0.0 || iuran_setahun < 0.0 {
        return Err(Galat::baru(
            JenisGalat::TidakValid,
            "Bruto dan iuran setahun tidak boleh negatif.",
        ));
    }

    let biaya_jabatan = (bruto_setahun * BIAYA_JABATAN_PERSEN).min(BIAYA_JABATAN_MAKS_TAHUN);
    let neto = (bruto_setahun - biaya_jabatan - iuran_setahun).max(0.0);
    let pkp = pkp_setahun(neto, ptkp);
    let mut pajak = progresif(pkp);
    if !npwp && pajak > 0.0 {
        pajak *= 1.2;
    }

    Ok(HasilTahunan {
        ptkp,
        biaya_jabatan: bulatkan_dua(biaya_jabatan),
        pkp,
        pph21_setahun: bulatkan_dua(pajak),
    })
}

/// PKP disetahunkan: pembulatan turun ke ribuan, tidak pernah di bawah nol.
fn pkp_setahun(neto_setahun: f64, ptkp: i64) -> i64 {
    let sisa = neto_setahun - ptkp as f64;
    ((sisa / 1000.0).floor() * 1000.0).max(0.0) as i64
}

/// Tarif progresif Pasal 17 atas PKP.
fn progresif(pkp: i64) -> f64 {
    let mut pajak = 0.0;
    let mut sisa = pkp;
    let mut bawah = 0;
    for &(atas, tarif) in LAPISAN.iter() {
        if sisa <= 0 {
            break;
        }
        let lapis = (sisa.min(atas - bawah)) as f64;
        pajak += lapis * tarif;
        sisa -= lapis as i64;
        bawah = atas;
    }
    pajak
}

/// Tarif TER untuk kategori tertentu pada bruto tertentu: lapisan pertama yang batas atasnya tidak
/// dilampaui bruto.
fn tarif_ter(kategori: KategoriTer, bruto: f64) -> f64 {
    kategori
        .tabel()
        .iter()
        .find(|&&(atas, _)| bruto <= atas as f64)
        .map(|&(_, tarif)| tarif)
        .unwrap_or(0.34)
}

/// Dua angka desimal, seperti `round()` PHP.
fn bulatkan_dua(nilai: f64) -> f64 {
    (nilai * 100.0).round() / 100.0
}

fn status_tak_kenal(status: &str) -> Galat {
    Galat::baru(JenisGalat::TidakValid, format!("Status PTKP {status} tidak dikenal."))
}

/// Tabel TER bulanan PMK 168/2023: [batas_atas_bruto, tarif] per kategori.
static TER_A: [(i64, f64); 44] = [
    (5_400_000, 0.0),
    (5_650_000, 0.0025),
    (5_950_000, 0.005),
    (6_300_000, 0.0075),
    (6_750_000, 0.01),
    (7_500_000, 0.0125),
    (8_550_000, 0.015),
    (9_650_000, 0.0175),
    (10_050_000, 0.02),
    (10_350_000, 0.0225),
    (10_700_000, 0.025),
    (11_050_000, 0.03),
    (11_600_000, 0.035),
    (12_500_000, 0.04),
    (13_750_000, 0.05),
    (15_100_000, 0.06),
    (16_950_000, 0.07),
    (19_750_000, 0.08),
    (24_150_000, 0.09),
    (26_450_000, 0.10),
    (28_000_000, 0.11),
    (30_050_000, 0.12),
    (32_400_000, 0.13),
    (35_400_000, 0.14),
    (39_100_000, 0.15),
    (43_850_000, 0.16),
    (47_800_000, 0.17),
    (51_400_000, 0.18),
    (56_300_000, 0.19),
    (62_200_000, 0.20),
    (68_600_000, 0.21),
    (77_500_000, 0.22),
    (89_000_000, 0.23),
    (103_000_000, 0.24),
    (125_000_000, 0.25),
    (157_000_000, 0.26),
    (206_000_000, 0.27),
    (337_000_000, 0.28),
    (454_000_000, 0.29),
    (550_000_000, 0.30),
    (695_000_000, 0.31),
    (910_000_000, 0.32),
    (1_400_000_000, 0.33),
    (i64::MAX, 0.34),
];
static TER_B: [(i64, f64); 40] = [
    (6_200_000, 0.0),
    (6_500_000, 0.0025),
    (6_850_000, 0.005),
    (7_300_000, 0.0075),
    (9_200_000, 0.01),
    (10_750_000, 0.015),
    (11_250_000, 0.02),
    (11_600_000, 0.025),
    (12_600_000, 0.03),
    (13_600_000, 0.04),
    (14_950_000, 0.05),
    (16_400_000, 0.06),
    (18_450_000, 0.07),
    (21_850_000, 0.08),
    (26_000_000, 0.09),
    (27_700_000, 0.10),
    (29_350_000, 0.11),
    (31_450_000, 0.12),
    (33_950_000, 0.13),
    (37_100_000, 0.14),
    (41_100_000, 0.15),
    (45_800_000, 0.16),
    (49_500_000, 0.17),
    (53_800_000, 0.18),
    (58_500_000, 0.19),
    (64_000_000, 0.20),
    (71_000_000, 0.21),
    (80_000_000, 0.22),
    (93_000_000, 0.23),
    (109_000_000, 0.24),
    (129_000_000, 0.25),
    (163_000_000, 0.26),
    (211_000_000, 0.27),
    (374_000_000, 0.28),
    (459_000_000, 0.29),
    (555_000_000, 0.30),
    (704_000_000, 0.31),
    (957_000_000, 0.32),
    (1_405_000_000, 0.33),
    (i64::MAX, 0.34),
];
static TER_C: [(i64, f64); 41] = [
    (6_600_000, 0.0),
    (6_950_000, 0.0025),
    (7_350_000, 0.005),
    (7_800_000, 0.0075),
    (8_850_000, 0.01),
    (9_800_000, 0.0125),
    (10_950_000, 0.015),
    (11_200_000, 0.0175),
    (12_050_000, 0.02),
    (12_950_000, 0.03),
    (14_150_000, 0.04),
    (15_550_000, 0.05),
    (17_050_000, 0.06),
    (19_500_000, 0.07),
    (22_700_000, 0.08),
    (26_600_000, 0.09),
    (28_100_000, 0.10),
    (30_100_000, 0.11),
    (32_600_000, 0.12),
    (35_400_000, 0.13),
    (38_900_000, 0.14),
    (43_000_000, 0.15),
    (47_400_000, 0.16),
    (51_200_000, 0.17),
    (55_800_000, 0.18),
    (60_400_000, 0.19),
    (66_700_000, 0.20),
    (74_500_000, 0.21),
    (83_200_000, 0.22),
    (95_600_000, 0.23),
    (110_000_000, 0.24),
    (134_000_000, 0.25),
    (169_000_000, 0.26),
    (221_000_000, 0.27),
    (390_000_000, 0.28),
    (463_000_000, 0.29),
    (561_000_000, 0.30),
    (709_000_000, 0.31),
    (965_000_000, 0.32),
    (1_419_000_000, 0.33),
    (i64::MAX, 0.34),
];

/// Status penelitian dan alurnya: draft → berjalan → selesai.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusPenelitian {
    Draft,
    Berjalan,
    Selesai,
}

impl StatusPenelitian {
    /// Status menurut teks form; `None` bila tidak dikenal.
    pub fn dari(nilai: &str) -> Option<Self> {
        match nilai {
            "draft" => Some(Self::Draft),
            "berjalan" => Some(Self::Berjalan),
            "selesai" => Some(Self::Selesai),
            _ => None,
        }
    }

    /// Teks yang disimpan pada kolom `status`.
    pub const fn nilai(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Berjalan => "berjalan",
            Self::Selesai => "selesai",
        }
    }

    /// Status berikut yang sah; `None` berarti tidak ada kelanjutan.
    pub const fn berikut(self) -> Option<Self> {
        match self {
            Self::Draft => Some(Self::Berjalan),
            Self::Berjalan => Some(Self::Selesai),
            Self::Selesai => None,
        }
    }
}

/// Transisi status penelitian yang sah; bila sama, dibiarkan; bila tidak sah, galat.
pub fn ubah_status_penelitian(kini: StatusPenelitian, tujuan: StatusPenelitian) -> Result<StatusPenelitian, Galat> {
    if kini == tujuan {
        return Ok(kini);
    }
    match kini.berikut() {
        Some(berikut) if berikut == tujuan => Ok(tujuan),
        _ => Err(Galat::baru(
            JenisGalat::TidakValid,
            "Transisi status penelitian tidak sah.",
        )),
    }
}

/// STR aktif: nomor terdaftar dan masa berlakunya belum lewat. `mulai` di masa depan belum aktif;
/// tanpa `berakhir` dianggap berlaku tanpa batas.
pub fn str_aktif(mulai: Option<Date>, berakhir: Option<Date>, hari_ini: Date) -> bool {
    if mulai.is_some_and(|mulai| mulai > hari_ini) {
        return false;
    }
    berakhir.is_none_or(|berakhir| berakhir >= hari_ini)
}

/// Jam absensi menurut masukan; bila tidak dikirim, pemanggil memberi jam sekarang.
/// `H:i` dilengkapi detik nol, teks yang tidak sah ditolak.
pub fn jam_absensi(waktu: Option<&str>, sekarang: Time) -> Result<Time, Galat> {
    let teks = match waktu {
        Some(waktu) if !waktu.trim().is_empty() => waktu.trim().to_owned(),
        _ => return Ok(sekarang),
    };
    let bagian: Vec<i8> = teks
        .split(':')
        .map(|n| n.parse::<i8>())
        .collect::<Result<_, _>>()
        .map_err(|_| jam_tidak_sah())?;
    if bagian.is_empty() || bagian.len() > 3 {
        return Err(jam_tidak_sah());
    }
    let jam = bagian[0];
    let menit = *bagian.get(1).unwrap_or(&0);
    let detik = bagian.get(2).copied().unwrap_or(0);
    if !(0..24).contains(&jam) || !(0..60).contains(&menit) || !(0..60).contains(&detik) {
        return Err(jam_tidak_sah());
    }
    Time::new(jam, menit, detik, 0).map_err(|_| jam_tidak_sah())
}

fn jam_tidak_sah() -> Galat {
    Galat::baru(JenisGalat::TidakValid, "Jam tidak sah.")
}

/// Waktu dari teks `H:i` atau `H:i:s`; teks yang tidak terbaca atau kosong menjadi kosong.
pub fn jam_teks(nilai: Option<&str>) -> Option<Time> {
    let teks = nilai.filter(|n| !n.trim().is_empty())?;
    let bagian: Vec<i8> = teks.split(':').filter_map(|n| n.parse::<i8>().ok()).collect();
    let jam = *bagian.first()?;
    let menit = bagian.get(1).copied().unwrap_or(0);
    let detik = bagian.get(2).copied().unwrap_or(0);
    let sah = (0..24).contains(&jam) && (0..60).contains(&menit) && (0..60).contains(&detik);
    sah.then(|| Time::new(jam, menit, detik, 0).ok()).flatten()
}

/// Jam keluar tidak boleh mendahului jam masuk.
pub fn keluar_terlalu_dini(jam_masuk: Time, jam_keluar: Time) -> bool {
    jam_masuk >= jam_keluar
}
