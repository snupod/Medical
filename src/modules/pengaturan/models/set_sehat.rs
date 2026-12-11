use laravel::model::model;
use laravel::time::Timestamp;

/// Kredensial Satu Sehat, satu baris.
#[model]
pub struct SetSehat {
    pub id: i64,
    pub org_id: String,
    pub client_id: String,
    pub client_secret: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
