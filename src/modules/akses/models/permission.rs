use laravel::model::model;
use laravel::time::Timestamp;

/// Satu izin bernama `domain.aksi`, misalnya `kasir.transaksi`.
#[model]
pub struct Permission {
    pub id: i64,
    pub name: String,
    pub guard_name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
