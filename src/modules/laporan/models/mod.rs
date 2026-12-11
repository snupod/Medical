//! Model modul `laporan`: antrean laporan SIRS, indikator hunian, dan katalog RL Kemenkes.

use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

/// Laporan SIRS (RL1-RL5) dengan payload beku dan status kiriman.
#[model]
pub struct LaporanSirs {
    pub id: i64,
    pub jenis: String,
    pub periode: String,
    pub payload: Option<serde_json::Value>,
    pub status: String,
    pub response: Option<String>,
    pub dibuat_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Indikator hunian harian; satu baris per tanggal.
#[model]
pub struct SirsIndikator {
    pub id: i64,
    pub tanggal: Date,
    pub total_bed: i32,
    pub terisi: i32,
    pub masuk: i32,
    pub keluar: i32,
    pub mati: i32,
    pub bor: Option<Decimal>,
    pub alos: Option<Decimal>,
    pub toi: Option<Decimal>,
    pub bto: Option<Decimal>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu baris katalog RL Kemenkes dengan jangkauan ICD-10 format resmi SIRS.
#[model]
pub struct RlGolonganPenyakit {
    pub id: i64,
    pub form: String,
    pub id_jenis: u8,
    pub urut: u16,
    pub deskripsi: String,
    pub kode: Option<String>,
    pub kode_hirarki: Option<String>,
    pub kode_icd: Option<String>,
}
