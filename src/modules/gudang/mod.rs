//! Modul `gudang`: data master gudang, stok empat tabel, permintaan barang lintas
//! klinik, pembelian, pengeluaran, domain gudang teregistrasi (stok per batch dengan
//! ledger), dan aset. API publiknya hanya lewat berkas ini.

mod api_gudang;
mod aset;
mod barang;
mod domain;
mod gudang_stok;
mod handlers;
mod harga;
mod master;
mod models;
mod pembelian;
mod pengaturan_gudang;
mod pengeluaran;
mod permintaan;
mod realtime;
mod stok;
mod stok_klinik;

pub use handlers::routes;
pub use models::{
    Aset, AsetOpname, AsetPindah, DaftarBarang, DaftarHargaJual, DaftarHargaJualKlinik, DataBarangKeluar, GudangBarang,
    GudangMutasiStok, GudangStok, GudangStokOpname, KategoriBarang, Pembelian, PembelianInventarisDetail,
    PembelianObatDetail, PengeluaranBarang, PengeluaranBarangItem, PermintaanBarang, PermintaanBarangDetail,
    PermintaanBarangKonfirmasi, SatuanBarang, SettingHargaJual, SettingHargaJualUtama, StokBarang, StokInventaris,
    StokInventarisKlinik, StokObatKlinik, StokPenyesuaian, Supplier,
};
pub use stok_klinik::{
    BarisObatKlinik, BatchStokKlinik, TABEL_STOK_OBAT_KLINIK, potong_stok_klinik, stok_klinik_batch,
    stok_klinik_tersedia, stok_klinik_total,
};
