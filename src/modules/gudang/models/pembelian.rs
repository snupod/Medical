//! Model pembelian: faktur dan rincian itemnya.

use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};

/// Faktur pembelian obat atau inventaris; nominalnya teks seperti lama.
#[model]
pub struct Pembelian {
    pub id: i64,
    pub nomor_faktur: String,
    pub kategori_pembelian: Option<String>,
    pub supplier: Option<String>,
    pub no_po_sp: Option<String>,
    pub no_faktur_supplier: Option<String>,
    pub no_surat_jalan: Option<String>,
    pub tanggal_terima_barang: Option<String>,
    pub tanggal_faktur: Option<String>,
    pub tanggal_jatuh_tempo: Option<String>,
    pub pajak_ppn: Option<String>,
    pub metode_hna: Option<String>,
    pub diskon_header: Option<String>,
    pub sub_total: Option<String>,
    pub total_diskon: Option<String>,
    pub ppn_total: Option<String>,
    pub total: String,
    pub materai: Option<String>,
    pub koreksi: Option<String>,
    pub penerima_barang: String,
    pub jenis_pembelian: Option<String>,
    pub tgl_pembelian: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Rincian item obat/alkes pada satu faktur.
#[model]
pub struct PembelianObatDetail {
    pub id: i64,
    pub nomor_faktur: String,
    pub nama_obat_alkes: String,
    pub kode_obat_alkes: String,
    pub qty: String,
    pub harga_satuan: String,
    pub diskon: String,
    pub exp: String,
    pub batch: String,
    pub sub_total: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Rincian item inventaris pada satu faktur.
#[model]
pub struct PembelianInventarisDetail {
    pub id: i64,
    pub kode: String,
    pub kode_barang: String,
    pub nama_barang: String,
    pub kategori_barang: String,
    pub jenis_barang: String,
    pub qty_barang: String,
    pub harga_barang: String,
    pub lokasi: String,
    pub kondisi: String,
    pub batch: Option<String>,
    pub masa_akhir_penggunaan: String,
    pub tanggal_pembelian: String,
    pub detail_barang: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Header pengeluaran barang: retur ke supplier atau keluar tak terduga.
#[model(table = "pengeluaran_barang")]
pub struct PengeluaranBarang {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode_barang_keluar: String,
    pub jenis_pengeluaran: String,
    pub supplier_id: Option<String>,
    pub tanggal_return: Date,
    pub nama_pemeriksa: String,
    pub nama_approver: String,
    pub keterangan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Item pengeluaran barang beserta batchnya.
#[model]
pub struct PengeluaranBarangItem {
    pub id: i64,
    pub user_input: Option<String>,
    pub pengeluaran_id: i64,
    pub kode_obat_alkes: String,
    pub nama_obat_alkes: String,
    pub batch: Option<String>,
    pub qty: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
