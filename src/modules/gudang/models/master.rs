//! Model data master gudang: satuan, kategori, supplier, daftar barang, pengaturan harga
//! jual, dan riwayat harga jual.

use laravel::model::model;
use laravel::time::Timestamp;

/// Satuan barang gudang.
#[model(table = "satuan_barang")]
pub struct SatuanBarang {
    pub id: i64,
    pub nama: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Kategori barang gudang.
#[model(table = "kategori_barang")]
pub struct KategoriBarang {
    pub id: i64,
    pub nama: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Supplier barang.
#[model]
pub struct Supplier {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub nama_pic: String,
    pub telepon_pic: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Master daftar barang (`daftar_barang`); kebanyakan kolomnya opsional seperti lama.
#[model(table = "daftar_barang")]
pub struct DaftarBarang {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode: Option<String>,
    pub nama: String,
    pub deskripsi: Option<String>,
    pub barcode: Option<String>,
    pub gudang_kategori: Option<i64>,
    pub nilai_satuan_kecil: Option<i64>,
    pub nilai_satuan_sedang: Option<i64>,
    pub nilai_satuan_besar: Option<i64>,
    pub stok_minimal: Option<i64>,
    pub bhp: Option<String>,
    pub jenis_barang: Option<String>,
    pub nama_dagang: Option<String>,
    pub jenis_inventaris: Option<String>,
    pub satuan: Option<String>,
    pub jenis_formularium: Option<String>,
    pub kfa_kode: Option<String>,
    pub nama_industri: Option<String>,
    pub merek: Option<String>,
    pub satuan_kecil: Option<String>,
    pub satuan_sedang: Option<String>,
    pub satuan_besar: Option<String>,
    pub penyimpanan: Option<String>,
    pub jenis_obat: Option<String>,
    pub jenis_generik: Option<String>,
    pub bentuk_obat: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Pengaturan persentase harga jual klinik (`setting__harga__juals`).
#[model(table = "setting__harga__juals")]
pub struct SettingHargaJual {
    pub id: i64,
    pub harga_jual_1: String,
    pub harga_jual_2: String,
    pub harga_jual_3: String,
    pub embalase_poin: String,
    pub setting_waktu: Option<String>,
    pub satuan_waktu: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Pengaturan persentase harga jual gudang utama.
#[model]
pub struct SettingHargaJualUtama {
    pub id: i64,
    pub harga_jual_1: String,
    pub harga_jual_2: String,
    pub harga_jual_3: String,
    pub setting_waktu: Option<String>,
    pub satuan_waktu: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Riwayat harga jual per masuk barang (tabel `daftar_harga_juals` atau `daftar_harga_jual_kliniks`).
#[model]
pub struct DaftarHargaJual {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode_obat_alkes: String,
    pub nama_obat_alkes: String,
    pub harga_dasar: String,
    pub harga_jual_1: Option<String>,
    pub harga_jual_2: Option<String>,
    pub harga_jual_3: Option<String>,
    pub diskon: String,
    pub ppn: String,
    pub tanggal_obat_masuk: String,
    #[default]
    pub jenis: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Riwayat harga jual klinik per masuk barang (`daftar_harga_jual_kliniks`); kolomnya sama
/// dengan `DaftarHargaJual`, tetapi tabelnya dipisah seperti skema lama.
#[model(table = "daftar_harga_jual_kliniks")]
pub struct DaftarHargaJualKlinik {
    pub id: i64,
    pub user_input: Option<String>,
    pub kode_obat_alkes: String,
    pub nama_obat_alkes: String,
    pub harga_dasar: String,
    pub harga_jual_1: Option<String>,
    pub harga_jual_2: Option<String>,
    pub harga_jual_3: Option<String>,
    pub diskon: String,
    pub ppn: String,
    pub tanggal_obat_masuk: String,
    #[default]
    pub jenis: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
