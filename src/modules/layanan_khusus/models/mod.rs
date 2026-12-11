//! Model modul `layanan_khusus`: ruang khusus, CSSD, bank darah, jenazah, ambulance, laundry,
//! ICU/HD, radioterapi, visum, dan transplantasi.

use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};

/// Master ruang layanan khusus (ICU/HCU/NICU/HD).
#[model]
pub struct LayananKhusus {
    pub id: i64,
    pub ruang_id: Option<i64>,
    pub jenis: String,
    pub nama_ruang: String,
    #[default]
    pub kapasitas: i32,
    #[default]
    pub terisi: i32,
    #[default]
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Paket instrumen CSSD beserta posisinya pada alur kotor → cuci → steril → distribusi.
#[model]
pub struct CssdPaket {
    pub id: i64,
    pub nama_paket: String,
    pub jenis: Option<String>,
    #[default]
    pub status: String,
    pub tanggal_status: Option<Date>,
    pub catatan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Stok kantong darah per golongan, rhesus, dan komponen.
#[model]
pub struct BankDarah {
    pub id: i64,
    pub golongan: String,
    pub rhesus: String,
    pub komponen: String,
    #[default]
    pub jumlah_kantong: i32,
    pub kedaluwarsa: Option<Date>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Penitipan jenazah sampai serah terima atau pemakaman.
#[model]
pub struct Jenazah {
    pub id: i64,
    pub pasien_id: Option<i64>,
    pub ruang_id: Option<i64>,
    pub nama: String,
    pub no_rm: Option<String>,
    pub tanggal_masuk: Timestamp,
    pub tanggal_keluar: Option<Timestamp>,
    #[default]
    pub status: String,
    pub penanggung_jawab: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Armada ambulance beserta status dan tarif per km.
#[model]
pub struct Ambulance {
    pub id: i64,
    pub supir_id: Option<i64>,
    pub nopol: String,
    pub supir: Option<String>,
    #[default]
    pub status: String,
    #[default]
    pub tarif_per_km: laravel::numeric::Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Arus linen kotor dan bersih per tanggal.
#[model]
pub struct Laundry {
    pub id: i64,
    pub jenis_linen: String,
    #[default]
    pub qty_kotor: i32,
    #[default]
    pub qty_bersih: i32,
    pub tanggal: Date,
    pub catatan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Penilaian ICU pada ruang intensif master; kategori dihitung server.
#[model]
pub struct IcuPenilaian {
    pub id: i64,
    pub layanan_id: Option<i64>,
    pub pasien_id: i64,
    pub nama_pasien: Option<String>,
    pub no_rm: Option<String>,
    pub tanggal: Date,
    #[default]
    pub ventilator: bool,
    pub skor: i32,
    pub kategori: String,
    pub catatan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Jadwal sesi hemodialisa 1-3 per pasien per tanggal.
#[model]
pub struct HdJadwal {
    pub id: i64,
    pub pasien_id: i64,
    pub nama_pasien: Option<String>,
    pub no_rm: Option<String>,
    pub layanan_id: Option<i64>,
    pub tanggal: Date,
    pub sesi: i32,
    #[default]
    pub status: String,
    pub catatan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Jadwal fraksi penyinaran radioterapi per pasien.
#[model]
pub struct RadioterapiJadwal {
    pub id: i64,
    pub pasien_id: i64,
    pub nama_pasien: Option<String>,
    pub no_rm: Option<String>,
    pub tanggal: Date,
    pub fraksi_ke: i32,
    pub dosis_gray: f64,
    #[default]
    pub jenis: String,
    #[default]
    pub status: String,
    pub catatan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Surat visum forensik hidup/mati; berstatus final terkunci.
#[model]
pub struct VisumForensik {
    pub id: i64,
    pub nama: String,
    pub no_identitas: Option<String>,
    pub tanggal: Date,
    pub jenis: String,
    pub no_surat: String,
    pub hasil: Option<String>,
    pub dokter_id: Option<i64>,
    #[default]
    pub status: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Antrean penerima organ; pencocokan FIFO per organ dan golongan darah.
#[model(table = "transplantasi_antrians")]
pub struct AntrianTransplantasi {
    pub id: i64,
    pub pasien_id: i64,
    pub nama_pasien: Option<String>,
    pub no_rm: Option<String>,
    pub organ: String,
    pub gol_darah: Option<String>,
    pub tanggal_daftar: Date,
    #[default]
    pub status: String,
    #[default]
    pub prioritas: i32,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
