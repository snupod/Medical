//! Pembantu test modul `akses`.

use app::modules::akses::{Posker, Role, User};
use laravel::db::{self, values};
use laravel::model::create;

/// Posisi kerja pegawai staff dengan peran tertentu.
pub async fn pegawai_dengan_peran(nama_peran: &[&str]) -> laravel::Result<i64> {
    let posker = create!(Posker {
        nama: format!("Posisi {}", nama_peran.join("+"))
    })
    .await?;

    let nama: Vec<String> = nama_peran.iter().map(|nama| nama.to_string()).collect();
    db::table("posker_role")
        .insert(
            Role::query()
                .filter(Role::name.is_in(&nama))
                .get()
                .await?
                .iter()
                .map(|peran| values! { posker_id: posker.id, role_id: peran.id })
                .collect::<Vec<_>>(),
        )
        .await?;

    let pengguna = create!(User {
        name: "Pegawai Uji",
        email: format!("pegawai-uji-{}@example.com", posker.id),
        password: "rahasia-benar",
    })
    .await?;

    db::table("staff")
        .insert(values! {
            nama: "Pegawai Uji",
            nik: "0000000000000000",
            npwp: "00.000.000.0-000.000",
            tgl_masuk: "2026-01-01",
            kewarganegaraan: "WNI",
            user_id: pengguna.id,
            status_pegawaian: posker.id,
        })
        .await?;

    Ok(pengguna.id)
}
