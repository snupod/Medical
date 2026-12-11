use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use super::Role;

/// Posisi kerja pegawai. Peran melekat pada posisi, bukan pada akun pengguna.
#[model]
pub struct Posker {
    pub id: i64,
    pub nama: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to_many(table = "posker_role", foreign_join_key = "posker_id", related_join_key = "role_id")]
    pub roles: BelongsToMany<Role>,
}
