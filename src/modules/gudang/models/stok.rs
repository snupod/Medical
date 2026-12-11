//! Model keempat tabel stok dan jejak penyesuaiannya.

use laravel::model::model;
use laravel::time::Timestamp;

/// Stok barang gudang utama per kedatangan (`stok_barangs`).
#[model]
pub struct StokBarang {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode_obat_alkes: String,
    pub nama_obat_alkes: String,
    pub qty: i64,
    pub tanggal_terima_obat: String,
    pub expired: String,
    pub nomor_seri: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Stok inventaris gudang utama per pembelian.
#[model(table = "stok_inventaris")]
pub struct StokInventaris {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode_pembelian: String,
    pub kode_barang: String,
    pub nama_barang: String,
    pub kategori_barang: String,
    pub jenis_barang: String,
    pub qty_barang: i64,
    pub harga_barang: String,
    pub masa_akhir_penggunaan: String,
    pub tanggal_pembelian: String,
    pub detail_barang: String,
    pub lokasi: Option<String>,
    pub penanggung_jawab: Option<String>,
    pub kondisi: Option<String>,
    pub no_seri: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Stok inventaris klinik per pembelian.
#[model(table = "stok_inventaris_klinik")]
pub struct StokInventarisKlinik {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode_pembelian: String,
    pub kode_barang: String,
    pub nama_barang: String,
    pub kategori_barang: String,
    pub jenis_barang: String,
    pub qty_barang: i64,
    pub harga_barang: String,
    pub masa_akhir_penggunaan: Option<String>,
    pub tanggal_pembelian: String,
    pub detail_barang: String,
    pub lokasi: Option<String>,
    pub penanggung_jawab: Option<String>,
    pub kondisi: Option<String>,
    pub no_seri: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Stok obat/alkes klinik per kedatangan; `qty` lama bertipe teks.
#[model(table = "stok_obat_klinik")]
pub struct StokObatKlinik {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode_obat_alkes: String,
    pub nama_obat_alkes: String,
    pub nomor_seri: Option<String>,
    pub qty: String,
    pub tanggal_terima_obat: String,
    pub expired: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Jejak penyesuaian stok keempat tabel stok.
#[model]
pub struct StokPenyesuaian {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode_obat: String,
    pub nama_obat: String,
    pub qty_sebelum: String,
    pub qty_mutasi: String,
    pub qty_sesudah: String,
    pub jenis_penyesuaian: String,
    pub jenis_gudang: Option<String>,
    pub alasan: String,
    pub user_input_name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
