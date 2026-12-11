//! Model modul `penunjang` untuk gizi: menu makan, pesanan makan pasien, acuan tumbuh, dan
//! penimbangan balita.

use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

/// Menu makan per nama hari.
#[model(table = "gizi_menu_makans")]
pub struct MenuMakan {
    pub id: i64,
    pub nama: String,
    pub hari: String,
    pub jenis: String,
    #[default]
    pub harga: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Pesanan makan pasien; menu boleh kosong agar pesanan tetap tercatat.
#[model(table = "gizi_pesan_makans")]
pub struct PesanMakan {
    pub id: i64,
    pub user_id: Option<i64>,
    pub nomor_register: Option<String>,
    /// Nama pasien manual untuk pesanan tanpa data pasien lokal.
    pub pasien: Option<String>,
    pub pasien_id: Option<i64>,
    pub tanggal: Date,
    pub menu_id: Option<i64>,
    pub label: Option<String>,
    #[default]
    pub jumlah: i64,
    pub catatan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Acuan tumbuh median berat dan tinggi badan per bulan usia.
#[model]
pub struct GiziAcuan {
    pub id: i64,
    pub bulan: i32,
    pub bb_median_l: f64,
    pub bb_median_p: f64,
    pub tb_median_l: f64,
    pub tb_median_p: f64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Penimbangan balita posyandu; status gizinya dihitung server terhadap acuan.
#[model]
pub struct GiziPenimbangan {
    pub id: i64,
    pub pasien_id: Option<i64>,
    /// Snapshot nama dan nomor rekam medis pasien.
    pub nama_pasien: Option<String>,
    pub no_rm: Option<String>,
    pub tanggal: Date,
    pub umur_bulan: i32,
    /// `L` atau `P`.
    pub jk: String,
    pub bb: f64,
    pub tb: Option<f64>,
    pub status_bb_u: Option<String>,
    pub status_tb_u: Option<String>,
    pub status_bb_tb: Option<String>,
    pub petugas: Option<String>,
    pub petugas_id: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
