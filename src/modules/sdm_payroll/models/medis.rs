//! Model modul `sdm_payroll` yang menyertai dokter dan perawat: lisensi, jadwal, riwayat, pemetaan.

use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};

/// Lisensi tenaga medis: STR, SIP, SP, SIK.
#[model(table = "sdm_lisensis")]
pub struct Lisensi {
    pub id: i64,
    pub dokter_id: i64,
    pub jenis: String,
    pub nomor: String,
    pub penerbit: Option<String>,
    pub mulai: Option<Date>,
    pub berakhir: Option<Date>,
    pub catatan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Jadwal praktik dokter; satu baris per hari.
#[model]
pub struct DokterJadwal {
    pub id: i64,
    pub dokter_id: i64,
    pub hari: String,
    pub jam_mulai: Option<jiff::civil::Time>,
    pub jam_selesai: Option<jiff::civil::Time>,
    #[default]
    pub kuota: i32,
    #[default]
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Riwayat pendidikan dokter.
#[model]
pub struct DokterPendidikan {
    pub id: i64,
    pub dokter_id: i64,
    pub jenjang: String,
    pub institusi: Option<String>,
    pub tahun_lulus: Option<String>,
    pub nomor_ijazah: Option<String>,
    pub file_ijazah: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Riwayat pelatihan dokter.
#[model]
pub struct DokterPelatihan {
    pub id: i64,
    pub dokter_id: i64,
    pub nama_pelatihan: String,
    pub penyelenggara: Option<String>,
    pub tanggal_mulai: Option<Date>,
    pub tanggal_selesai: Option<Date>,
    pub nomor_sertifikat: Option<String>,
    pub file_sertifikat: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Riwayat pendidikan perawat.
#[model]
pub struct PerawatPendidikan {
    pub id: i64,
    pub perawat_id: i64,
    pub jenjang: String,
    pub institusi: Option<String>,
    pub tahun_lulus: Option<String>,
    pub nomor_ijazah: Option<String>,
    pub file_ijazah: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Riwayat pelatihan perawat.
#[model]
pub struct PerawatPelatihan {
    pub id: i64,
    pub perawat_id: i64,
    pub nama_pelatihan: String,
    pub penyelenggara: Option<String>,
    pub tanggal_mulai: Option<Date>,
    pub tanggal_selesai: Option<Date>,
    pub nomor_sertifikat: Option<String>,
    pub file_sertifikat: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Pemetaan dokter ke subspesialis; `utama` tunggal per dokter.
#[model]
pub struct DokterSubspesialis {
    pub id: i64,
    pub dokter_id: i64,
    pub subspesialis_id: i64,
    #[default]
    pub utama: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Jadwal praktik residen per unit dan tanggal.
#[model]
pub struct ResidensiJadwal {
    pub id: i64,
    pub residen_id: i64,
    pub pembimbing_id: Option<i64>,
    pub unit: String,
    pub tanggal: Date,
    #[default]
    pub status: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Logbook kegiatan residen; disahkan pembimbing.
#[model]
pub struct ResidensiLogbook {
    pub id: i64,
    pub jadwal_id: i64,
    pub kegiatan: String,
    #[default]
    pub diverifikasi: bool,
    pub diverifikasi_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Usulan penelitian klinik.
#[model]
pub struct Penelitian {
    pub id: i64,
    pub judul: String,
    pub ketua_id: Option<i64>,
    #[default]
    pub status: String,
    pub tanggal_mulai: Option<Date>,
    pub tanggal_selesai: Option<Date>,
    pub catatan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
