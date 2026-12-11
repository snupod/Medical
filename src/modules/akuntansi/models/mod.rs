//! Model modul `akuntansi`: bagan akun dan jurnal umum.

use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

/// Bagan akun; kodenya unik.
#[model(table = "akun_coas")]
pub struct Coa {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub jenis: String,
    #[default]
    pub saldo_awal: Decimal,
    #[default]
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Jurnal umum; seimbang dan belum diposting saat dibuat.
#[model]
pub struct JurnalUmum {
    pub id: i64,
    pub nomor: String,
    pub tanggal: Date,
    pub keterangan: Option<String>,
    #[default]
    pub total_debit: Decimal,
    #[default]
    pub total_kredit: Decimal,
    #[default]
    pub seimbang: bool,
    #[default]
    pub diposting: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Baris jurnal umum yang merujuk satu COA.
#[model]
pub struct JurnalUmumDetail {
    pub id: i64,
    pub jurnal_id: i64,
    pub coa_id: i64,
    #[default]
    pub debit: Decimal,
    #[default]
    pub kredit: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
