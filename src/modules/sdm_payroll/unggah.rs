//! Unggahan modul `sdm_payroll`: foto pegawai, foto dokter, dan dokumen ijazah/sertifikat.
//! Semuanya ke disk `public` seperti aplikasi lama (`store('public/staff')` dan seterusnya),
//! sehingga disajikan langsung di `/storage/staff/..`, `/storage/dokter/ijazah/..`, dan seterusnya.

use laravel::http::UploadedFile;
use laravel::str::Ulid;

/// Foto staff dan perawat ke `staff/` atau `perawat/`.
pub async fn pegawai(subjalur: &str, berkas: &UploadedFile) -> laravel::Result<String> {
    simpan(subjalur, "pegawai", berkas).await
}

/// Foto dokter ke `dokter/`; kolomnya tidak pernah tersimpan di aplikasi lama (lihat temuan),
/// berkasnya tetap disimpan agar unggahan tidak hilang.
pub async fn foto_dokter(berkas: &UploadedFile) -> laravel::Result<String> {
    simpan("dokter", "dokter", berkas).await
}

/// Ijazah dan sertifikat ke `dokter/ijazah/`, `dokter/sertifikat/`, dan padanannya untuk perawat.
pub async fn dokumen(subjalur: &str, berkas: &UploadedFile) -> laravel::Result<String> {
    simpan(subjalur, "dokumen", berkas).await
}

/// Simpan satu berkas ke disk `public` di bawah subjalurnya; kembalikan nama berkasnya. Berkasnya
/// sudah tervalidasi di masukan, jadi ekstensi yang tidak dikenal hanya bisa terjadi pada berkas
/// tanpa nama.
async fn simpan(subjalur: &str, awalan: &str, berkas: &UploadedFile) -> laravel::Result<String> {
    use laravel::storage;

    let Some(ekstensi) = berkas.extension() else {
        return Err(laravel::Error::msg("Tipe berkas tidak dikenal."));
    };
    let nama = format!("{awalan}-{}.{ekstensi}", Ulid::new());
    storage::disk("public")?
        .put(&format!("{subjalur}/{nama}"), berkas.bytes().await?)
        .await?;

    Ok(nama)
}
