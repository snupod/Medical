//! Model modul `penunjang` untuk radiologi.

use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

/// Order radiologi; hasilnya temuan dan kesan tulisan radiolog, bukan angka hitungan sistem.
#[model]
pub struct RadiologiOrder {
    pub id: i64,
    /// Episode asal permintaan, mis. 'pendaftaran'.
    pub episode_type: String,
    pub episode_id: Option<i64>,
    pub pasien_id: Option<i64>,
    pub pendaftaran_id: Option<i64>,
    pub dokter_id: Option<i64>,
    /// Modality permintaan, mis. 'CT' atau 'USG'.
    pub modality: Option<String>,
    /// rutin | segera | darurat (nilai [`super::domain::PrioritasRadiologi`]).
    pub prioritas: String,
    pub tanggal: Timestamp,
    pub target_baca: Option<Timestamp>,
    /// draf | diverifikasi | selesai_dibaca | dibatalkan
    /// (nilai [`super::domain::StatusOrderRadiologi`]).
    pub status: String,
    /// Hamil menentukan boleh tidaknya pemaparan radiasi; null berarti belum diketahui.
    pub hamil: Option<bool>,
    pub berat_badan_kg: Option<i32>,
    pub catatan: Option<String>,
    pub dibuat_oleh: Option<i64>,
    pub diverifikasi_oleh: Option<i64>,
    pub diverifikasi_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Item pemeriksaan order radiologi; rujukan master boleh null bila belum terdaftar.
#[model]
pub struct RadiologiOrderItem {
    pub id: i64,
    pub radiologi_order_id: i64,
    pub pemeriksaan_id: Option<i64>,
    pub jenis_id: Option<i64>,
    pub nama_pemeriksaan: String,
    pub ruang_id: Option<String>,
    pub tarif: Option<Decimal>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Bacaan radiologi: temuan, kesan, dan penilaian abnormal dari radiolog.
#[model]
pub struct RadiologiHasil {
    pub id: i64,
    pub radiologi_order_id: i64,
    pub radiologi_order_item_id: Option<i64>,
    pub temuan: Option<String>,
    pub kesan: Option<String>,
    /// Penunjuk apakah radiolog menilai temuan abnormal; tidak dihitung otomatis.
    #[default]
    pub abnormal: bool,
    /// Identifier studi DICOM untuk merujuk citra.
    pub study_instance_uid: Option<String>,
    pub dibaca_oleh: Option<i64>,
    pub dibaca_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
