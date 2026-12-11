//! Posisi kerja pengguna menurut data pegawai: penyedia kontrak kernel [`PenyediaPosker`].

use async_trait::async_trait;
use laravel::container::singleton;
use laravel::db;

use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::Galat;
use crate::kernel::kontrak::PenyediaPosker;

/// Posisi kerja dicari pada staff, dokter, lalu perawat dalam satu kueri. Pegawai pertama yang
/// sudah ditempatkan pada suatu posisi yang menang; pegawai tanpa penempatan tidak menutup
/// pencarian, karena peran hanya datang dari posisi (pengguna tanpa posisi tidak berizin apa-apa).
struct PenyediaPoskerPegawai;

#[async_trait]
impl PenyediaPosker for PenyediaPoskerPegawai {
    async fn posker_pengguna(&self, id_pengguna: i64) -> Result<Option<i64>, Galat> {
        let posker: Option<i64> = db::query!(
            "SELECT status_pegawaian FROM (
                SELECT id, status_pegawaian, 1 AS urutan FROM staff WHERE user_id = {id_pengguna} AND status_pegawaian IS NOT NULL
                UNION ALL
                SELECT id, status_pegawaian, 2 FROM dokters WHERE user_id = {id_pengguna} AND status_pegawaian IS NOT NULL
                UNION ALL
                SELECT id, status_pegawaian, 3 FROM perawats WHERE user_id = {id_pengguna} AND status_pegawaian IS NOT NULL
            ) AS pegawai
            ORDER BY urutan, id
            LIMIT 1"
        )
        .scalar()
        .await
        .map_err(dari_galat_framework)?;

        Ok(posker)
    }
}

/// Daftarkan penyedia posisi kerja ke container di bawah kontraknya.
#[singleton(as = dyn PenyediaPosker)]
async fn penyedia_posker() -> laravel::Result<PenyediaPoskerPegawai> {
    Ok(PenyediaPoskerPegawai)
}
