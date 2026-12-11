//! Model aset inventaris beserta pindahnya dan opname fisiknya.

use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

/// Aset inventaris yang disusutkan 5% setahun sampai 20 tahun.
#[model(table = "akun_aset_inventaris")]
pub struct Aset {
    pub id: i64,
    pub nomor: String,
    pub nama: String,
    pub kategori: String,
    #[default]
    pub harga_beli: Decimal,
    pub nomor_dokumen: Option<String>,
    #[default]
    pub dipakai: bool,
    pub tanggal_terima: Option<Date>,
    pub umur_tahun: Option<i64>,
    pub lokasi: Option<String>,
    #[default]
    pub kondisi: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Riwayat perpindahan lokasi aset.
#[model(table = "akun_aset_pindahs")]
pub struct AsetPindah {
    pub id: i64,
    pub aset_id: i64,
    pub lokasi_baru: String,
    pub tanggal: Date,
    pub catatan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Opname fisik aset; kondisinya menyelaraskan asetnya.
#[model(table = "akun_aset_opnames")]
pub struct AsetOpname {
    pub id: i64,
    pub aset_id: i64,
    pub tanggal: Date,
    #[default]
    pub fisik_ada: bool,
    pub kondisi: String,
    pub petugas: Option<String>,
    pub petugas_id: Option<i64>,
    pub catatan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
