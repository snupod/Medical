//! Aturan laporan yang murni: indikator hunian (BOR, ALOS, TOI, BTO) dan normalisasi kode
//! ICD-10 untuk RL golongan sebab penyakit.

use crate::kernel::galat::{Galat, JenisGalat};

/// Jenis laporan SIRS yang sah.
pub const JENIS_SIRS: &[&str] = &["RL1", "RL2", "RL3", "RL4", "RL5"];

/// Episode admisi untuk hitung indikator; tanggal dalam hari unix, kosong berarti masih
/// dirawat.
#[derive(Clone, Copy, Debug)]
pub struct Episode {
    pub masuk: i64,
    pub keluar: Option<i64>,
    /// Pasien meninggal pada episode ini; dihitung server dari `cara_keluar` admisi.
    #[allow(dead_code)]
    pub meninggal: bool,
}

/// Keadaan tempat tidur satu tanggal.
#[derive(Clone, Copy, Debug)]
pub struct KeadaanTidur {
    pub total_bed: i64,
    pub terisi: i64,
}

/// Indikator hunian satu tanggal.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Indikator {
    pub total_bed: i64,
    pub terisi: i64,
    pub masuk: i64,
    pub keluar: i64,
    pub mati: i64,
    pub bor: f64,
    pub alos: f64,
    pub toi: f64,
    pub bto: f64,
}

/// Keadaan masukan hitung indikator: tanggal acuan (hari unix) dan awal bulannya.
#[derive(Clone, Copy, Debug)]
pub struct AcuanIndikator {
    pub tanggal: i64,
    pub awal_bulan: i64,
}

/// Hitung indikator hunian seperti `LayananSirs::hitungIndikator` aplikasi lama: BOR dari
/// status fisik tempat tidur; ALOS/TOI/BTO dari episode periode sampai tanggal acuan.
pub fn indikator(
    acuan: AcuanIndikator,
    tidur: KeadaanTidur,
    episode: &[Episode],
    keluar_acuan: i64,
    masuk_acuan: i64,
    mati_acuan: i64,
) -> Indikator {
    let hari_terlewati = (acuan.tanggal - acuan.awal_bulan) + 1;
    let bed_hari = tidur.total_bed * hari_terlewati.max(1);

    let hari_perawatan: i64 = episode.iter().map(|e| hari_episode(e, acuan)).sum();

    let bor = if tidur.total_bed > 0 {
        bulat2(tidur.terisi as f64 / tidur.total_bed as f64 * 100.0)
    } else {
        0.0
    };
    let alos = if keluar_acuan > 0 {
        bulat2(hari_perawatan as f64 / keluar_acuan as f64)
    } else {
        0.0
    };
    let toi = if keluar_acuan > 0 {
        bulat2((bed_hari - hari_perawatan) as f64 / keluar_acuan as f64)
    } else {
        0.0
    };
    let bto = if tidur.total_bed > 0 {
        bulat2(keluar_acuan as f64 / tidur.total_bed as f64)
    } else {
        0.0
    };

    Indikator {
        total_bed: tidur.total_bed,
        terisi: tidur.terisi,
        masuk: masuk_acuan,
        keluar: keluar_acuan,
        mati: mati_acuan,
        bor,
        alos,
        toi,
        bto,
    }
}

/// Hari perawatan satu episode yang beririsan dengan rentang [awal, acuan]; episode yang
/// masih berjalan dihitung sampai acuan.
fn hari_episode(episode: &Episode, acuan: AcuanIndikator) -> i64 {
    if episode.masuk > acuan.tanggal {
        return 0;
    }
    let mulai = episode.masuk.max(acuan.awal_bulan);
    let selesai = episode.keluar.unwrap_or(acuan.tanggal).min(acuan.tanggal);
    if selesai < mulai {
        return 0;
    }
    selesai - mulai + 1
}

/// Hari unix (epoch 1970-01-01 = hari 0) dari tanggal kalender; dasar hitung lama perawatan.
pub fn hari_unix(tanggal: jiff::civil::Date) -> i64 {
    tanggal
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .expect("tengah malam UTC selalu sah")
        .timestamp()
        .as_second()
        / 86_400
}

/// Awal bulan tanggal acuan sebagai hari unix (epoch 1970-01-01 = hari 0).
pub fn awal_bulan_tanggal(tanggal: jiff::civil::Date) -> i64 {
    hari_unix(jiff::civil::date(tanggal.year(), tanggal.month(), 1))
}

/// Kode ICD-10 dinormalisasi menjadi huruf + dua digit (A06.4 -> A06) untuk pencocokan
/// katalog RL; kode tanpa pasangan huruf-dua digit tidak dipetakan.
///
/// TODO(wiring): dipakai pencocokan katalog formulir RL yang halamannya belum diporting.
#[allow(dead_code)]
pub fn normalisasi_icd(kode: &str) -> Option<String> {
    let kode = kode.trim();
    let mut huruf = String::new();
    let mut digit = String::new();
    for c in kode.chars() {
        if huruf.is_empty() && c.is_ascii_alphabetic() {
            huruf.push(c.to_ascii_uppercase());
        } else if c.is_ascii_digit() {
            digit.push(c);
            if digit.len() == 2 {
                break;
            }
        } else {
            break;
        }
    }
    if huruf.is_empty() || digit.len() < 2 {
        return None;
    }

    Some(format!("{huruf}{digit}"))
}

/// Kode ICD-10 katalog cocok dengan kode baris SOAP: kode tunggal (`A09`) atau rentang
/// sederhana (`A51-A53`); rentang bercenteng belum dipecah seperti aplikasi lama.
///
/// TODO(wiring): dipakai pencocokan katalog formulir RL yang halamannya belum diporting.
#[allow(dead_code)]
pub fn icd_cocok(katalog: &str, kode: &str) -> bool {
    let katalog = katalog.trim();
    if katalog.is_empty() {
        return false;
    }
    if let Some((mulai, akhir)) = katalog.split_once('-')
        && mulai.len() >= 3
        && akhir.len() >= 3
    {
        let (mulai, akhir) = (mulai.to_owned(), akhir.to_owned());
        return mulai.as_str() <= kode && kode <= akhir.as_str();
    }

    katalog == kode
}

/// Validasi jenis dan periode laporan SIRS, pesan persis aplikasi lama.
pub fn cek_susun(jenis: &str, periode: &str) -> Result<(), Galat> {
    if !JENIS_SIRS.contains(&jenis) {
        return Err(Galat::baru(
            JenisGalat::AturanBisnis,
            "Jenis laporan SIRS tidak valid. Pilih RL1, RL2, RL3, RL4, atau RL5.".to_owned(),
        ));
    }
    let sah = periode.len() == 7
        && periode.as_bytes()[4] == b'-'
        && periode[..4].bytes().all(|b| b.is_ascii_digit())
        && periode[5..].bytes().all(|b| b.is_ascii_digit())
        && (1..=12).contains(&periode[5..].parse::<u8>().unwrap_or(0));
    if !sah {
        return Err(Galat::baru(
            JenisGalat::AturanBisnis,
            "Periode laporan SIRS tidak valid. Gunakan format YYYY-MM.".to_owned(),
        ));
    }
    Ok(())
}

/// Pembulatan dua desimal.
fn bulat2(nilai: f64) -> f64 {
    (nilai * 100.0).round() / 100.0
}
