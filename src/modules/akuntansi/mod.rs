//! Akuntansi: bagan akun dan jurnal umum seimbang.

mod handlers;
mod jurnal;
mod models;

pub use handlers::routes;
pub use models::{Coa, JurnalUmum, JurnalUmumDetail};
