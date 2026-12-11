//! Model modul `penunjang` untuk laboratorium.

use laravel::db::Json;
use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

/// Master parameter laboratorium; kodenya unik.
#[model]
pub struct LabParameter {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub satuan: Option<String>,
    /// Kode LOINC untuk interoperabilitas FHIR.
    pub loinc: Option<String>,
    /// Metode pemeriksaan, mis. GDS, enzymatic.
    pub metode: Option<String>,
    /// Parameter nonnumerik tidak memiliki rentang rujukan numerik.
    #[default]
    pub numerik: bool,
    #[default]
    pub aktif: bool,
    #[default]
    pub urutan: i16,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Rentang rujukan untuk satu parameter pada satu cakupan usia dan jenis kelamin.
#[model]
pub struct LabRentangRujukan {
    pub id: i64,
    pub lab_parameter_id: i64,
    /// `L` atau `P`; null berarti berlaku untuk semua jenis kelamin.
    pub jenis_kelamin: Option<String>,
    /// Batas rentang usia dalam bulan; null berarti tanpa batas sisi itu.
    pub usia_min_bulan: Option<i16>,
    pub usia_max_bulan: Option<i16>,
    /// Rentang normal; null pada salah satu sisi berarti terbuka.
    pub nilai_min: Option<Decimal>,
    pub nilai_max: Option<Decimal>,
    /// Ambang kritis, biasanya di luar rentang normal.
    pub nilai_min_kritis: Option<Decimal>,
    pub nilai_max_kritis: Option<Decimal>,
    pub catatan: Option<String>,
    #[default]
    pub aktif: bool,
    /// Rentang belum terverifikasi kepala laboratorium tidak dipakai menilai hasil.
    #[default]
    pub terverifikasi: bool,
    pub terverifikasi_oleh: Option<i64>,
    pub terverifikasi_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Order laboratorium; nomornya `12` + kode ruang + `yymmdd` + urutan 4 digit.
#[model]
pub struct LabOrder {
    pub id: i64,
    pub nomor: String,
    pub pendaftaran_id: i64,
    pub pasien_id: i64,
    pub dokter_id: Option<i64>,
    pub tanggal: Timestamp,
    /// CITO: order yang harus diproses segera.
    #[default]
    pub cito: bool,
    pub icd10: Option<String>,
    pub catatan: Option<String>,
    /// Nilai [`super::domain::StatusOrderLab`].
    #[default]
    pub status: String,
    pub dibuat_oleh: Option<i64>,
    pub diperbarui_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu item pemeriksaan order; hasilnya diturunkan dari `parameter_ids`.
#[model]
pub struct LabOrderItem {
    pub id: i64,
    pub lab_order_id: i64,
    pub nama: String,
    pub bidang: Option<String>,
    pub sub_bidang: Option<String>,
    pub parameter_ids: Option<Json<Vec<i64>>>,
    pub tarif: Option<Decimal>,
    /// menunggu | diambil | selesai
    #[default]
    pub status: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Hasil satu parameter pada satu order; satu baris per parameter per order.
#[model]
pub struct LabHasil {
    pub id: i64,
    pub lab_order_item_id: i64,
    pub lab_order_id: i64,
    pub lab_parameter_id: i64,
    /// Nilai teks untuk tampilan, mis. "Negatif" atau "<0,01".
    pub nilai: Option<String>,
    /// Nilai angka untuk perhitungan bendera.
    pub nilai_numerik: Option<Decimal>,
    pub satuan: Option<String>,
    /// Nilai [`super::domain::BenderaNilai`], dihitung server.
    #[default]
    pub bendera: String,
    pub catatan: Option<String>,
    pub tanggal_hasil: Option<Timestamp>,
    pub dimasukan_oleh: Option<i64>,
    /// Nilai [`super::domain::StatusHasilLab`].
    #[default]
    pub status: String,
    pub diverifikasi_oleh: Option<i64>,
    pub tanggal_verifikasi: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Penghitung nomor order laboratorium harian.
#[model]
pub struct LabOrderCounter {
    pub id: i64,
    pub tanggal: Date,
    #[default]
    pub last_number: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
