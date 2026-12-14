use laravel::model::model;
use laravel::time::Timestamp;

/// Identitas dan tampilan aplikasi (tabel `web_settings`), satu baris.
#[model]
pub struct WebSetting {
    pub id: i64,
    pub nama: Option<String>,
    pub alamat: Option<String>,
    pub profile_image: Option<String>,
    pub kode_klinik: Option<String>,
    pub kode_group_klinik: Option<String>,
    pub no_telp: Option<String>,
    pub video_youtube: Option<String>,
    #[default]
    pub is_bpjs_active: bool,
    #[default]
    pub is_satusehat_active: bool,
    #[default]
    pub is_gudangutama_active: bool,
    pub token_monitor: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
