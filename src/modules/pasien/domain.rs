//! Aturan pasien yang murni: nomor rekam medis, status verifikasi, kelengkapan data, dan pembacaan
//! riwayat. Tanpa framework; waktu "sekarang" diberikan pemanggil.

use jiff::civil::Date;

/// Status verifikasi pasien; nilainya sama dengan kolom `verifikasi` aplikasi lama.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verifikasi {
    /// Data wajib belum lengkap.
    BelumLengkap,
    /// Data wajib lengkap: pasien sudah terverifikasi.
    Lengkap,
}

impl Verifikasi {
    /// Nilai yang disimpan pada kolom `verifikasi`.
    pub const fn nilai(self) -> i64 {
        match self {
            Self::BelumLengkap => 1,
            Self::Lengkap => 2,
        }
    }

    /// Status menurut kelengkapan data wajib.
    pub const fn menurut(lengkap: bool) -> Self {
        if lengkap { Self::Lengkap } else { Self::BelumLengkap }
    }
}

/// Nomor rekam medis berikutnya: satu lebih besar dari `terbesar`, sedikitnya enam digit
/// (`000001`); di atas itu panjangnya mengikuti angkanya, seperti `str_pad` aplikasi lama.
pub fn nomor_rm_berikutnya(terbesar: Option<&str>) -> String {
    format!("{:06}", nomor(terbesar) + 1)
}

/// `terbesar` sebagai bilangan; teks yang bukan angka dihitung nol, seperti `(int)` PHP.
fn nomor(teks: Option<&str>) -> u64 {
    teks.and_then(|t| t.trim().parse().ok()).unwrap_or(0)
}

/// Data wajib pasien (21 kolom aplikasi lama); kosong berarti belum diisi.
#[derive(Clone, Default)]
pub struct DataWajib {
    pub tempat_lahir: Option<String>,
    pub tanggal_lahir: Option<Date>,
    pub provinsi_kode: Option<String>,
    pub kabupaten_kode: Option<String>,
    pub kecamatan_kode: Option<String>,
    pub desa_kode: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
    pub kode_pos: Option<String>,
    pub alamat: Option<String>,
    pub kelamin_id: Option<i64>,
    pub goldar_id: Option<i64>,
    pub pernikahan_id: Option<i64>,
    pub kewarganegaraan: Option<String>,
    pub agama_id: Option<i64>,
    pub pendidikan_id: Option<i64>,
    pub pekerjaan_id: Option<i64>,
    pub telepon: Option<String>,
    pub suku_id: Option<i64>,
    pub bangsa_id: Option<i64>,
    pub bahasa_id: Option<i64>,
}

/// Apakah seluruh data wajib terisi. Teks kosong dihitung belum terisi, seperti `empty()` aplikasi
/// lama (nilai `"0"` dihitung terisi).
pub fn data_lengkap(data: &DataWajib) -> bool {
    fn terisi(teks: &Option<String>) -> bool {
        teks.as_deref().is_some_and(|t| !t.trim().is_empty())
    }
    fn dipilih(id: &Option<i64>) -> bool {
        id.is_some()
    }

    terisi(&data.tempat_lahir)
        && data.tanggal_lahir.is_some()
        && terisi(&data.provinsi_kode)
        && terisi(&data.kabupaten_kode)
        && terisi(&data.kecamatan_kode)
        && terisi(&data.desa_kode)
        && terisi(&data.rt)
        && terisi(&data.rw)
        && terisi(&data.kode_pos)
        && terisi(&data.alamat)
        && dipilih(&data.kelamin_id)
        && dipilih(&data.goldar_id)
        && dipilih(&data.pernikahan_id)
        && terisi(&data.kewarganegaraan)
        && dipilih(&data.agama_id)
        && dipilih(&data.pendidikan_id)
        && dipilih(&data.pekerjaan_id)
        && terisi(&data.telepon)
        && dipilih(&data.suku_id)
        && dipilih(&data.bangsa_id)
        && dipilih(&data.bahasa_id)
}

/// Jenis dasar dan tindakan dari tipe riwayat: `soap_dokter_tambah` menjadi (`soap_dokter`,
/// `tambah`) dan `soap_dokter_edit` menjadi (`soap_dokter`, `edit`); tanpa akhiran itu tindakannya
/// kosong.
pub fn uraikan_tipe(tipe: &str) -> (&str, Option<&'static str>) {
    if let Some(dasar) = tipe.strip_suffix("_tambah") {
        (dasar, Some("tambah"))
    } else if let Some(dasar) = tipe.strip_suffix("_edit") {
        (dasar, Some("edit"))
    } else {
        (tipe, None)
    }
}

/// Profesi pelaksana menurut jenis dasar tipe riwayat; hanya SOAP dokter yang berprofesi dokter.
pub fn profesi(jenis: &str) -> &'static str {
    if jenis == "soap_dokter" { "dokter" } else { "perawat" }
}

/// Jenis riwayat yang di layar lama diberi dua baris SOAP pengganti (`subjective` dan `objective`).
pub fn punya_detail_soap(jenis: &str) -> bool {
    jenis == "soap_dokter" || jenis == "so_perawat"
}

/// Banyaknya entri terbaru yang dibaca satu halaman riwayat (aturan: daftar selalu dibatasi).
pub const BATAS_RIWAYAT: usize = 500;
