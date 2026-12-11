//! Model modul `bridging`: SEP, klaim JKN, jejak panggilan, token, dan antrean sinkronisasi.

use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

/// Jejak satu panggilan bridging ke layanan luar.
#[model]
pub struct BridgingLog {
    pub id: i64,
    pub sistem: String,
    pub endpoint: Option<String>,
    pub metode: String,
    pub headers: Option<serde_json::Value>,
    pub request: Option<serde_json::Value>,
    pub response: Option<serde_json::Value>,
    pub kode_http: Option<u32>,
    pub durasi_ms: Option<u64>,
    pub ip_asal: Option<String>,
    pub user_input: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Token layanan luar yang dipakai ulang selama masih berlaku.
#[model(table = "bridging_token_kuncis")]
pub struct KunciToken {
    pub id: i64,
    pub sistem: String,
    pub access_token: Option<String>,
    pub kedaluwarsa: Option<Timestamp>,
    pub metadata_lain: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Hasil pemeriksaan kesehatan satu sistem bridging.
#[model(table = "bridging_kesehatans")]
pub struct KesehatanBridging {
    pub id: i64,
    pub sistem: String,
    pub endpoint: Option<String>,
    pub status: String,
    pub kode_http: Option<u16>,
    pub latency_ms: Option<u32>,
    pub pesan: Option<String>,
    pub diperiksa_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// SEP BPJS: surat eligibilitas peserta.
#[model(table = "bpjs_seps")]
pub struct Sep {
    pub id: i64,
    pub no_sep: String,
    pub no_kartu: String,
    pub pasien_id: Option<i64>,
    pub pendaftaran_id: Option<i64>,
    pub no_rm: Option<String>,
    pub nama_pasien: String,
    pub tanggal_sep: Date,
    pub jenis_pelayanan: String,
    pub kelas_rawat: Option<String>,
    pub kode_diagnosa: Option<String>,
    pub kode_poli: Option<String>,
    pub kode_dokter: Option<String>,
    pub no_rujukan: Option<String>,
    pub ppk_rujukan: Option<String>,
    pub tgl_rujukan: Option<Date>,
    pub asal_rujukan: String,
    pub status: String,
    pub status_bridging: String,
    pub catatan: Option<String>,
    pub dibuat_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Klaim JKN satu SEP beserta empat basis biayanya.
#[model(table = "bpjs_klaims")]
pub struct Klaim {
    pub id: i64,
    pub no_sep: String,
    pub no_fpk: Option<String>,
    pub no_kartu: Option<String>,
    pub nama_peserta: Option<String>,
    pub no_rm: Option<String>,
    pub kelas_rawat: Option<u32>,
    pub poli: Option<String>,
    pub tgl_sep: Option<String>,
    pub tgl_pulang: Option<String>,
    pub jenis_pelayanan: Option<String>,
    pub inacbg_kode: Option<String>,
    pub inacbg_nama: Option<String>,
    pub biaya_pengajuan: Decimal,
    pub biaya_setujui: Decimal,
    pub biaya_tarif_grouper: Decimal,
    pub biaya_tarif_rs: Decimal,
    pub biaya_topup: Decimal,
    pub status: u32,
    pub oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Berkas klaim JKN bulanan.
#[model(table = "berkas_klaims")]
pub struct BerkasKlaim {
    pub id: i64,
    pub tahun: u16,
    pub bulan: u8,
    pub jenis_pelayanan: u8,
    pub status: String,
    pub jumlah_sep: u32,
    pub dikirim_oleh: Option<i64>,
    pub dikirim_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu tarif INA-CBG untuk kombinasi kode + regional + kelas + jenis.
#[model(table = "inacbg_tarifs")]
pub struct InacbgTarif {
    pub id: i64,
    pub inacbg: String,
    pub regional: String,
    pub kode_tarif: Option<String>,
    pub kelas_rawat: Option<u8>,
    pub jenis_pelayanan: Option<u8>,
    pub tarif_original: Option<Decimal>,
    pub tarif: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Grouping INA-CBG satu kunjungan: tarif katalog dikurangi total tagihan.
#[model(table = "inacbg_groupings")]
pub struct InacbgGrouping {
    pub id: i64,
    pub pendaftaran_id: i64,
    pub pembayaran_tagihan_id: Option<i64>,
    pub inacbg: String,
    pub regional: String,
    pub kelas_rawat: u8,
    pub jenis_pelayanan: u8,
    pub tarif_inacbg: Decimal,
    pub total_tagihan: Decimal,
    pub sisa_pasien: Decimal,
    pub komponen: serde_json::Value,
    pub status: String,
    pub grouping_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Antrean sinkronisasi Satu Sehat satu resource.
#[model]
pub struct KemkesSinkron {
    pub id: i64,
    pub resource: String,
    pub kunci_lokal: String,
    pub ref_id: Option<String>,
    pub status_request: String,
    pub payload: Option<serde_json::Value>,
    pub respons: Option<serde_json::Value>,
    pub kode_http: Option<u32>,
    pub kirim_pada: Option<Timestamp>,
    pub percobaan: u32,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Antrean laporan ke Kemenkes satu periode.
#[model]
pub struct KemkesLaporanAntrean {
    pub id: i64,
    pub sistem: String,
    pub jenis: String,
    pub periode_awal: Date,
    pub periode_akhir: Option<Date>,
    pub status_request: String,
    pub payload: Option<serde_json::Value>,
    pub respons: Option<serde_json::Value>,
    pub kode_http: Option<u32>,
    pub kirim_pada: Option<Timestamp>,
    pub percobaan: u32,
    pub buat_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
