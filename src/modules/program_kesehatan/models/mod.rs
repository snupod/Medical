//! Model modul `program_kesehatan`: KIA, KB, imunisasi, kesling, surveilans, SPM, dan PIS-PK.

use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};

/// Register ibu KIA beserta risikonya.
#[model]
pub struct KiaRegister {
    pub id: i64,
    pub pasien_id: i64,
    pub no_rm: Option<String>,
    pub nama_ibu: String,
    pub hpht: Option<Date>,
    pub hpl: Option<Date>,
    #[default]
    pub status: String,
    #[default]
    pub risiko: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Kunjungan ANC/PNC/bayi/balita pada satu register KIA.
#[model]
pub struct KiaKunjungan {
    pub id: i64,
    pub register_id: i64,
    pub tanggal: Date,
    pub jenis: String,
    pub bb: Option<f64>,
    pub tb: Option<f64>,
    pub tensi: Option<String>,
    pub djj: Option<i32>,
    pub keluhan: Option<String>,
    pub tindakan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Peserta KB beserta jadwal kontrol ulangnya.
#[model]
pub struct KbPeserta {
    pub id: i64,
    pub pasien_id: i64,
    pub nama_pasien: Option<String>,
    pub no_rm: Option<String>,
    pub metode: String,
    pub tanggal_pasang: Date,
    pub kontrol_berikutnya: Option<Date>,
    #[default]
    pub status: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Jadwal imunisasi IDAI: usia minimal per vaksin dan dosis.
#[model]
pub struct ImunisasiJadwal {
    pub id: i64,
    pub vaksin: String,
    pub dosis_ke: i32,
    pub usia_bulan_min: i32,
    pub combo_grup: Option<String>,
    pub keterangan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Riwayat pemberian vaksin; satu dosis tercatat sekali per pasien.
#[model]
pub struct ImunisasiRiwayat {
    pub id: i64,
    pub pasien_id: i64,
    pub nama_pasien: Option<String>,
    pub no_rm: Option<String>,
    pub jadwal_id: Option<i64>,
    pub vaksin: String,
    #[default]
    pub dosis_ke: i32,
    pub tanggal: Date,
    pub usia_bulan: Option<i32>,
    pub merk: Option<String>,
    pub no_batch: Option<String>,
    pub tempat: Option<String>,
    pub petugas: Option<String>,
    pub petugas_id: Option<i64>,
    pub reaksi: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Pemeriksaan kesehatan lingkungan.
#[model]
pub struct KeslingPemeriksaan {
    pub id: i64,
    pub jenis: String,
    pub lokasi: String,
    pub tanggal: Date,
    pub hasil: String,
    pub tindak_lanjut: Option<String>,
    pub petugas: Option<String>,
    pub petugas_id: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Master penyakit surveilans STP beserta ambang KLB-nya.
#[model]
pub struct StpPenyakit {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub kategori: String,
    #[default]
    pub klb_ambang: i32,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Laporan mingguan surveilans; satu baris per penyakit, tahun, dan minggu.
#[model]
pub struct StpLaporan {
    pub id: i64,
    pub penyakit_id: i64,
    pub tahun: i32,
    pub minggu_ke: i32,
    #[default]
    pub suspek: i32,
    #[default]
    pub konfirmasi: i32,
    #[default]
    pub klb: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Keluarga PIS-PK; unik per nomor kartu keluarga.
#[model]
pub struct PisPkKeluarga {
    pub id: i64,
    pub no_kk: String,
    pub alamat: Option<String>,
    #[default]
    pub jml_anggota: i32,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Nilai satu indikator IKS pada satu keluarga PIS-PK.
#[model]
pub struct PisPkIndikator {
    pub id: i64,
    pub keluarga_id: i64,
    pub kode: String,
    #[default]
    pub nilai: bool,
    #[default]
    pub berlaku: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Capaian SPM per indikator dan periode bulanan.
#[model]
pub struct SpmCapaian {
    pub id: i64,
    pub indikator: String,
    pub target: f64,
    pub capaian: f64,
    pub periode: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
