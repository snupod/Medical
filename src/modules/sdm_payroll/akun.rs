//! Akun pengguna pegawai: dibuat otomatis bersama baris pegawainya, disinkronkan saat diubah, dan
//! dihapus bersama pegawainya (perilaku aplikasi lama). Sandi awalnya tanggal lahir.

use jiff::civil::Date;
use laravel::db;
use laravel::model::create;
use laravel::validation::invalid;

use crate::modules::akses::User;

/// Domain surel akun pegawai, sama dengan aplikasi lama.
const DOMAIN_AKUN: &str = "@dolphinhealthtech.co.id";

/// Nama pengguna dan surel dari nama pegawai: spasi menjadi garis bawah, huruf kecil.
pub fn identitas(nama: &str) -> String {
    nama.to_lowercase().replace(' ', "_")
}

/// Sandi awal akun: tanggal lahir pegawai dalam `YYYYMMDD`.
pub fn sandi(tanggal_lahir: Date) -> String {
    tanggal_lahir.strftime("%Y%m%d").to_string()
}

/// Buat akun untuk pegawai baru; nama yang sudah dipakai akun lain ditolak pada field `nama`
/// (lama: 500 dengan akun yatim).
pub async fn buat(nama: &str, tanggal_lahir: Date) -> laravel::Result<User> {
    let identitas = identitas(nama);
    let hasil = create!(User {
        name: nama.to_owned(),
        username: identitas.clone(),
        email: format!("{identitas}{DOMAIN_AKUN}"),
        password: sandi(tanggal_lahir),
    })
    .await;

    match hasil {
        Ok(pengguna) => Ok(pengguna),
        Err(galat) if db::is_unique_violation(&galat) => {
            invalid!(nama => "Akun untuk nama pegawai ini sudah ada.")
        }
        Err(galat) => Err(galat),
    }
}

/// Sinkronkan akun pegawai yang sudah ada: akun yang tertaut diperbarui, bila belum ada dicari
/// menurut nama pengguna/surel, bila tetap tidak ada dibuat. Sandi tidak diatur ulang (lama:
/// kembali menjadi tanggal lahir setiap kali data diubah).
pub async fn sinkronkan(user_id: Option<i64>, nama: &str, tanggal_lahir: Option<Date>) -> laravel::Result<i64> {
    let identitas = identitas(nama);
    let surel = format!("{identitas}{DOMAIN_AKUN}");

    let pengguna = match user_id {
        Some(id) => User::find(id).await?,
        None => None,
    };
    let pengguna = match pengguna {
        Some(pengguna) => Some(pengguna),
        None => {
            User::query()
                .filter(db::any([User::username.eq(&identitas), User::email.eq(&surel)]))
                .first()
                .await?
        }
    };

    match pengguna {
        Some(mut pengguna) => {
            pengguna.update().name(nama).username(&identitas).email(&surel).await?;
            Ok(pengguna.id)
        }
        None => {
            let lahir =
                tanggal_lahir.ok_or_else(|| laravel::Error::msg("tanggal lahir pegawai hilang untuk membuat akun"))?;
            Ok(buat(nama, lahir).await?.id)
        }
    }
}

/// Hapus akun pegawai yang dihapus; pegawai tanpa akun tetap terhapus.
pub async fn hapus(user_id: Option<i64>) -> laravel::Result<()> {
    if let Some(id) = user_id
        && let Some(pengguna) = User::find(id).await?
    {
        pengguna.delete().await?;
    }
    Ok(())
}
