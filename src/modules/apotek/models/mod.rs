//! Model modul `apotek`: faktur, prabayar, resep, stok, ledger, restriksi, monitor, dan depo.

use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};
use serde_json::Value;

/// Faktur apotek; kolom teks nama pasien/poli/dokter/penjamin tetap sebagai snapshot cetakan.
#[model]
pub struct Apotek {
    pub id: i64,
    pub kode_faktur: String,
    pub no_rm: Option<String>,
    pub pasien_id: Option<i64>,
    pub no_rawat: Option<String>,
    pub nama: String,
    pub alamat: Option<String>,
    pub tanggal: Date,
    pub jenis_resep: String,
    #[default]
    pub jenis_rawat: String,
    pub poli: Option<String>,
    pub poli_id: Option<i64>,
    pub dokter: Option<String>,
    pub dokter_id: Option<i64>,
    pub penjamin: String,
    pub penjamin_id: Option<i64>,
    #[default]
    pub embalase_poin: Decimal,
    #[default]
    pub sub_total: Decimal,
    #[default]
    pub embis_total: Decimal,
    #[default]
    pub total: Decimal,
    pub note_apotek: Option<String>,
    #[default]
    pub status_kasir: i32,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Baris prabayar: obat yang menunggu pembayaran kasir.
#[model]
pub struct ApotekPrebayar {
    pub id: i64,
    pub kode_faktur: String,
    pub no_rm: String,
    pub nama: String,
    pub tanggal: Date,
    pub nama_obat_alkes: String,
    pub kode_obat_alkes: String,
    #[default]
    pub harga: Decimal,
    #[default]
    pub qty: Decimal,
    #[default]
    pub total: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Resep domain apotek: episode asal beserta status draf/diverifikasi/dibatalkan.
#[model(table = "apotek_reseps")]
pub struct Resep {
    pub id: i64,
    pub episode_type: String,
    pub episode_id: Option<i64>,
    pub pasien_id: Option<i64>,
    pub pendaftaran_id: Option<i64>,
    pub dokter_id: Option<i64>,
    pub tanggal: Timestamp,
    #[default]
    pub formularium: i32,
    #[default]
    pub status: String,
    pub dibuat_oleh: Option<i64>,
    pub diverifikasi_oleh: Option<i64>,
    pub diverifikasi_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Baris item resep; kode barang wajib karena aturan keselamatan memetakan lewat kode.
#[model(table = "apotek_resep_items")]
pub struct ResepItem {
    pub id: i64,
    pub apotek_resep_id: i64,
    pub kode_barang: String,
    pub nama_barang: String,
    pub qty: Decimal,
    pub satuan: Option<String>,
    pub ruang_id: Option<i64>,
    pub asal_resep: Option<String>,
    pub sisa_layanan_qty: Option<Decimal>,
    pub instruksi: Option<String>,
    pub signa: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Ledger stok: setiap perubahan menjadi baris yang tidak pernah diubah.
#[model(table = "apotek_stok_mutasi")]
pub struct StokMutasi {
    pub id: i64,
    pub kode_obat: String,
    pub batch: Option<String>,
    pub expired: Option<String>,
    pub tipe: String,
    pub qty: Decimal,
    pub satuan: Option<String>,
    pub qty_sebelum: Decimal,
    pub qty_sesudah: Decimal,
    pub referensi_tipe: Option<String>,
    pub referensi_id: Option<i64>,
    pub referensi_ref: Option<String>,
    pub dibalik_oleh: Option<i64>,
    pub catatan: Option<String>,
    pub user_input: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Jejak audit petugas yang melewati aturan keselamatan.
#[model(table = "apotek_audit_bypass")]
pub struct AuditBypass {
    pub id: i64,
    pub episode_ref: String,
    pub kode_barang: String,
    pub nama_barang: String,
    pub jenis_pelanggaran: String,
    pub rincian: Value,
    pub alasan: String,
    pub disetujui_oleh: Option<i64>,
    pub disetujui_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Restriksi hari: obat hanya boleh diberikan pada hari tertentu (1 = Senin).
#[model(table = "apotek_restriksi_hari")]
pub struct RestriksiHari {
    pub id: i64,
    pub kode_barang: String,
    pub hari: i32,
    pub catatan: Option<String>,
    #[default]
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Restriksi variabel: formularium minimal, diagnosis, dan DPJP yang diizinkan.
#[model(table = "apotek_restriksi_variabel")]
pub struct RestriksiVariabel {
    pub id: i64,
    pub kode_barang: String,
    pub formularium: Option<i32>,
    pub diagnosis: Option<Value>,
    pub dpjp: Option<Value>,
    pub catatan: Option<String>,
    #[default]
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Restriksi dimensi pasien: jenis kelamin dan rentang usia.
#[model(table = "apotek_restriksi_dimensis")]
pub struct RestriksiDimensi {
    pub id: i64,
    pub kode_barang: String,
    pub dimensi: String,
    pub jenis_kelamin: Option<String>,
    pub usia_min: Option<i32>,
    pub usia_max: Option<i32>,
    pub catatan: Option<String>,
    #[default]
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Stok apotek per batch; pengurangannya FEFO dan lewat ledger.
#[model]
pub struct StokApotek {
    pub id: i64,
    pub kode_obat: String,
    pub nama_obat: String,
    #[default]
    pub qty: Decimal,
    pub satuan: String,
    pub expired: Date,
    pub user_input: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Stok terbuka: obat/BHP yang sudah dibuka beserta volumenya.
#[model]
pub struct StokTerbuka {
    pub id: i64,
    pub kode_obat: String,
    pub nama_obat: String,
    #[default]
    pub volume: Decimal,
    pub satuan: String,
    #[default]
    pub ukuran: Decimal,
    pub tanggal_kadaluarsa: Date,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Monitor apotek: satu baris pasien aktif yang dipanggil operator.
#[model]
pub struct StatusMonitorApotek {
    pub id: i64,
    pub no_rawat: Option<String>,
    pub signature: Option<String>,
    pub statements: Option<Value>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Depo farmasi berdiri sendiri dengan stoknya sendiri.
#[model]
pub struct DepoFarmasi {
    pub id: i64,
    pub ruang_id: Option<i64>,
    pub kode: String,
    pub nama: String,
    pub ruang: Option<String>,
    #[default]
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Stok barang milik satu depo; satu barang satu baris per depo.
#[model]
pub struct DepoStok {
    pub id: i64,
    pub depo_id: i64,
    pub kode_barang: String,
    pub nama_barang: String,
    #[default]
    pub satuan: String,
    #[default]
    pub qty: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
