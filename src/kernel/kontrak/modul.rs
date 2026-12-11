use async_trait::async_trait;

use crate::kernel::galat::Galat;

/// Pemasok modul yang aktif pada fasilitas aktif. Disediakan modul `pengaturan`.
#[async_trait]
pub trait PenyediaModul: Send + Sync {
    /// Kode modul yang aktif; kosong bila belum ada fasilitas terpasang.
    async fn modul_aktif(&self) -> Result<Vec<String>, Galat>;
}
