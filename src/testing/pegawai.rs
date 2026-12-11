//! Pembantu test: akun pegawai yang membawa peran tertentu.

use laravel::db::{self, values};
use laravel::model::create;

use crate::modules::akses::{Posker, Role, User};

/// Akun pegawai yang membawa peran tertentu; perannya harus sudah terpasang oleh seeder peran.
/// Mengembalikan id penggunanya.
pub async fn pegawai_dengan_peran(nama_peran: &str, email: &str) -> laravel::Result<i64> {
    Ok(buat_pegawai(nama_peran, email).await?.0)
}

/// Id baris `staff` milik akun pegawai yang baru dibuat lewat [`pegawai_dengan_peran`];
/// dipakai bila formulir mengirim id pegawai (bukan id pengguna).
pub async fn id_staff_dengan_peran(nama_peran: &str, email: &str) -> laravel::Result<i64> {
    Ok(buat_pegawai(nama_peran, email).await?.1)
}

/// Buat akun pegawai; kembalikan `(id pengguna, id staff)`.
async fn buat_pegawai(nama_peran: &str, email: &str) -> laravel::Result<(i64, i64)> {
    let peran = Role::query()
        .filter(Role::name.eq(nama_peran))
        .first()
        .await?
        .unwrap_or_else(|| panic!("peran {nama_peran} belum terpasang; jalankan seeder peran"));

    let posker = create!(Posker {
        nama: format!("Posisi {nama_peran}")
    })
    .await?;
    db::table("posker_role")
        .insert(values! { posker_id: posker.id, role_id: peran.id })
        .await?;

    let pengguna = create!(User {
        name: format!("Pegawai {nama_peran}"),
        email: email.to_owned(),
        password: "rahasia-benar",
    })
    .await?;

    let staff_id: i64 = db::table("staff")
        .insert_get_id(
            values! {
                nama: format!("Pegawai {nama_peran}"),
                nik: format!("{:016}", pengguna.id),
                npwp: "00.000.000.0-000.000",
                tgl_masuk: "2026-01-01",
                kewarganegaraan: "WNI",
                user_id: pengguna.id,
                status_pegawaian: posker.id,
            },
            "id",
        )
        .await?;

    Ok((pengguna.id, staff_id))
}
