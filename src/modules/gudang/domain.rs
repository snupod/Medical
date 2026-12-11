//! Logika inti modul gudang: perhitungan harga jual pembelian, penambahan FEFO, mesin
//! keadaan opname, depresiasi aset, dan format nomor dokumen. Murni: tanpa akses data.

/// Kondisi fisik aset yang diakui.
pub const KONDISI_ASET: [&str; 4] = ["baik", "rusak_ringan", "rusak_berat", "hilang"];

/// Status opname; nomor dan teksnya meniru aplikasi lama.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusOpname {
    Batal,
    Proses,
    Final,
}

impl StatusOpname {
    /// Teks kolom `status` seperti lama.
    pub fn teks(self) -> &'static str {
        match self {
            Self::Batal => "batal",
            Self::Proses => "proses",
            Self::Final => "final",
        }
    }

    /// Baca status dari kolom; teks tak dikenal diperlakukan sebagai `proses`.
    pub fn dari(teks: &str) -> Self {
        match teks {
            "batal" => Self::Batal,
            "final" => Self::Final,
            _ => Self::Proses,
        }
    }
}

/// Satu kegagalan aturan domain beserta pesan yang terbaca pengguna (persis sama
/// dengan aplikasi lama).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pelanggaran {
    pub pesan: String,
}

impl Pelanggaran {
    pub fn baru(pesan: impl Into<String>) -> Self {
        Self { pesan: pesan.into() }
    }
}

/// Metode hitung harga dasar (kolom `metode_hna` lama): 1 harga satuan, 2 plus PPN,
/// 3 dikurangi diskon, 4 dikurangi diskon lalu ditambah PPN atas harga setelah diskon.
/// Mengembalikan `(harga dasar, diskon, ppn)`; komponen ppn nominal PPN per barang
/// (metode 2 dan 4, nol selainnya) seperti `$PPNbarang` aplikasi lama.
pub fn harga_dasar(
    metode: u8,
    harga_satuan: f64,
    diskon_persen: f64,
    diskon_rupiah: f64,
    ppn_persen: f64,
) -> (f64, f64, f64) {
    let mut diskon = 0.0;
    let mut ppn = 0.0;
    let dasar = match metode {
        2 => {
            ppn = harga_satuan * (ppn_persen / 100.0);
            harga_satuan + ppn
        }
        3 => {
            diskon = if diskon_persen > 0.0 {
                harga_satuan * (diskon_persen / 100.0)
            } else {
                diskon_rupiah
            };
            (harga_satuan - diskon).max(0.0)
        }
        4 => {
            diskon = if diskon_persen > 0.0 {
                harga_satuan * (diskon_persen / 100.0)
            } else {
                diskon_rupiah
            };
            let setelah_diskon = (harga_satuan - diskon).max(0.0);
            ppn = setelah_diskon * (ppn_persen / 100.0);
            setelah_diskon + ppn
        }
        _ => harga_satuan,
    };

    (dasar, diskon, ppn)
}

/// Harga jual satu tingkat: harga dasar ditambah persen, dibulatkan ke atas seperti lama.
pub fn harga_jual(harga_dasar: f64, persen: f64) -> f64 {
    (harga_dasar * (1.0 + persen / 100.0)).ceil()
}

/// Persentase depresiasi aset per tahun (garis lurus).
const PROSENTASE_DEPRESIASI: f64 = 5.0;
/// Batas tahun depresiasi supaya nilai aset tidak pernah negatif.
const BATAS_UMUR_TAHUN: i64 = 20;

/// Nilai aset dengan depresiasi garis lurus; aset tanpa umur dianggap tetap bernilai penuh.
///
/// TODO(wiring): hitungan depresiasi aset inventaris belum dipasang pada aksi modul ini.
#[allow(dead_code)]
pub fn nilai_aset(harga_beli: f64, umur_tahun: Option<i64>) -> f64 {
    let Some(umur) = umur_tahun.filter(|umur| *umur >= 1) else {
        return (harga_beli * 100.0).round() / 100.0;
    };

    let selama_tahun = umur.min(BATAS_UMUR_TAHUN) as f64;
    let nilai = harga_beli - (harga_beli * (PROSENTASE_DEPRESIASI / 100.0) * selama_tahun);

    nilai.max(0.0).round_2()
}

trait Bulat2 {
    fn round_2(self) -> f64;
}

#[allow(dead_code)]
impl Bulat2 for f64 {
    fn round_2(self) -> f64 {
        (self * 100.0).round() / 100.0
    }
}

/// Bagian satu kebutuhan ke banyak baris stok: ambil sebanyak mungkin dari tiap baris
/// berurut (FEFO); hasilnya pasangan `(nomor urut baris, diambil)`.
pub fn bagi_feefo(kebutuhan: f64, tersedia: &[f64]) -> Vec<(usize, f64)> {
    let mut sisa = kebutuhan;
    let mut hasil = Vec::new();
    for (urut, qty) in tersedia.iter().enumerate() {
        if sisa <= 0.0 {
            break;
        }
        let diambil = qty.min(sisa);
        if diambil <= 0.0 {
            continue;
        }
        hasil.push((urut, diambil));
        sisa -= diambil;
    }
    hasil
}

/// Jumlah yang belum terpenuhi setelah pembagian (bila stok tidak cukup).
pub fn sisa_kebutuhan(kebutuhan: f64, pembagian: &[(usize, f64)]) -> f64 {
    kebutuhan - pembagian.iter().map(|(_, diambil)| *diambil).sum::<f64>()
}

/// Nomor berikutnya setelah nomor terakhir dengan awalan yang sama, ditulis selebar
/// `lebar` digit: `AWAL-0001` untuk lebar 4. Nomor terakhir hanya diakui bila
/// sufiksnya tepat `lebar` digit angka (pola lama `/^AWAL-(\d{4})$/` untuk kode
/// barang); tanpa pengakuan yang sah, nomor mulai dari 1.
pub fn nomor_berikut(awalan: &str, terakhir: Option<&str>, lebar: usize) -> String {
    let nomor = terakhir
        .and_then(|teks| teks.strip_prefix(awalan))
        .filter(|sisa| sisa.len() == lebar && sisa.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|sisa| sisa.parse::<u32>().ok())
        .map_or(1, |nomor| nomor + 1);

    format!("{awalan}{nomor:0width$}", width = lebar)
}

/// Nomor berikutnya dari kode berbentuk `AWAL-tanggal-nomor` (misal `KKA-20261209-00003`);
/// bagian tanggal dipertahankan dari `awalan` penuh yang sudah memuatnya.
pub fn nomor_berikut_tanggal(awalan: &str, terakhir: Option<&str>) -> String {
    let nomor = terakhir
        .and_then(|teks| teks.rsplit('-').next())
        .and_then(|sisa| sisa.parse::<u32>().ok())
        .map(|nomor| nomor + 1)
        .unwrap_or(1);

    format!("{awalan}{nomor:05}")
}

/// Bersihkan teks nominal menjadi angka: simbol dan spasi dibuang, pemisah ribuan
/// dibuang, pemisah desimal dipertahankan. Format Indonesia (`12.500`,
/// `12.500,75`) dan format mesin (`12.5`, `12,500.75`) sama-sama diterima; satu
/// pemisah dengan tepat tiga digit di belakangnya dibaca sebagai pemisah ribuan,
/// sisanya sebagai desimal, agar masukan desimal mentah pemanggil tidak berubah.
pub fn angka_dari(teks: &str) -> f64 {
    let bersih: String = teks
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',' || *c == '-')
        .collect();
    let ada_titik = bersih.contains('.');
    let ada_koma = bersih.contains(',');
    let normal: String = if ada_titik && ada_koma {
        // Pemisah yang muncul terakhir adalah pemisah desimal.
        if bersih.rfind(',').unwrap_or(0) > bersih.rfind('.').unwrap_or(0) {
            bersih.replace('.', "").replace(',', ".")
        } else {
            bersih.replace(',', "")
        }
    } else if ada_koma {
        let ribuan = bersih.matches(',').count() > 1 || bersih.split(',').nth(1).is_some_and(|sisa| sisa.len() == 3);
        if ribuan {
            bersih.replace(',', "")
        } else {
            bersih.replace(',', ".")
        }
    } else if ada_titik {
        let ribuan = bersih.matches('.').count() > 1 || bersih.split('.').nth(1).is_some_and(|sisa| sisa.len() == 3);
        if ribuan { bersih.replace('.', "") } else { bersih }
    } else {
        bersih
    };
    normal.parse().unwrap_or(0.0)
}

/// Persen dari teks bersimbol `%`; tanpa simbol berarti persen itu sendiri bila `berpersen`.
pub fn persen_dari(teks: &str) -> (f64, bool) {
    let berpersen = teks.contains('%');
    let angka: String = teks.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
    let nilai = angka.parse().unwrap_or(0.0);

    (nilai, berpersen)
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn harga_dasar_mengikuti_metode_hna() {
        // Komponen ketiga nominal PPN per barang (metode 2/4), nol selainnya.
        let (dasar, diskon, ppn) = harga_dasar(2, 100.0, 0.0, 0.0, 10.0);
        assert_eq!((dasar, diskon, ppn), (110.0, 0.0, 10.0));

        let (dasar, diskon, ppn) = harga_dasar(3, 100.0, 10.0, 0.0, 0.0);
        assert_eq!((dasar, diskon, ppn), (90.0, 10.0, 0.0));

        // Metode 4: 100 - 10 = 90, PPN 10% atas 90 = 9, jadi dasar 99.
        assert_eq!(harga_dasar(4, 100.0, 0.0, 10.0, 10.0), (99.0, 10.0, 9.0));

        assert_eq!(harga_dasar(1, 100.0, 50.0, 50.0, 50.0), (100.0, 0.0, 0.0));
    }

    #[test]
    fn harga_jual_dibulatkan_ke_atas() {
        assert_eq!(harga_jual(100.1, 5.0), 106.0);
    }

    #[test]
    fn depresiasi_aset_terbatas_dua_puluh_tahun() {
        assert_eq!(nilai_aset(1_000_000.0, Some(3)), 850_000.0);
        assert_eq!(nilai_aset(1_000_000.0, Some(100)), 0.0);
        assert_eq!(nilai_aset(1_000_000.0, None), 1_000_000.0);
        assert_eq!(nilai_aset(1_000_000.0, Some(0)), 1_000_000.0);
    }

    #[test]
    fn feefo_menghabiskan_batch_terdekat_lebih_dulu() {
        let bagian = bagi_feefo(15.0, &[5.0, 0.0, 12.0]);
        assert_eq!(bagian, vec![(0, 5.0), (2, 10.0)]);
        assert!((sisa_kebutuhan(15.0, &bagian) - 0.0).abs() < f64::EPSILON);

        let kurang = bagi_feefo(20.0, &[5.0, 5.0]);
        assert!((sisa_kebutuhan(20.0, &kurang) - 10.0).abs() < f64::EPSILON);
    }

    #[test]
    fn nomor_berikut_melanjutkan_nomor_terakhir() {
        assert_eq!(nomor_berikut("INV-20261209-", None, 5), "INV-20261209-00001");
        assert_eq!(
            nomor_berikut("INV-20261209-", Some("INV-20261209-00007"), 5),
            "INV-20261209-00008"
        );
        assert_eq!(
            nomor_berikut_tanggal("KKA-20261209-", Some("KKA-20261209-00003")),
            "KKA-20261209-00004"
        );
        assert_eq!(nomor_berikut_tanggal("RTR-20261209-", None), "RTR-20261209-00001");
    }

    #[test]
    fn angka_dari_membuang_simbol() {
        assert_eq!(angka_dari("Rp 12.500"), 12500.0);
        assert_eq!(angka_dari("Rp 1.250.000"), 1_250_000.0);
        assert_eq!(angka_dari("Rp 12.500,75"), 12500.75);
        // Masukan desimal mentah pemanggil tetap dibaca sebagai desimal.
        assert_eq!(angka_dari("12.5"), 12.5);
        assert_eq!(persen_dari("5%"), (5.0, true));
        assert_eq!(persen_dari("7"), (7.0, false));
    }

    #[test]
    fn status_opname_dari_dan_ke_teks() {
        assert_eq!(StatusOpname::dari("final"), StatusOpname::Final);
        assert_eq!(StatusOpname::dari("batal"), StatusOpname::Batal);
        assert_eq!(StatusOpname::dari("entah"), StatusOpname::Proses);
        assert_eq!(StatusOpname::Final.teks(), "final");
    }
}
