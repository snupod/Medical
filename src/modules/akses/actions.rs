//! Kasus pakai modul akses.

use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::db;
use laravel::validation::invalid;

use crate::adaptor::galat::ke_galat_framework;
use crate::kernel::izin::{self, IzinPengguna};
use crate::kernel::kontrak::PenyediaPosker;

use super::{Permission, User};

/// Izin pengguna `id` menurut rantai akun → posisi kerja → peran → izin, lalu diterapkan
/// override per akunnya (`user_permissions`). Dimuat sekali per permintaan: panggilan berikutnya
/// pada permintaan yang sama membaca hasil yang sama.
#[laravel::once]
pub async fn izin_pengguna(id: i64) -> laravel::Result<Arc<IzinPengguna>> {
    let penyedia = laravel::resolve::<dyn PenyediaPosker>().await?;
    let posker = penyedia.posker_pengguna(id).await.map_err(ke_galat_framework)?;

    let mut izin = match posker {
        Some(posker) => IzinPengguna::baru(izin_posker(posker).await?),
        None => IzinPengguna::default(),
    };
    for (nama, diizinkan) in override_pengguna(id).await? {
        if diizinkan != 0 {
            izin.beri(nama);
        } else {
            izin.cabut(&nama);
        }
    }

    Ok(Arc::new(izin))
}

/// Override izin pengguna: pasangan nama izin → 1 diberi, 0 ditolak.
async fn override_pengguna(id: i64) -> laravel::Result<Vec<(String, i64)>> {
    let baris: Vec<(String, i64)> = db::query!(
        "SELECT p.name AS izin, CAST(up.diizinkan AS SIGNED) AS diizinkan
         FROM user_permissions up
         JOIN permissions p ON p.id = up.permission_id
         WHERE up.user_id = {id}
         ORDER BY p.name"
    )
    .select_as()
    .await?;

    Ok(baris)
}

/// Seluruh nama izin yang ada, terurut.
pub async fn daftar_semua_izin() -> laravel::Result<Vec<String>> {
    Ok(Permission::query()
        .order_by(Permission::name)
        .get()
        .await?
        .into_iter()
        .map(|p| p.name)
        .collect())
}

/// Izin dasar pengguna dari rantai posker → peran, tanpa override akunnya.
pub async fn izin_dasar_pengguna(id: i64) -> laravel::Result<Vec<String>> {
    let penyedia = laravel::resolve::<dyn PenyediaPosker>().await?;
    let Some(posker) = penyedia.posker_pengguna(id).await.map_err(ke_galat_framework)? else {
        return Ok(Vec::new());
    };

    Ok(izin_posker(posker)
        .await?
        .into_iter()
        .flat_map(|(_, izin)| izin)
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect())
}

/// Simpan izin efektif pengguna sebagai override: hanya selisih terhadap izin dasar yang
/// ditulis — izin baru di luar dasar diberi, izin dasar yang tidak dipilih ditolak; sisanya lepas.
pub async fn simpan_override_izin(id: i64, efektif: &[String]) -> laravel::Result<()> {
    if User::find(id).await?.is_none() {
        invalid!(msg => "Akun pengguna tidak ditemukan.");
    }
    let peta: BTreeMap<String, i64> = Permission::all().await?.into_iter().map(|p| (p.name, p.id)).collect();
    for nama in efektif {
        if !peta.contains_key(nama) {
            invalid!(izin => format!("Izin {nama} tidak dikenal."));
        }
    }

    let daftar_dasar = izin_dasar_pengguna(id).await?;
    let dasar: std::collections::BTreeSet<&str> = daftar_dasar.iter().map(String::as_str).collect();
    let rows: Vec<_> = baris_override(id, efektif, &dasar, &peta);

    db::transaction(async move |_| {
        db::table("user_permissions")
            .filter(db::col("user_id").eq(id))
            .delete()
            .await?;
        if !rows.is_empty() {
            db::table("user_permissions").insert(rows).await?;
        }
        Ok(())
    })
    .await
}

/// Baris selisih izin efektif terhadap izin dasar.
fn baris_override(
    id: i64,
    efektif: &[String],
    dasar: &std::collections::BTreeSet<&str>,
    peta: &BTreeMap<String, i64>,
) -> Vec<laravel::db::Values> {
    let terpilih: std::collections::BTreeSet<&str> = efektif.iter().map(String::as_str).collect();
    let mut rows = Vec::new();
    for nama in &terpilih {
        if !dasar.contains(nama) {
            rows.push(db::values! { user_id: id, permission_id: peta[*nama], diizinkan: true });
        }
    }
    for nama in dasar {
        if !terpilih.contains(nama) {
            rows.push(db::values! { user_id: id, permission_id: peta[*nama], diizinkan: false });
        }
    }
    rows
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
