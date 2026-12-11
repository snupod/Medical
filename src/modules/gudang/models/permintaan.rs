//! Model permintaan barang lintas klinik dan buku barang keluarnya.

use laravel::model::model;
use laravel::time::Timestamp;

/// Permintaan barang dari klinik; status 0 baru, 1 dikonfirmasi, 2 diproses,
/// 3 diterima, 4 ditolak.
#[model]
pub struct PermintaanBarang {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode_request: String,
    pub kode_klinik: String,
    pub nama_klinik: String,
    pub status: String,
    pub tanggal_input: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Rincian barang yang diminta pada satu permintaan.
#[model]
pub struct PermintaanBarangDetail {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode_request: String,
    pub kode_obat_alkes: String,
    pub nama_obat_alkes: String,
    pub qty: i64,
    pub jenis_barang: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Barang yang sudah disiapkan gudang utama, menunggu diterima klinik.
#[model(table = "permintaan_barang_konfirmasi")]
pub struct PermintaanBarangKonfirmasi {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode_request: String,
    pub nama_klinik: String,
    pub tanggal_request: String,
    pub kode_obat_alkes: String,
    pub nama_obat_alkes: String,
    pub harga_dasar: String,
    pub qty: i64,
    pub jenis_barang: Option<String>,
    pub tanggal_terima_obat: String,
    pub expired: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Buku barang keluar gudang utama per permintaan yang diproses.
#[model(table = "data_barang_keluar")]
pub struct DataBarangKeluar {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode_request: String,
    pub nama_klinik: String,
    pub tanggal_request: String,
    pub kode_obat_alkes: String,
    pub nama_obat_alkes: String,
    pub harga_dasar: String,
    pub qty: i64,
    pub tanggal_terima_obat: String,
    pub expired: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
