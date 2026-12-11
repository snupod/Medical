use async_trait::async_trait;

use crate::kernel::galat::Galat;

/// Pemasok posisi kerja pengguna. Disediakan modul `sdm_payroll`, pemilik data pegawai.
#[async_trait]
pub trait PenyediaPosker: Send + Sync {
    /// Id posisi kerja yang dipegang pengguna, atau `None` bila ia bukan pegawai atau belum
    /// ditempatkan pada suatu posisi.
    async fn posker_pengguna(&self, id_pengguna: i64) -> Result<Option<i64>, Galat>;
}
