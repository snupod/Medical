use laravel::model::model;
use laravel::time::Timestamp;

/// Database eksternal, misalnya gudang utama yang disinkronkan.
#[model]
pub struct ExternalDatabase {
    pub id: i64,
    pub name: String,
    #[default]
    pub host: String,
    pub database: String,
    pub username: String,
    pub password: String,
    #[default]
    pub port: i32,
    #[default]
    pub active: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
