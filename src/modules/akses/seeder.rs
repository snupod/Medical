//! Seeder modul akses: izin dan peran menurut matriks [`peran_izin`].
//!
//! Daftar modul aktif tidak dibaca langsung dari tabel `pengaturan`, melainkan diterima lewat
//! kontrak [`PenyediaModul`], supaya batas antarmodul tetap terjaga.

use std::collections::BTreeMap;

use laravel::db::{self, col, seeder, values};
use laravel::model::row;

use crate::adaptor::galat::ke_galat_framework;
use crate::kernel::kontrak::PenyediaModul;
use crate::kernel::peran_izin;
use crate::kernel::peran_izin::Peran;

use super::{Permission, Role};

/// Guard peran dan izin. Aplikasi hanya punya satu guard.
pub const GUARD: &str = "web";

/// Muat seluruh izin, lalu peran yang berlaku pada fasilitas ini beserta izinnya. Aman
/// dijalankan ulang: izin tiap peran diselaraskan dengan matriks, sehingga izin yang sudah
/// dihapus dari matriks juga lepas dari perannya.
#[seeder]
pub async fn peran() -> laravel::Result<()> {
    let penyedia = laravel::resolve::<dyn PenyediaModul>().await?;
    let modul_aktif = penyedia.modul_aktif().await.map_err(ke_galat_framework)?;
    let kode_modul: Vec<&str> = modul_aktif.iter().map(String::as_str).collect();

    let id_izin = simpan_izin().await?;

    simpan_peran(&kode_modul, &id_izin).await
}

/// Sisipkan seluruh izin sekaligus, lalu kembalikan id tiap izin menurut namanya.
async fn simpan_izin() -> laravel::Result<BTreeMap<String, i64>> {
    Permission::upsert(
        peran_izin::semua_izin().into_iter().map(|name| {
            row!(Permission {
                name: name,
                guard_name: GUARD.to_owned()
            })
        }),
        [Permission::name, Permission::guard_name],
        [Permission::guard_name],
    )
    .await?;

    Ok(Permission::all()
        .await?
        .into_iter()
        .map(|izin| (izin.name, izin.id))
        .collect())
}

/// Sisipkan peran yang berlaku sekaligus, lalu selaraskan pasangan peran–izin dengan matriks
/// dalam satu kueri hapus dan satu kueri sisip. Peran lain tidak disentuh.
async fn simpan_peran(modul_aktif: &[&str], id_izin: &BTreeMap<String, i64>) -> laravel::Result<()> {
    let peran: Vec<&Peran> = peran_izin::daftar_peran(modul_aktif).collect();

    Role::upsert(
        peran.iter().map(|peran| {
            row!(Role {
                name: peran.nama.to_owned(),
                guard_name: GUARD.to_owned()
            })
        }),
        [Role::name, Role::guard_name],
        [Role::guard_name],
    )
    .await?;

    let id_semua: BTreeMap<String, i64> = Role::all()
        .await?
        .into_iter()
        .map(|role| (role.name, role.id))
        .collect();
    let id_peran: Vec<i64> = peran.iter().map(|peran| id_semua[peran.nama]).collect();

    let pasangan: Vec<_> = peran
        .iter()
        .zip(&id_peran)
        .flat_map(|(peran, role_id)| {
            peran_izin::izin_untuk_peran(peran)
                .into_iter()
                .map(move |izin| values! { role_id: *role_id, permission_id: id_izin[izin.as_str()] })
        })
        .collect();

    db::table("role_has_permissions")
        .filter(col("role_id").is_in(id_peran))
        .delete()
        .await?;
    db::table("role_has_permissions").insert(pasangan).await?;

    Ok(())
}
