//! Kelengkapan data dokter (lama `checkDataCompleteness`): nik, kode, tempat lahir, tanggal lahir,
//! alamat, seks, telepon, dan pendidikan terisi.

use jiff::civil::Date;

use super::dokter::Masukan;
use super::models::Dokter;

/// Status verifikasi dokter; nilai kolomnya sama dengan aplikasi lama.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerifikasiDokter {
    BelumLengkap,
    Lengkap,
}

impl VerifikasiDokter {
    pub const fn nilai(self) -> i32 {
        match self {
            Self::BelumLengkap => 1,
            Self::Lengkap => 2,
        }
    }
}

/// Nilai kelengkapan setelah masukan diterapkan pada dokter yang sudah ada.
pub struct WajibDokter {
    pub nik: String,
    pub kode: String,
    pub tempat_lahir: Option<String>,
    pub tanggal_lahir: Option<Date>,
    pub alamat: Option<String>,
    pub seks: Option<String>,
    pub telepon: Option<String>,
    pub pendidikan: Option<String>,
    pub sudah_pendidikan: bool,
}

/// Kelengkapan dokter yang sudah ada menurut masukan form (masukan selalu mengirim semua field,
/// kosong berarti mengosongkan).
pub fn wajib_dokter(input: &Masukan, lama: &Dokter) -> WajibDokter {
    WajibDokter {
        nik: input.nik.clone().unwrap_or_default(),
        kode: input.kode.clone(),
        tempat_lahir: input.tempat_lahir.clone(),
        tanggal_lahir: input.tanggal_lahir,
        alamat: input.alamat.clone(),
        seks: input.seks.clone().or_else(|| lama.seks.clone()),
        telepon: input.telepon.clone(),
        pendidikan: input.pendidikan.clone(),
        sudah_pendidikan: false,
    }
}

/// Status menurut kelengkapan; yang sudah terverifikasi tetap terverifikasi.
pub fn status_dokter(sudah_terverifikasi: bool, wajib: &WajibDokter) -> VerifikasiDokter {
    let lengkap = !wajib.nik.is_empty()
        && !wajib.kode.is_empty()
        && terisi(&wajib.tempat_lahir)
        && wajib.tanggal_lahir.is_some()
        && terisi(&wajib.alamat)
        && wajib.seks.as_ref().is_some_and(|s| !s.trim().is_empty())
        && terisi(&wajib.telepon)
        && (wajib
            .pendidikan
            .as_ref()
            .is_some_and(|p| p.as_str() != "0" && !p.trim().is_empty())
            || wajib.sudah_pendidikan);
    if sudah_terverifikasi || lengkap {
        VerifikasiDokter::Lengkap
    } else {
        VerifikasiDokter::BelumLengkap
    }
}

fn terisi(nilai: &Option<String>) -> bool {
    nilai.as_deref().is_some_and(|n| !n.trim().is_empty())
}
