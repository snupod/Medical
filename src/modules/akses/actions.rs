//! Kasus pakai modul akses.

use std::sync::Arc;

use laravel::db;

use crate::adaptor::galat::ke_galat_framework;
use crate::kernel::izin::{self, IzinPengguna};
use crate::kernel::kontrak::PenyediaPosker;

/// Izin pengguna `id` menurut rantai akun → posisi kerja → peran → izin. Dimuat sekali per
/// permintaan: panggilan berikutnya pada permintaan yang sama membaca hasil yang sama.
#[laravel::once]
pub async fn izin_pengguna(id: i64) -> laravel::Result<Arc<IzinPengguna>> {
    let penyedia = laravel::resolve::<dyn PenyediaPosker>().await?;
    let posker = penyedia.posker_pengguna(id).await.map_err(ke_galat_framework)?;

    Ok(Arc::new(match posker {
        Some(posker) => IzinPengguna::baru(izin_posker(posker).await?),
        None => IzinPengguna::default(),
    }))
}

/// Gagalkan bila pengguna `id` tidak berizin `nama` (`domain.aksi`). Penolakan terlihat sebagai
/// galat 403.
pub async fn periksa_izin(id: i64, nama: &str) -> laravel::Result<()> {
    let izin = izin_pengguna(id).await?;

    izin::periksa(&izin, nama).map_err(ke_galat_framework)
}

/// Nama peran pada posisi kerja itu beserta nama izin tiap peran, dalam satu kueri.
async fn izin_posker(posker: i64) -> laravel::Result<Vec<(String, Vec<String>)>> {
    let pasangan: Vec<(String, Option<String>)> = db::query!(
        "SELECT r.name AS peran, p.name AS izin
         FROM posker_role pr
         JOIN roles r ON r.id = pr.role_id
         LEFT JOIN role_has_permissions rp ON rp.role_id = r.id
         LEFT JOIN permissions p ON p.id = rp.permission_id
         WHERE pr.posker_id = {posker}
         ORDER BY r.name, p.name"
    )
    .select_as()
    .await?;

    let mut per_peran: Vec<(String, Vec<String>)> = Vec::new();
    for (peran, izin) in pasangan {
        match per_peran.last_mut().filter(|(nama, _)| nama == &peran) {
            // Baris satu peran berurutan, jadi cukup baris terakhir yang diperiksa.
            Some((_, daftar)) => daftar.extend(izin),
            None => per_peran.push((peran, izin.into_iter().collect())),
        }
    }

    Ok(per_peran)
}
