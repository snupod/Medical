//! Pembantu lintas aksi modul `gudang`: pengaturan web klinik milik modul `pengaturan`
//! dibaca lewat API publiknya, nama pengguna untuk stempel `user_input`, dan penerjemahan
//! pelanggaran aturan domain menjadi galat framework.

use crate::modules::pengaturan::WebSetting;

use super::domain::Pelanggaran;

/// Kegagalan aturan bisnis menjadi galat framework (422, pesan ke pengguna), seperti
/// `back()->withErrors` aplikasi lama.
pub fn ke_galat_aturan(pesan: impl Into<String>) -> laravel::Error {
    laravel::abort_with(422, pesan.into())
}

/// Galat dari [`Pelanggaran`] domain.
pub fn ke_galat(pelanggaran: Pelanggaran) -> laravel::Error {
    ke_galat_aturan(pelanggaran.pesan)
}

/// Pengaturan web klinik; `None` bila barisnya belum ada (instalasi belum disiapkan).
pub async fn pengaturan_web() -> laravel::Result<Option<WebSetting>> {
    WebSetting::query().first().await
}

/// Gudang utama aktif pada instalasi ini?
pub async fn gudang_utama_aktif() -> laravel::Result<bool> {
    Ok(pengaturan_web()
        .await?
        .map(|p| p.is_gudangutama_active)
        .unwrap_or(false))
}

/// Kode klinik pada pengaturan web.
pub async fn kode_klinik() -> laravel::Result<String> {
    Ok(pengaturan_web().await?.and_then(|p| p.kode_klinik).unwrap_or_default())
}

/// Nama klinik pada pengaturan web.
pub async fn nama_klinik() -> laravel::Result<String> {
    Ok(pengaturan_web().await?.and_then(|p| p.nama).unwrap_or_default())
}

/// Nama pengguna untuk stempel `user_input` (nama akun, seperti `Auth::user()->name`).
pub async fn nama_pengguna(pengguna_id: i64) -> String {
    crate::modules::akses::User::find(pengguna_id)
        .await
        .ok()
        .flatten()
        .map(|u| u.name)
        .unwrap_or_default()
}

/// Tanggal kalender hari ini di zona aplikasi, mengikuti jam framework.
pub fn hari_ini() -> jiff::civil::Date {
    crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang()).expect("zona waktu aplikasi sah")
}

/// Teks `YYYYMMDD` untuk membentuk nomor dokumen harian.
pub fn tanggal_nomor() -> String {
    hari_ini().strftime("%Y%m%d").to_string()
}

/// Teks `YYYYMMDDHHMMSS` untuk kode penyesuaian yang unik per detik.
pub fn waktu_nomor() -> String {
    let saat = crate::adaptor::waktu::sekarang()
        .in_tz(crate::kernel::waktu::ZONA_WAKTU)
        .expect("zona waktu aplikasi sah");

    saat.strftime("%Y%m%d%H%M%S").to_string()
}
