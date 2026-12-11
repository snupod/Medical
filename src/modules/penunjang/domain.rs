//! Logika inti modul `penunjang` sebagai Rust murni: siklus status order, penilaian hasil
//! laboratorium terhadap rentang rujukan, alur radiologi, dan kategori gizi. Hanya bergantung
//! pada `std` dan crate `jiff`.

use jiff::civil::Date;

/// Status order pemeriksaan laboratorium.
///
/// Alur: draf → dikirim → sedang diproses → selesai (dibatalkan kapan saja sebelum selesai).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusOrderLab {
    Draf,
    Dikirim,
    SedangDiproses,
    Selesai,
    Dibatalkan,
}

impl StatusOrderLab {
    pub const fn value(self) -> &'static str {
        match self {
            Self::Draf => "draft",
            Self::Dikirim => "dikirim",
            Self::SedangDiproses => "sedang_diproses",
            Self::Selesai => "selesai",
            Self::Dibatalkan => "dibatalkan",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Draf => "Draf",
            Self::Dikirim => "Dikirim",
            Self::SedangDiproses => "Sedang Diproses",
            Self::Selesai => "Selesai",
            Self::Dibatalkan => "Dibatalkan",
        }
    }

    pub fn dari(value: &str) -> Option<Self> {
        Some(match value {
            "draft" => Self::Draf,
            "dikirim" => Self::Dikirim,
            "sedang_diproses" => Self::SedangDiproses,
            "selesai" => Self::Selesai,
            "dibatalkan" => Self::Dibatalkan,
            _ => return None,
        })
    }

    /// Apakah order sudah tidak bisa diubah lagi.
    pub const fn final_(self) -> bool {
        matches!(self, Self::Selesai | Self::Dibatalkan)
    }

    /// Apakah perpindahan dari status ini ke `tujuan` diperbolehkan.
    ///
    /// Melompat maju diperbolehkan (mis. langsung selesai), mundur hanya satu langkah, dan
    /// pembatalan boleh dari status mana pun sebelum final.
    pub fn boleh_ke(self, tujuan: Self) -> bool {
        if self == tujuan {
            return true;
        }
        if self.final_() {
            return false;
        }
        if tujuan == Self::Dibatalkan {
            return true;
        }

        let alur = [Self::Draf, Self::Dikirim, Self::SedangDiproses, Self::Selesai];
        let (Some(dari), Some(ke)) = (
            alur.iter().position(|s| *s == self),
            alur.iter().position(|s| *s == tujuan),
        ) else {
            return false;
        };

        ke > dari || ke == dari - 1
    }
}

/// Status hasil per parameter laboratorium: setiap hasil wajib melalui verifikasi sebelum
/// dapat dilihat pasien.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusHasilLab {
    BelumAda,
    BelumFinal,
    SudahFinal,
    TidakValid,
}

impl StatusHasilLab {
    pub const fn value(self) -> &'static str {
        match self {
            Self::BelumAda => "belum_ada",
            Self::BelumFinal => "belum_final",
            Self::SudahFinal => "sudah_final",
            Self::TidakValid => "tidak_valid",
        }
    }

    pub fn dari(value: &str) -> Option<Self> {
        Some(match value {
            "belum_ada" => Self::BelumAda,
            "belum_final" => Self::BelumFinal,
            "sudah_final" => Self::SudahFinal,
            "tidak_valid" => Self::TidakValid,
            _ => return None,
        })
    }

    /// Apakah hasil sudah tidak bisa diubah.
    pub const fn final_(self) -> bool {
        matches!(self, Self::SudahFinal | Self::TidakValid)
    }
}

/// Status interpretasi hasil laboratorium terhadap rentang rujukan; dihitung di server setiap
/// kali hasil disimpan, tidak pernah diterima dari klien.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenderaNilai {
    Rendah,
    Normal,
    Tinggi,
    KritisRendah,
    KritisTinggi,
}

impl BenderaNilai {
    pub const fn value(self) -> &'static str {
        match self {
            Self::Rendah => "rendah",
            Self::Normal => "normal",
            Self::Tinggi => "tinggi",
            Self::KritisRendah => "kritis_rendah",
            Self::KritisTinggi => "kritis_tinggi",
        }
    }

    pub fn dari(value: &str) -> Option<Self> {
        Some(match value {
            "rendah" => Self::Rendah,
            "normal" => Self::Normal,
            "tinggi" => Self::Tinggi,
            "kritis_rendah" => Self::KritisRendah,
            "kritis_tinggi" => Self::KritisTinggi,
            _ => return None,
        })
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Rendah => "Rendah",
            Self::Normal => "Normal",
            Self::Tinggi => "Tinggi",
            Self::KritisRendah => "Kritis Rendah",
            Self::KritisTinggi => "Kritis Tinggi",
        }
    }

    /// Apakah hasil berada di luar rentang normal.
    pub const fn abnormal(self) -> bool {
        !matches!(self, Self::Normal)
    }

    /// Apakah hasil berada pada ambang kritis sehingga wajib dikonfirmasi dokter.
    pub const fn kritis(self) -> bool {
        matches!(self, Self::KritisRendah | Self::KritisTinggi)
    }
}

/// Rentang rujukan yang dipakai menilai satu hasil numerik.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rentang {
    pub nilai_min: Option<f64>,
    pub nilai_max: Option<f64>,
    pub nilai_min_kritis: Option<f64>,
    pub nilai_max_kritis: Option<f64>,
}

impl Rentang {
    /// Hitung bendera untuk sebuah hasil numerik; ambang kritis diperiksa lebih dulu karena
    /// nilai kritis selalu berada di luar rentang normal.
    pub fn nilai(self, hasil: f64) -> BenderaNilai {
        if self.nilai_min_kritis.is_some_and(|batas| hasil < batas) {
            return BenderaNilai::KritisRendah;
        }
        if self.nilai_max_kritis.is_some_and(|batas| hasil > batas) {
            return BenderaNilai::KritisTinggi;
        }
        if self.nilai_min.is_some_and(|batas| hasil < batas) {
            return BenderaNilai::Rendah;
        }
        if self.nilai_max.is_some_and(|batas| hasil > batas) {
            return BenderaNilai::Tinggi;
        }

        BenderaNilai::Normal
    }
}

/// Satu kandidat rentang rujukan: cakupan usia dan jenis kelaminnya, tanpa nilai angka.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KandidatRentang {
    pub jenis_kelamin: Option<String>,
    pub usia_min_bulan: Option<i16>,
    pub usia_max_bulan: Option<i16>,
}

/// Pilih rentang yang berlaku untuk `usia_bulan` dan `jenis_kelamin`.
///
/// Rentang yang dibatasi jenis kelamin hanya dipakai bila jenis kelamin pasien diketahui; yang
/// paling spesifik menang: jenis kelamin cocok lebih dahulu, lalu batas usia yang sempit.
pub fn pilih_rentang(kandidat: &[KandidatRentang], usia_bulan: i32, jenis_kelamin: Option<&str>) -> Option<usize> {
    let mut terbaik: Option<(i64, usize)> = None;
    for (i, k) in kandidat.iter().enumerate() {
        if let Some(gender) = &k.jenis_kelamin
            && jenis_kelamin.is_none_or(|jk| jk != gender)
        {
            continue;
        }
        if k.usia_min_bulan.is_some_and(|min| usia_bulan < i32::from(min)) {
            continue;
        }
        if k.usia_max_bulan.is_some_and(|max| usia_bulan > i32::from(max)) {
            continue;
        }

        let skor_jenis = i64::from(k.jenis_kelamin.is_some()) * 10_000;
        let skor_usia = match (k.usia_min_bulan, k.usia_max_bulan) {
            (Some(min), Some(max)) => 10_000 - i64::from(max - min),
            _ => 0,
        };
        let skor = skor_jenis + skor_usia.max(0);
        if terbaik.is_none_or(|(terbaik, _)| skor > terbaik) {
            terbaik = Some((skor, i));
        }
    }

    terbaik.map(|(_, i)| i)
}

/// Siklus hidup order radiologi; hasilnya ditulis radiolog sehingga tidak ada tahap
/// "belum final" terpisah.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusOrderRadiologi {
    Draf,
    Diverifikasi,
    SelesaiDibaca,
    Dibatalkan,
}

impl StatusOrderRadiologi {
    pub const fn value(self) -> &'static str {
        match self {
            Self::Draf => "draf",
            Self::Diverifikasi => "diverifikasi",
            Self::SelesaiDibaca => "selesai_dibaca",
            Self::Dibatalkan => "dibatalkan",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Draf => "Draf",
            Self::Diverifikasi => "Diverifikasi",
            Self::SelesaiDibaca => "Selesai Dibaca",
            Self::Dibatalkan => "Dibatalkan",
        }
    }

    pub fn dari(value: &str) -> Option<Self> {
        Some(match value {
            "draf" => Self::Draf,
            "diverifikasi" => Self::Diverifikasi,
            "selesai_dibaca" => Self::SelesaiDibaca,
            "dibatalkan" => Self::Dibatalkan,
            _ => return None,
        })
    }

    /// Apakah transisi ke `tujuan` diperbolehkan; hasil yang telah dibaca tidak boleh kembali
    /// ke draf karena sudah menjadi bagian rekam medik.
    pub const fn boleh_ke(self, tujuan: Self) -> bool {
        use StatusOrderRadiologi::*;
        matches!(
            (self, tujuan),
            (Draf, Diverifikasi) | (Draf, Dibatalkan) | (Diverifikasi, SelesaiDibaca) | (Diverifikasi, Dibatalkan)
        )
    }

    pub const fn sudah_final(self) -> bool {
        matches!(self, Self::SelesaiDibaca)
    }
}

/// Tingkat kegentingan pemeriksaan radiologi; batas jamnya menentukan target baca.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrioritasRadiologi {
    Rutin,
    Segera,
    Darurat,
}

impl PrioritasRadiologi {
    pub const fn value(self) -> &'static str {
        match self {
            Self::Rutin => "rutin",
            Self::Segera => "segera",
            Self::Darurat => "darurat",
        }
    }

    pub fn dari(value: &str) -> Option<Self> {
        Some(match value {
            "rutin" => Self::Rutin,
            "segera" => Self::Segera,
            "darurat" => Self::Darurat,
            _ => return None,
        })
    }

    /// Batas waktu pelayanan dalam jam, untuk pengawasan antrean.
    pub const fn batas_jam(self) -> i64 {
        match self {
            Self::Rutin => 24,
            Self::Segera => 4,
            Self::Darurat => 1,
        }
    }

    /// Bobot perbandingan: rutin paling kecil, darurat paling besar.
    pub const fn bobot(self) -> i32 {
        match self {
            Self::Rutin => 1,
            Self::Segera => 2,
            Self::Darurat => 3,
        }
    }
}

/// Prioritas dari nilai kolomnya; nilai di luar yang dikenal dianggap rutin seperti lama.
pub fn prioritas_dari(value: &str) -> PrioritasRadiologi {
    PrioritasRadiologi::dari(value).unwrap_or(PrioritasRadiologi::Rutin)
}

/// Kategori status gizi dari rasio berat terhadap median acuan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KategoriGizi {
    Normal,
    Kurang,
    Buruk,
}

impl KategoriGizi {
    pub const fn value(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Kurang => "kurang",
            Self::Buruk => "buruk",
        }
    }
}

/// Kategori status gizi dari rasio berat terhadap median acuan.
pub const fn kategori_gizi(rasio: f64) -> KategoriGizi {
    if rasio >= 0.9 {
        KategoriGizi::Normal
    } else if rasio >= 0.8 {
        KategoriGizi::Kurang
    } else {
        KategoriGizi::Buruk
    }
}

/// Usia pasien dalam bulan pada tanggal acuan; tanggal lahir di masa depan menghasilkan nol.
pub fn usia_bulan(lahir: Date, acuan: Date) -> i32 {
    if lahir > acuan {
        return 0;
    }

    let selisih_tahun = i32::from(acuan.year() - lahir.year());
    let mut bulan = selisih_tahun * 12 + i32::from(acuan.month()) - i32::from(lahir.month());
    if acuan.day() < lahir.day() {
        bulan -= 1;
    }
    bulan.max(0)
}

/// Nama hari menurut tanggal, urut senin sampai minggu seperti daftar halaman lama.
pub fn nama_hari(tanggal: Date) -> &'static str {
    use jiff::civil::Weekday;

    match tanggal.weekday() {
        Weekday::Monday => "senin",
        Weekday::Tuesday => "selasa",
        Weekday::Wednesday => "rabu",
        Weekday::Thursday => "kamis",
        Weekday::Friday => "jumat",
        Weekday::Saturday => "sabtu",
        Weekday::Sunday => "minggu",
    }
}

/// Seluruh nama hari, urut senin sampai minggu.
pub const HARIS: [&str; 7] = ["senin", "selasa", "rabu", "kamis", "jumat", "sabtu", "minggu"];
