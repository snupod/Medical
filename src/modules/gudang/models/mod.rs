//! Model modul `gudang`: data master, stok, permintaan, pembelian, pengeluaran,
//! domain gudang teregistrasi, dan aset.

mod aset;
mod gudang;
mod master;
mod pembelian;
mod permintaan;
mod stok;

pub use aset::{Aset, AsetOpname, AsetPindah};
pub use gudang::{GudangBarang, GudangMutasiStok, GudangStok, GudangStokOpname};
pub use master::{
    DaftarBarang, DaftarHargaJual, DaftarHargaJualKlinik, KategoriBarang, SatuanBarang, SettingHargaJual,
    SettingHargaJualUtama, Supplier,
};
pub use pembelian::{
    Pembelian, PembelianInventarisDetail, PembelianObatDetail, PengeluaranBarang, PengeluaranBarangItem,
};
pub use permintaan::{DataBarangKeluar, PermintaanBarang, PermintaanBarangDetail, PermintaanBarangKonfirmasi};
pub use stok::{StokBarang, StokInventaris, StokInventarisKlinik, StokObatKlinik, StokPenyesuaian};
