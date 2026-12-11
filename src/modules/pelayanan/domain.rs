//! Aturan inti modul pelayanan, murni tanpa framework: makna status kunjungan, normalisasi
//! masukan pemeriksaan, dan jenis permintaan. Waktu diserahkan sebagai masukan.

use jiff::civil::Date;
use serde_json::Value;

/// Tahap daftar: 0 belum hadir, 1 terdaftar (dari event `PendaftaranTercatat`), 2 hadir,
/// 3 selesai pendaftaran.
pub const STATUS_DAFTAR_BELUM: i32 = 0;
pub const STATUS_DAFTAR_TERDAFTAR: i32 = 1;
pub const STATUS_DAFTAR_HADIR: i32 = 2;
pub const STATUS_DAFTAR_SELESAI: i32 = 3;

/// Tahap perawat: 0 belum, 1 berjalan, 2 selesai, 3 final (terkunci setelah dokter memeriksa).
pub const STATUS_PERAWAT_BELUM: i32 = 0;
pub const STATUS_PERAWAT_BERJALAN: i32 = 1;
pub const STATUS_PERAWAT_SELESAI: i32 = 2;
pub const STATUS_PERAWAT_FINAL: i32 = 3;

/// Tahap dokter dan bidan: 0 belum, 1 berjalan, 2 selesai pemeriksaan, 3 setengah selesai
/// (menunggu penunjang), 4 selesai penuh.
pub const STATUS_MEDIK_BELUM: i32 = 0;
pub const STATUS_MEDIK_BERJALAN: i32 = 1;
pub const STATUS_MEDIK_SELESAI: i32 = 2;
pub const STATUS_MEDIK_SETENGAH: i32 = 3;
pub const STATUS_MEDIK_PENUH: i32 = 4;

/// Pesan-pesan yang dikontrak frontend lama.
pub const RUJUKAN_DUPLIKAT: &str = "Rujukan untuk pasien ini sudah ada. Tidak dapat membuat rujukan duplikat.";
pub const VISITE_DUPLIKAT: &str = "Visite dokter tersebut sudah terjadwal pada tanggal dan pendaftaran yang sama.";
pub const VISITE_SELESAI_TERJADWAL: &str = "Hanya visite berstatus terjadwal yang dapat diselesaikan.";
pub const VISITE_BATAL_TERJADWAL: &str = "Hanya visite berstatus terjadwal yang dapat dibatalkan.";

/// Tombol tindakan pada daftar perawat: `panggil`, `soap`, `edit`, atau `Complete`.
pub fn tombol_perawat(status_perawat: i32, punya_so: bool) -> &'static str {
    match status_perawat {
        STATUS_PERAWAT_BERJALAN => "soap",
        STATUS_PERAWAT_SELESAI if punya_so => "edit",
        STATUS_PERAWAT_SELESAI => "soap",
        STATUS_PERAWAT_FINAL => "Complete",
        _ => "panggil",
    }
}

/// Tombol tindakan pada daftar dokter dan bidan; daftar hanya berlaku bila daftar dan perawat
/// sudah selesai (2 dan 2).
pub fn tombol_medik(status_daftar: i32, status_perawat: i32, status_medik: i32) -> &'static str {
    if status_daftar < STATUS_DAFTAR_HADIR || status_perawat < STATUS_PERAWAT_SELESAI {
        return "panggil";
    }
    match status_medik {
        STATUS_MEDIK_BERJALAN => "soap",
        STATUS_MEDIK_SELESAI => "edit",
        STATUS_MEDIK_SETENGAH => "half_complete",
        STATUS_MEDIK_PENUH => "Complete",
        _ => "panggil",
    }
}

/// Rangkaian tensi `sistol/distol` bila kolom tensinya kosong tetapi pasangannya terisi.
pub fn tensi_dari_pasangan(tensi: Option<&str>, sistol: Option<&str>, distol: Option<&str>) -> Option<String> {
    let tensi_kosong = tensi.map(str::trim).unwrap_or_default().is_empty();
    match (tensi_kosong, sistol, distol) {
        (true, Some(s), Some(d)) if !s.trim().is_empty() && !d.trim().is_empty() => {
            Some(format!("{}/{}", s.trim(), d.trim()))
        }
        _ => None,
    }
}

/// Umur dalam teks `X Tahun` untuk halaman perawat.
pub fn umur_teks(tanggal_lahir: Option<Date>, sekarang: Date) -> String {
    let Some(lahir) = tanggal_lahir else {
        return "0 Tahun".to_owned();
    };
    format!("{} Tahun", potongan_umur(lahir, sekarang).0)
}

/// Umur lengkap `X Tahun Y Bulan Z Hari` untuk halaman dokter dan rujukan.
pub fn umur_lengkap(tanggal_lahir: Option<Date>, sekarang: Date) -> String {
    let Some(lahir) = tanggal_lahir else {
        return "0 Tahun".to_owned();
    };
    let (tahun, bulan, hari) = potongan_umur(lahir, sekarang);
    let mut hasil = format!("{tahun} Tahun");
    if bulan > 0 {
        hasil.push_str(&format!(" {bulan} Bulan"));
    }
    if hari > 0 {
        hasil.push_str(&format!(" {hari} Hari"));
    }
    hasil
}

/// Selisih tanggal lahir ke hari ini dalam tahun, bulan, dan hari penuh.
fn potongan_umur(lahir: Date, sekarang: Date) -> (i64, i64, i64) {
    let mut tahun = sekarang.year() - lahir.year();
    let mut bulan = sekarang.month() as i64 - lahir.month() as i64;
    let mut hari = sekarang.day() as i64 - lahir.day() as i64;

    if hari < 0 {
        bulan -= 1;
        // Pinjam panjang bulan tepat sebelum bulan sekarang (mis. umur pada 31 Maret).
        let panjang_bulan = sekarang
            .first_of_month()
            .checked_sub(jiff::Span::new().days(1))
            .map(|tanggal| tanggal.days_in_month() as i64)
            .unwrap_or(30);
        hari += panjang_bulan;
    }
    if bulan < 0 {
        tahun -= 1;
        bulan += 12;
    }

    (tahun.max(0) as i64, bulan.max(0), hari.max(0))
}

/// Jenis kelamin yang ditampilkan halaman: `1`/`L`/`Laki-laki` menjadi `Laki-laki`, begitu juga
/// bentuk perempuannya; nilai lain diteruskan apa adanya.
pub fn kelamin_teks(seks: &str) -> &str {
    match seks.trim() {
        "1" | "L" | "Laki-laki" => "Laki-laki",
        "2" | "P" | "Perempuan" => "Perempuan",
        lain => lain,
    }
}

/// Jenis permintaan yang dikenal halaman permintaan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JenisPermintaan {
    Radiologi,
    Laboratorium,
    SuratSakit,
    SuratSehat,
    SuratKematian,
    Skdp,
}

impl JenisPermintaan {
    /// Baca dari masukan; nilai di luar daftar ditolak validasi (lama `Rule::in`).
    pub fn dari_teks(jenis: &str) -> Option<Self> {
        Some(match jenis {
            "radiologi" => Self::Radiologi,
            "laboratorium" => Self::Laboratorium,
            "surat_sakit" => Self::SuratSakit,
            "surat_sehat" => Self::SuratSehat,
            "surat_kematian" => Self::SuratKematian,
            "skdp" => Self::Skdp,
            _ => return None,
        })
    }

    /// Status medik yang dituju setelah permintaan: 3 untuk penunjang (perlu konfirmasi),
    /// 4 untuk surat dan SKDP (selesai).
    pub fn status_tujuan(self) -> i32 {
        match self {
            Self::Radiologi | Self::Laboratorium => STATUS_MEDIK_SETENGAH,
            Self::SuratSakit | Self::SuratSehat | Self::SuratKematian | Self::Skdp => STATUS_MEDIK_PENUH,
        }
    }
}

/// Rekap keluhan dari dokumen `tableData`: `keluhan durasi` huruf kecil, dipisah koma; `None`
/// bila tidak ada keluhan.
pub fn rekap_keluhan(table_data: Option<&str>) -> Option<String> {
    let dokumen: Value = serde_json::from_str(table_data.unwrap_or_default()).ok()?;
    let daftar = dokumen.get("keluhanList")?.as_array()?;
    let rekap: Vec<String> = daftar
        .iter()
        .filter_map(|baris| {
            let keluhan = baris.get("keluhan")?.as_str()?.trim().to_lowercase();
            let durasi = baris
                .get("durasi")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .trim()
                .to_lowercase();
            let gabung = format!("{keluhan} {durasi}").trim().to_owned();
            if gabung.is_empty() { None } else { Some(gabung) }
        })
        .collect();
    if rekap.is_empty() { None } else { Some(rekap.join(", ")) }
}

/// Baca dokumen `tableData` yang bisa datang sebagai objek atau sebagai teks JSON.
pub fn dokumen_table_data(table_data: Option<&str>) -> Value {
    serde_json::from_str(table_data.unwrap_or_default()).unwrap_or(Value::Null)
}

// ---------------------------------------------------------------------------
// Surat: jenis dan detail wajibnya (perilaku `JenisSurat` + `LayananSurat`).
// ---------------------------------------------------------------------------

/// Jenis surat yang dikenal beserta detail wajibnya; satu definisi.
pub const JENIS_SURAT: &[(&str, &[&str])] = &[
    ("sakit", &["mulai", "jumlah_hari", "diagnosis"]),
    ("sehat", &["kesimpulan"]),
    ("kelahiran", &["tanggal_lahir", "jenis_kelamin_bayi", "induk"]),
    ("opname", &["kesimpulan"]),
    ("transfer", &["tujuan", "diagnosis", "kondisi_pindah"]),
];

/// Cari jenis surat menurut nilainya; `None` berarti tidak dikenal (ditolak validasi).
pub fn jenis_surat(jenis: &str) -> Option<&'static [&'static str]> {
    JENIS_SURAT
        .iter()
        .find(|(nama, _)| *nama == jenis)
        .map(|(_, wajib)| *wajib)
}

/// Kolom detail wajib satu jenis surat yang belum terisi (kosong atau null); terisi penuh
/// menjawab `None`.
pub fn detail_surat_kosong<'a>(wajib: &[&'a str], detail: &Value) -> Vec<&'a str> {
    wajib
        .iter()
        .filter(|kolom| match detail.get(**kolom) {
            None | Some(Value::Null) => true,
            Some(Value::String(teks)) => teks.trim().is_empty(),
            Some(_) => false,
        })
        .copied()
        .collect()
}

/// Surat sakit dengan jumlah hari nol atau negatif ditolak.
pub fn jumlah_hari_sakit_sah(detail: &Value) -> bool {
    let hari = detail.get("jumlah_hari");
    let angka = hari.and_then(Value::as_i64).or_else(|| {
        hari.and_then(Value::as_str)
            .and_then(|teks| teks.trim().parse::<i64>().ok())
    });
    angka.is_some_and(|hari| hari > 0)
}

// ---------------------------------------------------------------------------
// Penilaian Morse (perilaku `AturanSkala::morse` + `LayananPenilaian`): skor penjumlahan
// bobot pilihan tiap komponen; komponen yang kurang atau di luar pilihan ditolak.
// ---------------------------------------------------------------------------

/// Bobot pilihan per komponen Morse: `nama → [(nilai, bobot), ..]`.
pub const MORSE: &[(&str, &[(i64, i32)])] = &[
    ("riwayat_jatuh", &[(0, 0), (1, 25)]),
    ("diagnosis", &[(0, 0), (1, 15)]),
    ("alat_bantu", &[(0, 0), (1, 15)]),
    ("heparin", &[(0, 0), (1, 20)]),
    ("gaya_berjalan", &[(0, 0), (1, 10), (2, 20)]),
    ("kesadaran", &[(0, 0), (1, 15)]),
];

/// Hitung skor Morse dari komponen; `None` berarti ada komponen yang kurang atau tak dikenal.
pub fn skor_morse(komponen: &Value) -> Option<i32> {
    let mut skor = 0;
    for (nama, pilihan) in MORSE {
        let nilai = komponen.get(*nama)?.as_i64()?;
        let bobot = pilihan.iter().find(|(n, _)| *n == nilai)?.1;
        skor += bobot;
    }
    Some(skor)
}

// ---------------------------------------------------------------------------
// GCS dan kesadaran (perilaku `PenilaiSkorVital`): total komponen dan sebutan kesadarannya.
// ---------------------------------------------------------------------------

/// Total GCS bila ketiga komponennya sah (mata 1..=4, verbal 1..=5, motorik 1..=6).
pub fn skor_gcs(mata: Option<i8>, verbal: Option<i8>, motorik: Option<i8>) -> Option<i8> {
    let (mata, verbal, motorik) = (mata?, verbal?, motorik?);
    let sah = (1..=4).contains(&mata) && (1..=5).contains(&verbal) && (1..=6).contains(&motorik);
    sah.then_some(mata + verbal + motorik)
}

/// Sebutan kesadaran menurut total GCS, mengikuti kategori umum SIMGOS.
pub fn kesadaran_gcs(total: i8) -> &'static str {
    match total {
        13..=15 => "Composmentis",
        9..=12 => "Somnolen",
        4..=8 => "Sopor",
        3 => "Koma",
        _ => "Koma",
    }
}

// ---------------------------------------------------------------------------
// Triase (perilaku `PenilaiTriase`): tingkat wajib didukung tanda vital yang terbaca.
// ---------------------------------------------------------------------------

/// Tingkat triase yang sah beserta urutannya dari paling genting.
pub const TINGKAT_TRIASE: &[&str] = &["resusitasi", "emergency", "urgent", "less_urgent", "non_urgent", "doa"];

/// Tingkat triase dikenal?
pub fn tingkat_triase_sah(tingkat: &str) -> bool {
    TINGKAT_TRIASE.contains(&tingkat)
}

/// Temuan tanda vital yang menggugat tingkat tinggi: (temuan, tingkat minimal yang didukung).
fn temuan_tanda_vital(
    sistolik: Option<i16>,
    frek_nafas: Option<i16>,
    frek_nadi: Option<i16>,
    saturasi: Option<i16>,
) -> Vec<(&'static str, u8)> {
    let mut temuan = Vec::new();
    let mut ungkit = |syarat: bool, isi: &'static str, tingkat: u8| {
        if syarat {
            temuan.push((isi, tingkat));
        }
    };
    // 6 resusitasi, 5 emergency, 4 urgent.
    if let Some(sistolik) = sistolik {
        ungkit(sistolik < 80, "tekanan darah sistolik di bawah 80 mmhg", 5);
        ungkit(sistolik > 180, "tekanan darah sistolik di atas 180 mmhg", 5);
        ungkit(
            (80..=100).contains(&sistolik),
            "tekanan darah sistolik 80 sampai 100 mmhg",
            4,
        );
    }
    if let Some(nafas) = frek_nafas {
        ungkit(nafas < 12, "frek napas di bawah 12 per menit", 6);
        ungkit(nafas > 40, "frek napas di atas 40 per menit", 6);
        ungkit((24..=31).contains(&nafas), "frek napas 24 sampai 31 per menit", 5);
        ungkit((21..=23).contains(&nafas), "frek napas 21 sampai 23 per menit", 3);
    }
    if let Some(nadi) = frek_nadi {
        ungkit(nadi < 50, "frek nadi di bawah 50 per menit", 5);
        ungkit(nadi > 150, "frek nadi di atas 150 per menit", 5);
        ungkit((50..=59).contains(&nadi), "frek nadi 50 sampai 59 per menit", 4);
    }
    if let Some(saturasi) = saturasi {
        ungkit(saturasi < 90, "saturasi oksigen di bawah 90 persen", 5);
    }
    temuan
}

/// Tingkat terendah yang masih didukung tanda vital; `None` berarti tidak ada temuan pembeda.
pub fn tingkat_triase_tersarankan(
    sistolik: Option<i16>,
    frek_nafas: Option<i16>,
    frek_nadi: Option<i16>,
    saturasi: Option<i16>,
) -> Option<&'static str> {
    let temuan = temuan_tanda_vital(sistolik, frek_nafas, frek_nadi, saturasi);
    let genting = temuan.iter().map(|(_, tingkat)| *tingkat).max()?;
    let nama = if genting == 6 {
        "resusitasi"
    } else if genting == 5 {
        "emergency"
    } else {
        "urgent"
    };
    TINGKAT_TRIASE.iter().find(|t| **t == nama).copied()
}

/// Tingkat yang dipilih wajib didukung: tingkat lebih tinggi daripada temuan ditolak (lama
/// `pastikanSesuai`); tingkat rendah atau `doa` selalu sah.
pub fn triase_tingkat_sesuai(
    tingkat: &str,
    sistolik: Option<i16>,
    frek_nafas: Option<i16>,
    frek_nadi: Option<i16>,
    saturasi: Option<i16>,
) -> Result<(), &'static str> {
    if !TINGKAT_TRIASE.contains(&tingkat) {
        return Err("Tingkat triase tidak dikenal.");
    }
    if tingkat == "doa" {
        return Ok(());
    }
    let temuan = temuan_tanda_vital(sistolik, frek_nafas, frek_nadi, saturasi);
    if temuan.is_empty() {
        // Tanpa temuan apa pun, hanya tingkat ringan yang sah (lama `pastikanSesuai`).
        return if matches!(tingkat, "less_urgent" | "non_urgent") {
            Ok(())
        } else {
            Err("Tingkat triase yang dipilih tidak didukung tanda vital yang terbaca.")
        };
    }
    // Didukung bila sekurang-kurangnya satu temuan masuk kriteria tingkat yang dipilih
    // (daftar kriteria lama per tingkat; satu temuan bisa mendukung dua tingkat).
    let didukung = temuan.iter().any(|(pesan, _)| {
        let mendukung: &[&str] = match *pesan {
            "frek napas di bawah 12 per menit" | "frek napas di atas 40 per menit" => &["resusitasi"],
            "tekanan darah sistolik di bawah 80 mmhg"
            | "tekanan darah sistolik di atas 180 mmhg"
            | "frek nadi di bawah 50 per menit"
            | "frek nadi di atas 150 per menit"
            | "saturasi oksigen di bawah 90 persen" => &["emergency"],
            "frek napas 24 sampai 31 per menit" => &["emergency", "urgent"],
            "tekanan darah sistolik 80 sampai 100 mmhg" | "frek nadi 50 sampai 59 per menit" => &["urgent"],
            "frek napas 21 sampai 23 per menit" => &["less_urgent"],
            _ => &[],
        };
        mendukung.contains(&tingkat)
    });
    if didukung {
        Ok(())
    } else {
        Err("Tingkat triase yang dipilih tidak didukung tanda vital yang terbaca.")
    }
}

// ---------------------------------------------------------------------------
// Bedah (perilaku `StatusOperasi` + `LayananOperasi`): status ditegakkan, durasi dihitung
// server, implan wajib lengkap, laporan wajib saat selesai.
// ---------------------------------------------------------------------------

/// Status operasi menurut alurnya: dijadwalkan → dalam_proses → selesai/batal.
pub const STATUS_OPERASI: &[&str] = &["dijadwalkan", "dalam_proses", "selesai", "batal"];

/// Perpindahan status operasi yang sah; operasi tidak dapat kembali ke dijadwalkan.
pub fn operasi_boleh_ke(dari: &str, ke: &str) -> bool {
    matches!(
        (dari, ke),
        ("dijadwalkan", "dalam_proses") | ("dijadwalkan", "batal") | ("dalam_proses", "selesai")
    )
}

/// Operasi selesai wajib laporan; implan yang dipakai wajib jenis, nama, dan nomor serinya.
/// Kembalikan pesan pertama yang melanggar.
pub fn operasi_selesai_sah(
    menggunakan_implan: bool,
    jenis_implan: Option<&str>,
    nama_implan: Option<&str>,
    no_seri_implan: Option<&str>,
    laporan: Option<&str>,
) -> Result<(), &'static str> {
    if laporan.map(str::trim).unwrap_or_default().is_empty() {
        return Err("Laporan operasi wajib diisi sebelum operasi diselesaikan.");
    }
    if menggunakan_implan {
        let kosong = [jenis_implan, nama_implan, no_seri_implan]
            .iter()
            .any(|isi| isi.map(str::trim).unwrap_or_default().is_empty());
        if kosong {
            return Err("Operasi dengan implan wajib mencatat jenis, nama, dan nomor serinya.");
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Obstetri (perilaku `CaraPersalinan` + `LayananPersalinan`): cara persalinan enum, umur
// gestasi yang sah, dan data bayi wajib terisi.
// ---------------------------------------------------------------------------

/// Cara persalinan yang dikenal.
pub const CARA_PERSALINAN: &[&str] = &["spontan", "forseps", "vacuum", "sectio_caesarea"];

/// Cara persalinan dikenal?
pub fn cara_persalinan_sah(cara: &str) -> bool {
    CARA_PERSALINAN.contains(&cara)
}

/// Umur gestasi yang sah menurut layanan persalinan: 20 sampai 42 minggu.
pub fn umur_gestasi_sah(minggu: Option<i8>) -> bool {
    minggu.is_some_and(|minggu| (20..=42).contains(&minggu))
}

// ---------------------------------------------------------------------------
// CPPT (perilaku `LayananCppt`): final mengunci isi, kosong ditolak, verifikasi hanya DPJP,
// koreksi entri final menjadi entri baru yang merujuknya.
// ---------------------------------------------------------------------------

/// Entri CPPT tanpa satu pun isi ditolak difinalkan.
pub fn cppt_kosong(
    subjektif: Option<&str>,
    objektif: Option<&str>,
    asesmen: Option<&str>,
    rencana: Option<&str>,
) -> bool {
    [subjektif, objektif, asesmen, rencana]
        .iter()
        .all(|isi| isi.map(str::trim).unwrap_or_default().is_empty())
}

// ---------------------------------------------------------------------------
// Audit bundle keselamatan pasien (perilaku `LayananAuditBundle`): jawaban item di luar
// paket diabaikan tetap tercatat, `tidak_aplikabel` tidak masuk pembagi, dan nol item
// terjawab menjadi skor 0, bukan NaN. Skor persen dihitung di server.
// ---------------------------------------------------------------------------

/// Satu jawaban audit yang sudah disaring dari larik mentah klien.
#[derive(Debug, PartialEq)]
pub struct JawabanAudit {
    pub item_id: i64,
    pub ya: bool,
    pub tidak_aplikabel: bool,
}

/// Hasil penyaringan jawaban satu audit: jawaban sah, banyak "ya", banyak item yang benar
/// dijawab, dan banyak item asing yang diabaikan.
#[derive(Debug, Default, PartialEq)]
pub struct SaringanJawaban {
    pub berlaku: Vec<JawabanAudit>,
    pub terjawab: u32,
    pub ya: u32,
    pub asing: u32,
}

/// Saring larik jawaban `[{item_id, ya, tidak_aplikabel}]` hanya untuk `item_sah` milik
/// paketnya; nilai yang kurang dibaca false seperti lama.
pub fn saring_jawaban_audit(jawaban: &Value, item_sah: &std::collections::BTreeSet<i64>) -> SaringanJawaban {
    let mut saringan = SaringanJawaban::default();
    let Some(daftar) = jawaban.as_array() else {
        return saringan;
    };

    for potong in daftar {
        let Some(item_id) = potong.get("item_id").and_then(Value::as_i64) else {
            saringan.asing += 1;
            continue;
        };
        if !item_sah.contains(&item_id) {
            saringan.asing += 1;
            continue;
        }
        let ya = potong.get("ya").and_then(Value::as_bool).unwrap_or(false);
        let tidak_aplikabel = potong.get("tidak_aplikabel").and_then(Value::as_bool).unwrap_or(false);
        if !tidak_aplikabel {
            saringan.terjawab += 1;
            if ya {
                saringan.ya += 1;
            }
        }
        saringan.berlaku.push(JawabanAudit {
            item_id,
            ya,
            tidak_aplikabel,
        });
    }

    saringan
}

/// Skor persen "ya" atas item yang benar dijawab (bukan tidak aplikabel), dibulatkan seperti
/// lama `round`; semua tidak aplikabel menjadi skor 0.
pub fn skor_audit(saringan: &SaringanJawaban) -> i32 {
    if saringan.terjawab == 0 {
        return 0;
    }
    (f64::from(saringan.ya) / f64::from(saringan.terjawab) * 100.0).round() as i32
}

// ---------------------------------------------------------------------------
// Waktu: baca `YYYY-MM-DD[ HH:MM:SS]` menjadi waktu zona aplikasi (dipakai bedah dan
// obstetri; tanpa bagian jam menjadi tengah malam).
// ---------------------------------------------------------------------------

/// Baca tanggal (dan jam opsional) menjadi waktu zona aplikasi; galatnya pesan bagi petugas.
pub fn waktu_dari(teks: &str) -> Result<jiff::Timestamp, String> {
    let tanggal = teks
        .get(..10)
        .and_then(|hari| hari.parse::<jiff::civil::Date>().ok())
        .ok_or_else(|| "Tanggal tidak sah, gunakan YYYY-MM-DD[ HH:MM:SS].".to_owned())?;
    let jam = teks.get(11..13).and_then(|j| j.parse::<i8>().ok()).unwrap_or(0);
    let menit = teks.get(14..16).and_then(|m| m.parse::<i8>().ok()).unwrap_or(0);
    let detik = teks.get(17..19).and_then(|d| d.parse::<i8>().ok()).unwrap_or(0);

    tanggal
        .at(jam, menit, detik, 0)
        .in_tz(crate::kernel::waktu::ZONA_WAKTU)
        .map(|saat| saat.timestamp())
        .map_err(|galat| galat.to_string())
}
