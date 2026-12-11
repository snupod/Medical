use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct Perawat {
    pub id: i64,
    pub nama: String,
    pub profile: Option<String>,
    pub nik: String,
    pub npwp: String,
    pub tgl_masuk: Date,
    /// Posisi kerja (kunci ke `poskers`), yang membawa peran pengguna.
    pub status_pegawaian: Option<i64>,
    pub tempat_lahir: Option<String>,
    pub tanggal_lahir: Option<Date>,
    pub alamat: Option<String>,
    pub rt: Option<i32>,
    pub rw: Option<i32>,
    pub kode_pos: Option<i32>,
    pub kewarganegaraan: String,
    pub seks: Option<String>,
    pub agama: Option<String>,
    pub pendidikan: Option<String>,
    pub goldar: Option<i64>,
    pub pernikahan: Option<String>,
    pub telepon: Option<String>,
    pub provinsi_kode: Option<String>,
    pub kabupaten_kode: Option<String>,
    pub kecamatan_kode: Option<String>,
    pub desa_kode: Option<String>,
    pub suku: Option<i32>,
    pub bahasa: Option<i32>,
    pub bangsa: Option<i32>,
    pub verifikasi: Option<i32>,
    /// Akun pengguna perawat.
    pub user_id: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
