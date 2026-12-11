//! Model modul `rawat_inap`: ruangan, kamar, tempat tidur, rencana, permintaan tempat tidur,
//! mutasi ruang, tarif kamar, dan admisi.

use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

use crate::modules::pasien::Pasien;
use crate::modules::pendaftaran::Pendaftaran;
use crate::modules::sdm_payroll::Dokter;

/// Ruang rawat inap menurut jenisnya (Intensive, Reguler, dst).
#[model(table = "rawat_inap_ruangans")]
pub struct Ruangan {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub jenis_ruang: String,
    pub kelas: Option<i64>,
    #[default]
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Kamar dalam satu ruangan beserta kelasnya.
#[model(table = "rawat_inap_kamars")]
pub struct Kamar {
    pub id: i64,
    pub rawat_inap_ruangan_id: i64,
    pub nama_kamar: String,
    pub kelas: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to(foreign_key = "rawat_inap_ruangan_id")]
    pub ruangan: BelongsTo<Ruangan>,
}

/// Tempat tidur dalam satu kamar; statusnya kosong, terisi, atau perbaikan.
#[model(table = "rawat_inap_tempat_tidurs")]
pub struct TempatTidur {
    pub id: i64,
    pub rawat_inap_kamar_id: i64,
    pub nama_tempat_tidur: String,
    #[default]
    pub status: String,
    pub tarif_harian: Option<Decimal>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to(foreign_key = "rawat_inap_kamar_id")]
    pub kamar: BelongsTo<Kamar>,
}

/// Rencana klinis rawat inap (indikasi) milik dokter.
#[model(table = "rawat_inap_rencanas")]
pub struct Rencana {
    pub id: i64,
    pub pendaftaran_id: i64,
    pub pasien_id: Option<i64>,
    pub dokter_id: Option<i64>,
    pub jenis_ruang: Option<String>,
    pub tanggal: Date,
    pub indikasi: String,
    #[default]
    pub status: String,
    pub dibuat_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub pendaftaran: BelongsTo<Pendaftaran>,
    #[belongs_to]
    pub pasien: BelongsTo<Option<Pasien>>,
    #[belongs_to]
    pub dokter: BelongsTo<Option<Dokter>>,
}

/// Permintaan tempat tidur (kelas, prioritas) milik pelayanan.
#[model(table = "rawat_inap_permintaan_tempat_tidurs")]
pub struct PermintaanTempatTidur {
    pub id: i64,
    pub rawat_inap_rencana_id: Option<i64>,
    pub pasien_id: Option<i64>,
    pub kelas_direncanakan: Option<i64>,
    pub kelas_alternatif: Option<i64>,
    #[default]
    pub prioritas: i64,
    /// kosong | dipenuhi | batal
    #[default]
    pub status: String,
    pub tempat_tidur_id: Option<i64>,
    pub pemohon: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to(foreign_key = "rawat_inap_rencana_id")]
    pub rencana: BelongsTo<Option<Rencana>>,
    #[belongs_to]
    pub pasien: BelongsTo<Option<Pasien>>,
    #[belongs_to]
    pub tempat_tidur: BelongsTo<Option<TempatTidur>>,
}

/// Perpindahan kamar; nama kamar disimpan teks agar tetap tercatat walau master kamar berubah.
#[model]
pub struct MutasiRuang {
    pub id: i64,
    pub pendaftaran_id: Option<i64>,
    pub pasien_id: Option<i64>,
    pub kamar_asal_id: Option<i64>,
    pub kamar_tujuan_id: Option<i64>,
    pub kamar_asal: Option<String>,
    pub kamar_tujuan: String,
    pub kelas_asal: Option<String>,
    pub kelas_tujuan: Option<String>,
    pub tanggal: Date,
    pub alasan: Option<String>,
    pub dibuat_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub pendaftaran: BelongsTo<Option<Pendaftaran>>,
    #[belongs_to]
    pub pasien: BelongsTo<Option<Pasien>>,
    #[belongs_to(foreign_key = "kamar_asal_id")]
    pub kamar_asal_baris: BelongsTo<Option<Kamar>>,
    #[belongs_to(foreign_key = "kamar_tujuan_id")]
    pub kamar_tujuan_baris: BelongsTo<Option<Kamar>>,
}

/// Tarif kamar per hari per pasangan [nama_ruang, kelas]; disimpan idempoten.
#[model]
pub struct TarifKamar {
    pub id: i64,
    pub ruang_id: Option<i64>,
    pub kode_kamar: Option<String>,
    pub nama_ruang: String,
    pub kelas: String,
    pub tarif_per_hari: Decimal,
    #[default]
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub ruang: BelongsTo<Option<Ruangan>>,
}

/// Satu episode rawat inap: pasien menempati satu tempat tidur sejak masuk sampai keluar.
#[model(table = "rawat_inap_admisis")]
pub struct Admisi {
    pub id: i64,
    pub pendaftaran_id: i64,
    pub pasien_id: Option<i64>,
    pub dokter_id: Option<i64>,
    pub rawat_inap_tempat_tidur_id: Option<i64>,
    pub kelas: Option<i64>,
    pub tanggal_masuk: Timestamp,
    pub tanggal_keluar: Option<Timestamp>,
    /// Nilai [`super::domain::CaraKeluar`].
    pub cara_keluar: Option<String>,
    pub kondisi_keluar: Option<String>,
    /// dirawat | pulang
    #[default]
    pub status: String,
    pub dibuat_oleh: Option<i64>,
    pub dipulangkan_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub pendaftaran: BelongsTo<Pendaftaran>,
    #[belongs_to]
    pub pasien: BelongsTo<Option<Pasien>>,
    #[belongs_to]
    pub dokter: BelongsTo<Option<Dokter>>,
    #[belongs_to(foreign_key = "rawat_inap_tempat_tidur_id")]
    pub tempat_tidur: BelongsTo<Option<TempatTidur>>,
}
