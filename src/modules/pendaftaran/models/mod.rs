#![allow(non_snake_case)]

//! Model modul `pendaftaran`.

use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

use crate::modules::master::{Penjamin, Poli};
use crate::modules::pasien::Pasien;
use crate::modules::sdm_payroll::Dokter;

/// Satu kunjungan: pasien mendaftar ke poli dan dokter pada satu waktu.
/// Kolom `tanggal_kujungan` dipertahankan ejaannya dari aplikasi lama; isinya teks
/// `YYYY-MM-DD HH:MM:SS`.
#[model]
pub struct Pendaftaran {
    pub id: i64,
    pub tanggal_kujungan: String,
    pub nomor_rm: String,
    pub pasien_id: Option<i64>,
    pub nomor_register: String,
    pub poli_id: Option<i64>,
    pub dokter_id: Option<i64>,
    /// Id penjamin; nama kolom asli kapital dan dipertahankan demi cutover,
    /// jadi nama fieldnya juga kapital agar kunci asingnya tertaut.
    #[allow(non_snake_case)]
    pub Penjamin: Option<i64>,
    /// Nomor antrian, mis. `A-12` atau `12`.
    pub antrian: Option<String>,
    pub no_urut: Option<String>,
    pub alasan_batal: Option<String>,
    /// 1=offline, 2=online, 3=BPJS/MJKN (teks, seperti lama).
    pub status: Option<String>,
    pub biaya_registrasi: Option<Decimal>,
    /// `sakit` atau `sehat`.
    pub jenis_kunjungan: Option<String>,
    pub perawatan: Option<String>,
    pub tanggal_pulang: Option<Timestamp>,
    #[default]
    pub final_hasil: bool,
    pub final_hasil_oleh: Option<i64>,
    pub final_hasil_tanggal: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub pasien: BelongsTo<Option<Pasien>>,
    #[belongs_to]
    pub poli: BelongsTo<Option<Poli>>,
    #[belongs_to]
    pub dokter: BelongsTo<Option<Dokter>>,
    #[belongs_to(foreign_key = "Penjamin")]
    pub penjamin: BelongsTo<Option<Penjamin>>,
}

/// Status panggilan antrian per kunjungan (dipakai monitor dan MJKN); nilainya teks seperti lama.
#[model]
pub struct PendaftaranStatus {
    pub id: i64,
    pub nomor_rm: String,
    pub pasien_id: Option<i64>,
    pub nomor_register: String,
    pub register_id: Option<i64>,
    pub tanggal_kujungan: String,
    pub status_panggil: String,
    pub status_pendaftaran: String,
    #[column("Status_aplikasi")]
    pub status_aplikasi: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Nomor antrian dari jalur mandiri (pendaftaran online dan MJKN).
#[model(table = "antrian__pasiens")]
pub struct AntrianPasien {
    pub id: i64,
    pub pasien_id: Option<i64>,
    pub prefix: String,
    pub nomor: i64,
    pub tanggal: Option<Date>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub pasien: BelongsTo<Option<Pasien>>,
}

/// Loket fisik; namanya menjadi prefix nomor antrian polinya.
#[model]
pub struct Loket {
    pub id: i64,
    pub nama: String,
    pub poli_id: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub poli: BelongsTo<Option<Poli>>,
}

/// Loket tampilan monitor antrian menurut kategorinya.
#[model]
pub struct MonitorLoket {
    pub id: i64,
    pub nama: String,
    /// pendaftaran | perawat | dokter
    pub kategori: String,
    pub poli_id: Option<i64>,
    pub dokter_id: Option<i64>,
    #[default]
    pub is_active: bool,
    #[default]
    pub urutan: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub poli: BelongsTo<Option<Poli>>,
    #[belongs_to]
    pub dokter: BelongsTo<Option<Dokter>>,
}

/// Satu baris `monitor_loket_poli`: satu loket monitor melayani banyak poli.
#[model(table = "monitor_loket_poli")]
pub struct MonitorLoketPoli {
    pub id: i64,
    pub monitor_loket_id: i64,
    pub poli_id: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub monitor_loket: BelongsTo<MonitorLoket>,
    #[belongs_to]
    pub poli: BelongsTo<Poli>,
}

/// Pasangan kunjungan dan loket monitor: 1=menunggu, 2=dilayani, 3=selesai, 4=diganti.
#[model]
pub struct LoketAssignment {
    pub id: i64,
    pub nomor_register: String,
    pub monitor_loket_id: Option<i64>,
    #[default]
    pub status: i64,
    pub assigned_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub monitor_loket: BelongsTo<Option<MonitorLoket>>,
}

/// Satu aksi kiosk anjungan mandiri.
#[model(table = "anjungan_aksis")]
pub struct AnjunganAksi {
    pub id: i64,
    pub kode_panggil: String,
    pub no_rm: Option<String>,
    pub nama_pasien: Option<String>,
    pub poli_id: Option<i64>,
    /// loket | poli | apotek | lab
    pub jenis: String,
    /// menunggu | dipanggil | selesai | batal
    pub status: String,
    pub antrian: Option<String>,
    pub tanggal: Date,
    pub waktu_dipanggil: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub poli: BelongsTo<Option<Poli>>,
}

/// Satu pasangan kunci-nilai konfigurasi kiosk anjungan.
#[model(table = "anjungan_settingan_kv")]
pub struct AnjunganSettingan {
    pub id: i64,
    pub kunci: String,
    pub nilai: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
