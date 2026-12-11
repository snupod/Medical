use laravel::model::model;
use laravel::time::civil::Date;

/// Pencacah nomor dokumen: satu baris per `jenis` dan `tanggal`.
#[model]
pub struct NomorDokumen {
    pub id: i64,
    pub jenis: String,
    pub tanggal: Date,
    #[default]
    pub urut: u64,
}
