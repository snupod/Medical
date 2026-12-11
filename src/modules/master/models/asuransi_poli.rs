//! Model asuransi (data umum bernama banyak kolom) dan poli (data medis).

use laravel::model::model;
use laravel::time::Timestamp;

/// Asuransi pasien; `bank_id` opsional menunjuk `banks`.
#[model]
pub struct Asuransi {
    pub id: i64,
    pub nama: String,
    pub kode: Option<String>,
    pub jenis_asuransi: String,
    pub verif_pasien: String,
    pub filter_obat: String,
    pub tanggal_mulai: jiff::civil::Date,
    pub tanggal_akhir: jiff::civil::Date,
    pub alamat_asuransi: Option<String>,
    pub no_telp_asuransi: Option<String>,
    pub faksimil: Option<String>,
    pub pic: Option<String>,
    pub no_telp_pic: Option<String>,
    pub jabatan_pic: Option<String>,
    pub bank: Option<String>,
    pub no_rekening: Option<String>,
    pub bank_id: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Poli layanan medis; `kode` unik (kode BPJS).
#[model]
pub struct Poli {
    pub id: i64,
    pub nama: String,
    pub kode: String,
    pub jenis: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
