//! Penyedia pengguna: mencari akun untuk login menurut email atau username, seperti aplikasi
//! lama (field `login` dipilih menurut bentuknya). Pencarian bawaan hanya menerima satu kolom.

use laravel::auth::UserProvider;
use laravel::container::singleton;
use laravel::hash::PasswordHash;

use super::User;

/// Penyedia pengguna yang mencari menurut `email` bila `login` berbentuk email, selain itu
/// menurut `username`.
///
/// Perubahan sandi, token "ingat saya", dan verifikasi email ditulis langsung dengan kueri
/// model, setara dengan pekerjaan `model::Users` (menyimpan sandi lewat `update!` sehingga
/// hook dan `updated_at` ikut berjalan; token hanya kolomnya, tanpa event).
#[derive(Debug, Default)]
#[singleton]
pub struct PenggunaLogin;

impl UserProvider for PenggunaLogin {
    type User = User;

    async fn find(&self, id: &i64) -> laravel::Result<Option<User>> {
        User::query().find(*id).await
    }

    async fn find_for_login(&self, login: &str) -> laravel::Result<Option<User>> {
        if login.contains('@') {
            User::query().filter(User::email.eq(login)).first().await
        } else {
            User::query().filter(User::username.eq(login)).first().await
        }
    }

    async fn update_password(&self, user: &User, password: &PasswordHash) -> laravel::Result<()> {
        let mut user = user.clone();

        user.update_values(laravel::db::values! { password: password.clone() })
            .await?;
        Ok(())
    }

    async fn update_remember_token(&self, user: &User, token: &str) -> laravel::Result<()> {
        laravel::db::table("users")
            .filter(laravel::db::col("id").eq(user.id))
            .update(laravel::db::values! { remember_token: token })
            .await?;
        Ok(())
    }

    async fn mark_email_as_verified(&self, user: &User) -> laravel::Result<()> {
        laravel::db::table("users")
            .filter(laravel::db::col("id").eq(user.id))
            .update(laravel::db::values! { email_verified_at: laravel::now().timestamp() })
            .await?;
        Ok(())
    }
}
