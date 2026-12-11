//! Kredensial layanan gudang utama.

use laravel::config::Section;

/// Kunci API yang dipakai instalasi gudang utama mengakses endpoint `/gudang-utama`.
#[derive(Clone, Section)]
pub struct GudangUtama {
    /// Dibaca dari `GUDANG_API_KEY`. Bila kosong, endpoint yang dilindungi ditutup.
    #[env("GUDANG_API_KEY")]
    pub api_key: Option<String>,
}
