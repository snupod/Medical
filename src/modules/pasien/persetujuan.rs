//! Persetujuan umum pasien (tanda tangan): data untuk PDF yang dibuat frontend, arsip PDF-nya di
//! disk privat, dan penandaan bahwa pasien sudah menandatangani.

use base64::Engine;
use serde::Serialize;

use crate::kernel::pelaku::Pelaku;
use crate::modules::pengaturan::WebSetting;

use super::models::Pasien;

/// Data pasien dan klinik yang dibutuhkan frontend untuk membuat PDF persetujuan.
#[derive(Serialize)]
pub struct DataPersetujuan {
    pub pasien: PasienPersetujuan,
    pub klinik: Klinik,
}

/// Bagian pasien dari data persetujuan.
#[derive(Serialize)]
pub struct PasienPersetujuan {
    pub nama: String,
    pub no_rm: String,
    pub tanggal_lahir: Option<String>,
    pub alamat: Option<String>,
}

/// Bagian klinik dari data persetujuan; `logo_path` bernilai `default.png` bila belum ada logo.
#[derive(Serialize)]
pub struct Klinik {
    pub nama: String,
    pub alamat: String,
    pub logo_path: String,
    pub app_url: String,
}

/// Masukan pengambilan data PDF: `pasien_id` harus merujuk pasien yang ada.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanData {
    #[validate(required, exists(Pasien::id))]
    pub pasien_id: i64,
}

/// Masukan penyimpanan PDF: isi base64 (boleh dengan awalan `data:`) dan namanya.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPdf {
    #[validate(required, exists(Pasien::id))]
    pub pasien_id: i64,
    #[validate(required)]
    pub pdf_file: String,
    #[validate(required, max_length(255))]
    pub filename: String,
}

/// Awalan data URL yang dibuang sebelum isi base64 diterjemahkan.
const AWALAN_DATA_URL: &str = "data:application/pdf;base64,";

/// Data persetujuan pasien dan identitas klinik (satu baris pengaturan; bawaan bila belum diisi).
pub async fn data(pasien_id: i64) -> laravel::Result<DataPersetujuan> {
    let pasien = Pasien::find(pasien_id).await?.ok_or_else(|| laravel::abort(404))?;
    let pengaturan = WebSetting::query().order_by(WebSetting::id).first().await?;

    Ok(DataPersetujuan {
        pasien: PasienPersetujuan {
            nama: pasien.nama,
            no_rm: pasien.no_rm,
            tanggal_lahir: pasien.tanggal_lahir.map(|tanggal| tanggal.to_string()),
            alamat: pasien.alamat,
        },
        klinik: Klinik {
            nama: pengaturan
                .as_ref()
                .and_then(|p| p.nama.clone())
                .unwrap_or_else(|| "Klinik".to_owned()),
            alamat: pengaturan.as_ref().and_then(|p| p.alamat.clone()).unwrap_or_default(),
            logo_path: pengaturan
                .as_ref()
                .and_then(|p| p.profile_image.clone())
                .unwrap_or_else(|| "default.png".to_owned()),
            app_url: laravel::config::config().app.url.clone(),
        },
    })
}

/// Simpan PDF persetujuan di disk privat `local` bawah `consent_forms/` dan kembalikan jalurnya.
/// Bila berkasnya ditolak, kembalikan pesan untuk pengguna (lama: balasan 422 `success: false`).
/// Nama berkas disanitasi penuh (huruf, angka, tanda hubung, garis bawah) supaya tidak bisa
/// menulis keluar direktori; isinya harus base64 yang sah dan ekstensinya `pdf`.
pub async fn simpan_pdf(isi: &str, nama_berkas: &str) -> laravel::Result<std::result::Result<String, String>> {
    use laravel::storage;

    let ekstensi = std::path::Path::new(nama_berkas)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_lowercase();
    if ekstensi != "pdf" {
        return Ok(Err("Hanya file PDF yang diizinkan.".to_owned()));
    }

    let pangkal = std::path::Path::new(nama_berkas)
        .file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    let aman: String = pangkal
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let aman = aman.trim_matches('-').to_owned();
    if aman.is_empty() {
        return Ok(Err("Nama file tidak valid.".to_owned()));
    }

    let Ok(isi) = base64::engine::general_purpose::STANDARD.decode(tanpa_awalan(isi).trim()) else {
        return Ok(Err("File PDF tidak valid (bukan base64).".to_owned()));
    };

    let jalur = format!("consent_forms/{aman}-{}.pdf", laravel::str::uuid());
    storage::disk("local")?.put(&jalur, isi).await?;

    Ok(Ok(jalur))
}

/// Buang awalan data URL (`data:application/pdf;base64,`), tanpa membedakan huruf besar-kecil.
fn tanpa_awalan(isi: &str) -> &str {
    match isi.get(..AWALAN_DATA_URL.len()) {
        Some(awalan) if awalan.eq_ignore_ascii_case(AWALAN_DATA_URL) => &isi[AWALAN_DATA_URL.len()..],
        _ => isi,
    }
}

/// Tandai bahwa pasien sudah menandatangani persetujuan umum.
pub async fn tandai(pelaku: &Pelaku, pasien_id: i64) -> laravel::Result<()> {
    let mut pasien = Pasien::find(pasien_id).await?.ok_or_else(|| laravel::abort(404))?;

    pasien
        .update()
        .user_input(Some(pelaku.nama.clone()))
        .gen_const(true)
        .await?;

    Ok(())
}
