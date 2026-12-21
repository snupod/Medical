//! Akun demo: satu pengguna admin supaya demo yang baru dipulihkan langsung bisa dipakai masuk.

use laravel::db::{self, values};
use laravel::model::create;

use crate::modules::akses::{Posker, Role, User, peran};
use crate::modules::pengaturan::fasilitas;

/// Email akun demo.
pub const EMAIL: &str = "demo@medical.test";

/// Sandi akun demo.
pub const SANDI: &str = "demo-medical";

/// Pastikan data dasar, posisi kerja ber-peran admin, akun demo, dan penempatan pegawainya ada.
/// Aman dijalankan berulang.
pub async fn siapkan() -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    let admin = Role::query()
        .filter(Role::name.eq("Admin"))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("peran Admin tidak ditemukan setelah seeder peran"))?;

    let posker = posisi_demo().await?;
    hubungkan(posker.id, admin.id).await?;

    let pengguna = akun_demo().await?;
    tempatkan(pengguna.id, posker.id).await
}

/// Posisi kerja `Demo`, dibuat sekali.
async fn posisi_demo() -> laravel::Result<Posker> {
    if let Some(posker) = Posker::query().filter(Posker::nama.eq("Demo")).first().await? {
        return Ok(posker);
    }

    create!(Posker { nama: "Demo" }).await
}

/// Akun demo, dibuat sekali dengan sandi dari [`SANDI`].
async fn akun_demo() -> laravel::Result<User> {
    if let Some(pengguna) = User::query().filter(User::email.eq(EMAIL)).first().await? {
        return Ok(pengguna);
    }

    create!(User {
        name: "Admin Demo",
        email: EMAIL,
        password: SANDI,
    })
    .await
}

/// Beri peran ke posisi kerja bila belum terhubung.
async fn hubungkan(posker_id: i64, role_id: i64) -> laravel::Result<()> {
    let jumlah: i64 =
        db::query!("SELECT COUNT(*) AS jumlah FROM posker_role WHERE posker_id = {posker_id} AND role_id = {role_id}")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);

    if jumlah == 0 {
        db::table("posker_role")
            .insert(values! { posker_id: posker_id, role_id: role_id })
            .await?;
    }

    Ok(())
}

/// Tempatkan akun pada posisi kerja lewat baris `staff` bila belum ada.
async fn tempatkan(user_id: i64, posker_id: i64) -> laravel::Result<()> {
    let ada: Option<i64> = db::query!("SELECT id FROM staff WHERE user_id = {user_id} LIMIT 1")
        .scalar::<i64>()
        .await?;

    if ada.is_some() {
        return Ok(());
    }

    db::table("staff")
        .insert(values! {
            nama: "Admin Demo",
            nik: format!("{user_id:016}"),
            npwp: "00.000.000.0-000.000",
            tgl_masuk: "2026-01-01",
            kewarganegaraan: "WNI",
            user_id: user_id,
            status_pegawaian: posker_id,
        })
        .await?;

    Ok(())
}
