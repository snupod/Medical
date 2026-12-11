use laravel::model::model;
use laravel::time::Timestamp;

/// Kredensial layanan BPJS (VClaim dan Mobile JKN), satu baris.
#[model]
pub struct SetBpjs {
    pub id: i64,
    pub kpfk: String,
    pub consid: String,
    pub username: String,
    pub password: String,
    pub secret_key: String,
    pub user_key: String,
    pub kedeputian_wilayah: Option<String>,
    pub kantor_cabang: Option<String>,
    pub user_mjkn: Option<String>,
    pub password_mjkn: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
