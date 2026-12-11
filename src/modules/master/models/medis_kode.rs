//! Spesialis dan subspesialis medis; dipakai pemetaan dokter dan rujukan BPJS.

use laravel::model::model;
use laravel::time::Timestamp;

/// Spesialis medis.
#[model(table = "spesialis")]
pub struct Spesialis {
    pub id: i64,
    pub nama: String,
    pub kode: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Subspesialis medis; `id_spesialis` menunjuk spesialisnya (nama kolom lama).
#[model(table = "subspesialis")]
pub struct Subspesialis {
    pub id: i64,
    pub nama: String,
    pub kode: String,
    pub kode_rujukan: String,
    pub id_spesialis: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
