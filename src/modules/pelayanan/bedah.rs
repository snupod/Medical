//! Aksi operasi bedah (perilaku `Operasi_Controller` + `LayananOperasi`): status ditegakkan
//! (dijadwalkan → dalam_proses → selesai/batal), durasi dihitung server, implan wajib nomor
//! serinya, dan laporan operasi wajib saat selesai. Sumber data RL 4a.

use laravel::model::{create, update};
use serde_json::{Value, json};

use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::akses::User;
use crate::modules::pendaftaran::Pendaftaran;

use super::domain;
use super::models::Operasi;

fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}

/// Masukan penjadwalan operasi; sama dengan validasi `store` lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanJadwal {
    #[validate(required, exists(Pendaftaran::id))]
    pub pendaftaran_id: i64,
    pub operator: Option<i64>,
    pub asisten_operator: Option<i64>,
    pub operator_anastesi: Option<i64>,
    #[validate(max_length(50))]
    pub jenis_operasi: Option<String>,
    #[validate(one_of("elective", "emergency", "cito"))]
    pub golongan_operasi: Option<String>,
    #[validate(required, max_length(200))]
    pub nama_operasi: String,
    #[validate(required)]
    pub tanggal_mulai: String,
    #[validate(max_length(5000))]
    pub laporan_operasi: Option<String>,
    pub menggunakan_implan: Option<bool>,
    #[validate(max_length(100))]
    pub jenis_implan: Option<String>,
    #[validate(max_length(191))]
    pub nama_implan: Option<String>,
    #[validate(max_length(100))]
    pub no_seri_implan: Option<String>,
}

/// Masukan penyelesaian operasi.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanSelesai {
    #[validate(required)]
    pub waktu_selesai: String,
    #[validate(required, max_length(5000))]
    pub laporan_operasi: String,
}

/// Masukan pembatalan operasi.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanBatal {
    #[validate(required, max_length(1000))]
    pub alasan: String,
}

/// Jadwalkan operasi baru atas satu kunjungan; pasiennya diambil dari kunjungannya.
pub async fn jadwalkan(pengguna: &User, masukan: MasukanJadwal) -> laravel::Result<Operasi> {
    let kunjungan = Pendaftaran::find_or_fail(masukan.pendaftaran_id)
        .await
        .map_err(dari_galat_framework)?;
    let mulai = ke_waktu(&masukan.tanggal_mulai)?;

    Ok(create!(Operasi {
        pendaftaran_id: kunjungan.id,
        pasien_id: kunjungan.pasien_id,
        operator: masukan.operator,
        asisten_operator: masukan.asisten_operator,
        operator_anastesi: masukan.operator_anastesi,
        jenis_operasi: masukan.jenis_operasi.clone(),
        golongan_operasi: masukan.golongan_operasi.clone(),
        nama_operasi: masukan.nama_operasi.clone(),
        tanggal_mulai: mulai,
        laporan_operasi: masukan.laporan_operasi.clone(),
        menggunakan_implan: masukan.menggunakan_implan.unwrap_or(false),
        jenis_implan: masukan.jenis_implan.clone(),
        nama_implan: masukan.nama_implan.clone(),
        no_seri_implan: masukan.no_seri_implan.clone(),
        dibuat_oleh: Some(pengguna.id),
        status: domain::STATUS_OPERASI[0].to_owned(),
    })
    .await
    .map_err(dari_galat_framework)?)
}

/// Mulai operasi dari status dijadwalkan.
pub async fn mulai(operasi: Operasi) -> laravel::Result<Operasi> {
    if !domain::operasi_boleh_ke(&operasi.status, "dalam_proses") {
        return Err(galat(format!(
            "Operasi berstatus '{}' tidak dapat dimulai.",
            operasi.status
        )));
    }

    let mut operasi = operasi;
    update!(operasi {
        status: "dalam_proses".to_owned()
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(operasi)
}

/// Selesaikan operasi: waktu selesai tidak boleh lebih awal dari mulai, durasi dihitung
/// server, implan wajib lengkap, dan laporan wajib terisi.
pub async fn selesaikan(operasi: Operasi, masukan: MasukanSelesai) -> laravel::Result<Operasi> {
    if !domain::operasi_boleh_ke(&operasi.status, "selesai") {
        return Err(galat(format!(
            "Operasi berstatus '{}' tidak dapat diselesaikan.",
            operasi.status
        )));
    }
    let selesai = ke_waktu(&masukan.waktu_selesai)?;
    if selesai < operasi.tanggal_mulai {
        return Err(galat("Waktu selesai tidak boleh lebih awal dari waktu mulai."));
    }
    domain::operasi_selesai_sah(
        operasi.menggunakan_implan,
        operasi.jenis_implan.as_deref(),
        operasi.nama_implan.as_deref(),
        operasi.no_seri_implan.as_deref(),
        Some(&masukan.laporan_operasi),
    )
    .map_err(galat)?;
    let durasi = (selesai.as_second() - operasi.tanggal_mulai.as_second()) / 60;

    let mut operasi = operasi;
    update!(operasi {
        status: "selesai".to_owned(),
        tanggal_selesai: Some(selesai),
        durasi_menit: Some(durasi),
        laporan_operasi: Some(masukan.laporan_operasi.clone()),
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(operasi)
}

/// Batalkan operasi yang belum dimulai, wajib berserta alasannya.
pub async fn batalkan(operasi: Operasi, masukan: MasukanBatal) -> laravel::Result<Operasi> {
    if !domain::operasi_boleh_ke(&operasi.status, "batal") {
        return Err(galat(format!(
            "Operasi berstatus '{}' tidak dapat dibatalkan.",
            operasi.status
        )));
    }
    if masukan.alasan.trim().is_empty() {
        return Err(galat("Pembatalan operasi wajib disertai alasan."));
    }

    let mut operasi = operasi;
    update!(operasi {
        status: "batal".to_owned(),
        alasan_pembatalan: Some(masukan.alasan.clone()),
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(operasi)
}

/// Daftar operasi terbaru lebih dahulu untuk halaman operasi.
pub async fn daftar() -> laravel::Result<Vec<Operasi>> {
    Ok(Operasi::query()
        .order_by(Operasi::tanggal_mulai.desc())
        .order_by(Operasi::id.desc())
        .limit(50)
        .get()
        .await?)
}

/// Baris RL 4a: operasi selesai dalam rentang tanggal, kembalikan per operasi.
pub async fn rl4_operasi(dari: &str, sampai: &str) -> laravel::Result<Value> {
    let awal = ke_waktu(&format!("{dari} 00:00:00"))?;
    let akhir = ke_waktu(&format!("{sampai} 23:59:59"))?;
    let baris: Vec<Operasi> = Operasi::query()
        .filter(Operasi::status.eq("selesai") & Operasi::tanggal_mulai.ge(awal) & Operasi::tanggal_mulai.le(akhir))
        .order_by(Operasi::tanggal_mulai)
        .get()
        .await?;

    Ok(json!(
        baris
            .iter()
            .map(|b| {
                json!({
                    "nama_operasi": b.nama_operasi,
                    "jenis_operasi": b.jenis_operasi,
                    "golongan_operasi": b.golongan_operasi,
                    "tanggal_mulai": b.tanggal_mulai.to_string(),
                    "tanggal_selesai": b.tanggal_selesai.map(|t| t.to_string()),
                    "durasi_menit": b.durasi_menit,
                    "menggunakan_implan": b.menggunakan_implan,
                })
            })
            .collect::<Vec<_>>()
    ))
}

/// Baca `YYYY-MM-DD HH:MM:SS` atau `YYYY-MM-DD` menjadi waktu zona aplikasi.
fn ke_waktu(teks: &str) -> laravel::Result<laravel::time::Timestamp> {
    domain::waktu_dari(teks).map_err(laravel::Error::msg)
}
