//! Logika murni modul `pendaftaran`: nomor register, nomor antrian, urutan papan kunjungan,
//! dan aturan finalisasi kunjungan. Tidak menyentuh framework maupun database.

use std::collections::BTreeSet;

use crate::kernel::galat::{Galat, JenisGalat};

/// Halaman tujuan setelah kunjungan tersimpan, menurut jenis perawatannya (alur sambungan
/// aplikasi lama): rawat inap menuju penugasan tempat tidur, IGD menuju triase, ranap kebidanan
/// menuju catatan persalinan.
pub fn tujuan_setelah_daftar(perawatan: Option<&str>) -> String {
    match perawatan.unwrap_or_default() {
        "rawat_inap" => "/rawat-inap/tempat-tidur".to_owned(),
        "igd" => "/igd/triase".to_owned(),
        "ranap_kebidanan" => "/obstetri/persalinan".to_owned(),
        _ => "/pendaftaran".to_owned(),
    }
}

/// Normalisasi jenis perawatan: nilai lama teks (`Rawat Jalan`, `ranap`, dsb.) masuk ke nilai
/// kanoniknya; nilai tak dikenal menjadi tanpa jenis (rawat jalan).
pub fn perawatan_dari_nilai(nilai: Option<&str>) -> Option<String> {
    let nilai = nilai?.trim().to_lowercase();
    let kanonik = match nilai.as_str() {
        "rawat jalan" | "rawat_jalan" | "rj" => "rawat_jalan",
        "rawat inap" | "rawat_inap" | "ranap" => "rawat_inap",
        "igd" | "gawat darurat" => "igd",
        "promotif preventif" | "promotif_preventif" | "promotif" => "promotif_preventif",
        "rawat inap kebidanan" | "ranap_kebidanan" | "kebidanan" => "ranap_kebidanan",
        _ => return None,
    };

    Some(kanonik.to_owned())
}

/// Satu temuan gerbang keselamatan dari penyedia gerbang (dibaca layar konfirmasi).
#[derive(Clone, Debug, PartialEq)]
pub struct Temuan {
    pub jenis: String,
    pub kode: String,
    pub label: String,
    pub pesan: String,
    pub context: Option<serde_json::Value>,
    pub bisa_dilewati: bool,
}

impl Temuan {
    /// Bentuk JSON temuan pada respons `periksa-final`, sama dengan `keArray()` aplikasi lama.
    pub fn ke_json(&self) -> serde_json::Value {
        serde_json::json!({
            "jenis": self.jenis,
            "kode": self.kode,
            "label": self.label,
            "pesan": self.pesan,
            "context": self.context,
            "bypassable": self.bisa_dilewati,
        })
    }
}

/// Pesan galat finalisasi yang sama dengan aplikasi lama.
pub const SUDAH_FINAL: &str = "Kunjungan sudah difinalkan.";
pub const BELUM_FINAL: &str = "Kunjungan belum difinalkan.";
pub const ALASAN_BYPASS_KOSONG: &str = "Bypass aturan keselamatan wajib disertai alasan tertulis.";

/// Kode kelamin pada nomor register: `01` laki-laki, `02` perempuan, `00` bila tak diketahui.
/// Lama membaca teks `seks` pasien; kini nama kelamin dari data induknya.
pub fn kode_kelamin(nama_kelamin: Option<&str>) -> String {
    let Some(nama) = nama_kelamin else {
        return "00".to_owned();
    };
    let nama = nama.to_lowercase();

    if nama.contains("laki") || nama == "l" || nama == "1" {
        "01".to_owned()
    } else if nama.contains("perempuan") || nama == "p" || nama == "2" {
        "02".to_owned()
    } else {
        "00".to_owned()
    }
}

/// Nomor register `RRR-KK-JJMM-DDMMYY`: urutan kunjungan pada hari yang sama, kode kelamin,
/// jam hadir dan bulan, lalu tanggal. `tanggal` dalam bentuk `YYYY-MM-DD`.
pub fn nomor_register(tanggal: &str, jam: &str, kelamin: &str, urutan: usize) -> String {
    let digit = |teks: &str| teks.chars().filter(|c| c.is_ascii_digit()).collect::<String>();
    let ddmmyy = format!("{}{}{}", &tanggal[8..10], &tanggal[5..7], &tanggal[2..4]);
    let bulan = &tanggal[5..7];
    let jamhadir = digit(jam);
    let jamhadir = if jamhadir.len() >= 2 {
        jamhadir[..2].to_owned()
    } else {
        format!("{jamhadir:0>2}")
    };

    format!("{:03}-{kelamin}-{jamhadir}{bulan}-{ddmmyy}", urutan + 1)
}

/// Pola antrian persis `PREFIX-ANGKA` untuk pencacahan hari yang sama.
pub fn pola_antrian(prefix: &str) -> String {
    format!("^{}-[0-9]+$", escape_regex(prefix))
}

/// Loloskan karakter khusus pola reguler, setara `preg_quote` aplikasi lama.
fn escape_regex(teks: &str) -> String {
    let mut hasil = String::with_capacity(teks.len());
    for c in teks.chars() {
        if "\\.+*?()|[]{}^$#&-~".contains(c) {
            hasil.push('\\');
        }
        hasil.push(c);
    }
    hasil
}

/// Nomor antrian polos (tanpa loket): terbesar + 1.
pub fn nomor_bare(terakhir: i64) -> String {
    (terakhir + 1).to_string()
}

/// Prioritas baris papan kunjungan: 1 menunggu, 2 hadir, 3 sudah diperiksa perawat.
pub fn prioritas_papan(status_daftar: i64, status_panggil: i64) -> i64 {
    if status_daftar == 1 || status_panggil <= 1 {
        1
    } else if status_daftar == 2 && status_panggil != 3 {
        2
    } else {
        3
    }
}

/// Urutan `alternating` nomor antrian (`A-1`, `B-1`, `A-2`, `B-2`, dst): kembalikan
/// `(nomor, posisi_prefix)`; pemanggil membentuk `(nomor - 1) * 26 + posisi`.
pub fn komponen_antrian(antrian: &str) -> (Option<u32>, u32) {
    let tanpa = antrian.trim();
    let (prefix, nomor) = match tanpa.split_once('-') {
        Some((prefix, nomor)) => (Some(prefix), nomor),
        None => (None, tanpa),
    };

    let posisi = match prefix {
        // A=0, B=1, dst; di luar A-Z jatuh ke paling akhir.
        Some(prefix) if prefix.len() == 1 => {
            let huruf = prefix.to_uppercase().chars().next().unwrap_or('Z');
            (u32::from(huruf).saturating_sub(u32::from('A'))).min(25)
        }
        _ => 25,
    };
    let nomor = nomor.parse::<u32>().ok();

    (nomor, posisi)
}

/// Pastikan bypass sah: indeksnya menunjuk temuan yang bisa dilewati, dan alasan wajib terisi
/// bila ada yang dilewati. Kembalikan indeks yang sah.
pub fn sah_bypass(temuan: &[Temuan], indeks: &[usize], alasan: Option<&str>) -> Result<Vec<usize>, Galat> {
    let ada_bypass = !indeks.is_empty();
    if ada_bypass && alasan.map(str::trim).unwrap_or_default().is_empty() {
        return Err(Galat::baru(JenisGalat::AturanBisnis, ALASAN_BYPASS_KOSONG));
    }

    let mut sah = Vec::with_capacity(indeks.len());
    let mut unik = BTreeSet::new();
    for i in indeks {
        if !unik.insert(*i) {
            continue;
        }
        let Some(t) = temuan.get(*i) else {
            return Err(Galat::baru(
                JenisGalat::AturanBisnis,
                format!("Indeks bypass {i} tidak menunjuk temuan yang sedang diperiksa."),
            ));
        };
        if !t.bisa_dilewati {
            return Err(Galat::baru(
                JenisGalat::AturanBisnis,
                format!("Aturan '{}' tidak dapat dilewati.", t.jenis),
            ));
        }
        sah.push(*i);
    }

    Ok(sah)
}

/// Temuan yang masih menghalangi finalisasi: seluruh temuan yang tidak dilewati, apa pun
/// jenisnya — bypass yang sah membebaskannya.
pub fn yang_memblokir<'a>(temuan: &'a [Temuan], dilewati: &[usize]) -> Vec<&'a Temuan> {
    temuan
        .iter()
        .enumerate()
        .filter(|(i, _)| !dilewati.contains(i))
        .map(|(_, t)| t)
        .collect()
}

/// Pesan penolakan finalisasi berupa daftar pelanggaran `label: pesan`, sama dengan aplikasi
/// lama.
pub fn pesan_penolakan(pelanggaran: &[&Temuan]) -> String {
    let daftar = pelanggaran
        .iter()
        .map(|t| format!("{}: {}", t.label, t.pesan))
        .collect::<Vec<_>>()
        .join("; ");

    format!(
        "Finalisasi ditolak karena {} pelanggaran keselamatan: {daftar}.",
        pelanggaran.len()
    )
}
