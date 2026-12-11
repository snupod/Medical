//! Model modul `sdm_payroll`: jabatan, periode, gaji, kehadiran, dan cuti.

use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};

/// Periode penggajian bulanan.
#[model(table = "payroll_periodes")]
pub struct Periode {
    pub id: i64,
    pub periode: Date,
    /// Bila terisi, data gaji periode ini tidak boleh diubah lagi.
    #[default]
    pub harga_lock: bool,
    pub catatan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Jabatan SDM untuk pegajian gaji.
#[model]
pub struct JabatanSdm {
    pub id: i64,
    pub nama: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Pegajian gaji satu pegawai untuk satu periode; `nomor` membuatnya idempoten.
#[model]
pub struct PegajianGaji {
    pub id: i64,
    pub nomor: String,
    pub user_id: i64,
    pub periode_id: i64,
    pub jabatan_id: Option<i64>,
    pub jumlah: f64,
    #[default]
    pub potongan: f64,
    #[default]
    pub tunjangan: f64,
    pub catatan: Option<String>,
    #[default]
    pub status_ptkp: String,
    #[default]
    pub npwp: bool,
    #[default]
    pub iuran_pensiun: f64,
    #[default]
    pub bruto: f64,
    #[default]
    pub pph21: f64,
    #[default]
    pub metode_pph: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl PegajianGaji {
    /// Gaji akhir = jumlah + tunjangan − potongan, tidak pernah di bawah nol.
    pub fn jumlah_final(&self) -> f64 {
        (self.jumlah + self.tunjangan - self.potongan).max(0.0)
    }

    /// Gaji bersih = gaji akhir − PPh 21, tidak pernah di bawah nol.
    pub fn jumlah_bersih(&self) -> f64 {
        (self.jumlah_final() - self.pph21).max(0.0)
    }
}

/// Kehadiran harian satu pegawai.
#[model]
pub struct Absensi {
    pub id: i64,
    pub user_id: i64,
    pub tanggal: Date,
    /// Kosong berarti belum absen.
    pub jam_masuk: Option<jiff::civil::Time>,
    pub jam_keluar: Option<jiff::civil::Time>,
    pub status: String,
    pub catatan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Pengajuan cuti satu pegawai.
#[model]
pub struct Cuti {
    pub id: i64,
    pub user_id: i64,
    pub mulai: Date,
    pub selesai: Date,
    pub jenis: String,
    #[default]
    pub status: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
