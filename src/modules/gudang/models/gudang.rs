//! Model domain gudang teregistrasi: master barang, stok per batch, ledger mutasi,
//! opname, dan pemakaian barang.

use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

/// Master barang domain gudang; stoknya hidup di tabel stok terpisah.
#[model]
pub struct GudangBarang {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub kategori: Option<String>,
    pub satuan: Option<String>,
    pub formularium: Option<i64>,
    #[default]
    pub klaim_terpisah: bool,
    pub jenis_penggunaan: Option<String>,
    pub harga_beli_terkini: Option<Decimal>,
    #[default]
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Stok domain gudang per ruang dan batch.
#[model]
pub struct GudangStok {
    pub id: i64,
    pub gudang_barang_id: i64,
    pub ruang: Option<String>,
    pub batch: Option<String>,
    pub masa_berlaku: Option<Date>,
    #[default]
    pub stok: Decimal,
    pub terverifikasi_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Ledger mutasi stok yang tidak dapat diubah: masuk, keluar, penyesuaian.
#[model]
pub struct GudangMutasiStok {
    pub id: i64,
    pub gudang_stok_id: i64,
    pub gudang_barang_id: i64,
    pub tipe: String,
    pub qty: Decimal,
    pub qty_sebelum: Decimal,
    pub qty_sesudah: Decimal,
    pub referensi_tipe: Option<String>,
    pub referensi_id: Option<i64>,
    pub catatan: Option<String>,
    pub user_input: Option<i64>,
    pub dibalik_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Stok opname dengan mesin keadaan batal, proses, final.
#[model]
pub struct GudangStokOpname {
    pub id: i64,
    pub ruang: String,
    pub ruang_id: Option<i64>,
    pub tanggal: Date,
    #[default]
    pub status: String,
    pub catatan: Option<String>,
    pub oleh: Option<i64>,
    pub final_oleh: Option<i64>,
    pub final_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
