//! Verifikasi resep: menjalankan gerbang keselamatan lalu menyimpan hasilnya.
//!
//! Titik saat aturan SIMGOS benar-benar ditegakkan (perilaku `VerifikatorResep` dan
//! `PencatatBypass` aplikasi lama).

use jiff::civil::Date;
use laravel::model::{create, update};
use serde_json::{Value, json};

use crate::adaptor::waktu::sekarang;
use crate::kernel::galat::{Galat, JenisGalat};

use super::domain::gerbang::{self, HasilGerbang};
use super::models::{AuditBypass, Resep, ResepItem};
use super::penyusun;

/// Masukan verifikasi; bentuknya sama dengan `VerifikasiResepRequest` lama.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    pub temuan_bypass: Option<Vec<usize>>,
    pub alasan_bypass: Option<String>,
}

/// Verifikasi resep dan tandai diverifikasi bila aman.
pub async fn verifikasi(
    resep_id: i64,
    petugas: i64,
    masukan: &Masukan,
    boleh_bypass: bool,
    tanggal_pulang: Option<Date>,
) -> laravel::Result<Value> {
    let resep = muat_resep_dapat_diverifikasi(resep_id).await?;
    let (bypass, alasan) = periksa_bypass(masukan, boleh_bypass)?;

    let konteks = penyusun::untuk_resep(&resep, tanggal_pulang).await?;
    let hasil = gerbang::pastikan_lolos(&konteks, &bypass, masukan.alasan_bypass.as_deref())?;

    let temuan = hasil.temuan.clone();
    let bypass = hasil
        .ringkasan_bypass()
        .iter()
        .copied()
        .map(penyusun::temuan_ke_json)
        .collect::<Vec<_>>();

    laravel::db::transaction(async move |_| {
        if hasil.ada_bypass() {
            catat_bypass(&hasil, &resep, petugas, alasan.trim()).await?;
        }
        let mut resep = resep;
        update!(resep {
            status: "diverifikasi".to_owned(),
            diverifikasi_oleh: Some(petugas),
            diverifikasi_pada: Some(sekarang()),
        })
        .await?;
        Ok(())
    })
    .await?;

    Ok(json!({
        "temuan": temuan.iter().map(penyusun::temuan_ke_json).collect::<Vec<_>>(),
        "bypass": bypass,
    }))
}

/// Catat seluruh temuan yang diputuskan dilewati, dalam transaksi pemanggil.
async fn catat_bypass(hasil: &HasilGerbang, resep: &Resep, petugas: i64, alasan: &str) -> laravel::Result<()> {
    if alasan.is_empty() {
        return Err(Galat::baru(
            JenisGalat::AturanBisnis,
            "Bypass aturan keselamatan wajib disertai alasan tertulis.",
        )
        .into());
    }
    let episode = penyusun::episode_ref(resep);
    let pada = sekarang();
    for indeks in &hasil.bypass {
        let temuan = hasil
            .temuan
            .get(*indeks)
            .ok_or_else(|| laravel::Error::msg("Indeks bypass tidak menunjuk temuan yang sedang diperiksa."))?;
        create!(AuditBypass {
            episode_ref: episode.clone(),
            kode_barang: temuan.nilai_konteks("kode_barang").unwrap_or("").to_owned(),
            nama_barang: temuan.nilai_konteks("nama").unwrap_or("").to_owned(),
            jenis_pelanggaran: temuan.jenis.nilai().to_owned(),
            rincian: penyusun::temuan_ke_json(temuan),
            alasan: alasan.to_owned(),
            disetujui_oleh: Some(petugas),
            disetujui_pada: Some(pada),
        })
        .await?;
    }
    Ok(())
}

/// Peringatan tingkat pertama, tanpa memblokir (perilaku `PeringatanResep`).
pub async fn peringatan(resep_id: i64, tanggal_pulang: Option<Date>) -> laravel::Result<Vec<Value>> {
    let resep = Resep::find(resep_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Resep tidak ditemukan."))?;
    let konteks = penyusun::untuk_resep(&resep, tanggal_pulang).await?;
    Ok(gerbang::peringatan(&konteks)
        .iter()
        .map(penyusun::temuan_ke_json)
        .collect())
}

/// Muat resep yang boleh diverifikasi: harus ada dan masih `draf`.
async fn muat_resep_dapat_diverifikasi(resep_id: i64) -> laravel::Result<Resep> {
    let resep = Resep::find(resep_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Resep tidak ditemukan."))?;
    if resep.status != "draf" {
        return Err(Galat::baru(
            JenisGalat::AturanBisnis,
            format!("Resep berstatus '{}' tidak dapat diproses lebih lanjut.", resep.status),
        )
        .into());
    }
    let ada_item = ResepItem::query()
        .filter(ResepItem::apotek_resep_id.eq(resep_id))
        .exists()
        .await?;
    if !ada_item {
        return Err(Galat::baru(JenisGalat::AturanBisnis, "Resep tanpa item tidak dapat diverifikasi.").into());
    }

    Ok(resep)
}

/// Periksa keabsahan daftar bypass: izin melewati aturan dan alasan minimal 10 karakter.
fn periksa_bypass(masukan: &Masukan, boleh_bypass: bool) -> laravel::Result<(Vec<usize>, String)> {
    let bypass = masukan.temuan_bypass.clone().unwrap_or_default();
    if !bypass.is_empty() && !boleh_bypass {
        return Err(Galat::baru(
            JenisGalat::TidakBerizin,
            "Anda tidak berwenang melewati aturan keselamatan obat.",
        )
        .into());
    }
    let alasan = masukan.alasan_bypass.clone().unwrap_or_default();
    if !bypass.is_empty() && alasan.trim().chars().count() < 10 {
        return Err(Galat::baru(
            JenisGalat::AturanBisnis,
            "Alasan bypass minimal 10 karakter agar dapat ditelaah.",
        )
        .into());
    }

    Ok((bypass, alasan))
}
