//! Imunisasi: jadwal IDAI dan riwayat pemberian vaksin (perilaku `LayananImunisasi`).

use jiff::civil::Date;
use laravel::model::create;
use serde_json::{Value, json};

use crate::kernel::galat::{Galat, JenisGalat};

use super::models::{ImunisasiJadwal, ImunisasiRiwayat};

/// Masukan riwayat imunisasi.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanRiwayat {
    #[validate(required)]
    pub pasien_id: i64,
    pub jadwal_id: Option<i64>,
    #[validate(required, max_length(40))]
    pub vaksin: String,
    #[validate(required, min_value(0))]
    pub dosis_ke: i32,
    #[validate(required)]
    pub tanggal: Date,
    pub usia_bulan: Option<i32>,
    #[validate(max_length(100))]
    pub merk: Option<String>,
    #[validate(max_length(50))]
    pub no_batch: Option<String>,
    #[validate(max_length(100))]
    pub tempat: Option<String>,
    #[validate(max_length(100))]
    pub petugas: Option<String>,
    pub petugas_id: Option<i64>,
    pub reaksi: Option<String>,
}

/// Masukan jadwal imunisasi.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanJadwal {
    #[validate(required, max_length(40))]
    pub vaksin: String,
    #[validate(required, min_value(0))]
    pub dosis_ke: i32,
    #[validate(required, min_value(0))]
    pub usia_bulan_min: i32,
    #[validate(max_length(40))]
    pub combo_grup: Option<String>,
    #[validate(max_length(255))]
    pub keterangan: Option<String>,
}

/// Halaman imunisasi: riwayat, jadwal, dan pilihan pegawai.
pub async fn halaman() -> laravel::Result<(Vec<Value>, Vec<Value>, Vec<Value>)> {
    let riwayat: Vec<ImunisasiRiwayat> = ImunisasiRiwayat::query()
        .order_by(ImunisasiRiwayat::id.desc())
        .limit(200)
        .get()
        .await?;
    let jadwal: Vec<ImunisasiJadwal> = ImunisasiJadwal::query()
        .order_by(ImunisasiJadwal::usia_bulan_min)
        .order_by(ImunisasiJadwal::vaksin)
        .order_by(ImunisasiJadwal::dosis_ke)
        .get()
        .await?;
    Ok((
        riwayat_json(&riwayat).await?,
        jadwal_json(&jadwal),
        petugas_json().await?,
    ))
}

/// Catat riwayat pemberian; dosis ganda ditolak dan snapshot petugas mengikuti master pegawai.
pub async fn catat_riwayat(masukan: &MasukanRiwayat) -> laravel::Result<()> {
    let ganda = ImunisasiRiwayat::query()
        .filter(
            ImunisasiRiwayat::pasien_id.eq(masukan.pasien_id)
                & ImunisasiRiwayat::vaksin.eq(&masukan.vaksin)
                & ImunisasiRiwayat::dosis_ke.eq(masukan.dosis_ke),
        )
        .exists()
        .await?;
    if ganda {
        return Err(galat("Dosis vaksin ini sudah tercatat untuk pasien tersebut."));
    }
    let pasien = crate::modules::pasien::Pasien::find(masukan.pasien_id).await?;
    let petugas = snapshot_petugas(masukan.petugas_id, &masukan.petugas).await?;
    create!(ImunisasiRiwayat {
        pasien_id: masukan.pasien_id,
        nama_pasien: pasien.as_ref().map(|p| p.nama.clone()),
        no_rm: pasien.as_ref().map(|p| p.no_rm.clone()),
        jadwal_id: masukan.jadwal_id,
        vaksin: masukan.vaksin.clone(),
        dosis_ke: masukan.dosis_ke,
        tanggal: masukan.tanggal,
        usia_bulan: masukan.usia_bulan,
        merk: masukan.merk.clone(),
        no_batch: masukan.no_batch.clone(),
        tempat: masukan.tempat.clone(),
        petugas: petugas.0,
        petugas_id: petugas.1,
        reaksi: masukan.reaksi.clone(),
    })
    .await?;
    Ok(())
}

/// Tambah baris jadwal; kombinasi vaksin dan dosisnya unik.
pub async fn tambah_jadwal(masukan: &MasukanJadwal) -> laravel::Result<()> {
    let bentrok = ImunisasiJadwal::query()
        .filter(ImunisasiJadwal::vaksin.eq(&masukan.vaksin) & ImunisasiJadwal::dosis_ke.eq(masukan.dosis_ke))
        .exists()
        .await?;
    if bentrok {
        return Err(galat("Jadwal vaksin dan dosis tersebut sudah ada."));
    }
    create!(ImunisasiJadwal {
        vaksin: masukan.vaksin.clone(),
        dosis_ke: masukan.dosis_ke,
        usia_bulan_min: masukan.usia_bulan_min,
        combo_grup: masukan.combo_grup.clone(),
        keterangan: masukan.keterangan.clone(),
    })
    .await?;
    Ok(())
}

async fn riwayat_json(riwayat: &[ImunisasiRiwayat]) -> laravel::Result<Vec<Value>> {
    let id: Vec<i64> = riwayat.iter().filter_map(|r| r.jadwal_id).collect();
    let jadwal = super::jadwal_vaksin(&id).await?;
    Ok(riwayat
        .iter()
        .map(|r| {
            json!({
                "id": r.id, "pasien_id": r.pasien_id, "nama_pasien": r.nama_pasien, "no_rm": r.no_rm,
                "jadwal_id": r.jadwal_id, "jadwal": r.jadwal_id.and_then(|id| jadwal.get(&id).cloned()),
                "vaksin": r.vaksin, "dosis_ke": r.dosis_ke, "tanggal": r.tanggal.to_string(),
                "usia_bulan": r.usia_bulan, "merk": r.merk, "no_batch": r.no_batch, "tempat": r.tempat,
                "petugas": r.petugas, "petugas_id": r.petugas_id, "reaksi": r.reaksi,
            })
        })
        .collect())
}

fn jadwal_json(jadwal: &[ImunisasiJadwal]) -> Vec<Value> {
    jadwal
        .iter()
        .map(|j| {
            json!({
                "id": j.id, "vaksin": j.vaksin, "dosis_ke": j.dosis_ke, "usia_bulan_min": j.usia_bulan_min,
                "combo_grup": j.combo_grup, "keterangan": j.keterangan,
            })
        })
        .collect()
}

/// Pilihan pegawai untuk petugas program.
async fn petugas_json() -> laravel::Result<Vec<Value>> {
    Ok(crate::modules::sdm_payroll::Staff::query()
        .order_by(crate::modules::sdm_payroll::Staff::nama)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|s| json!({ "id": s.id, "nama": s.nama }))
        .collect())
}

/// Petugas snapshot: mengikuti master pegawai bila id dipilih, selain itu teks form.
async fn snapshot_petugas(
    petugas_id: Option<i64>,
    teks: &Option<String>,
) -> laravel::Result<(Option<String>, Option<i64>)> {
    match petugas_id {
        Some(id) => {
            let pegawai = crate::modules::sdm_payroll::Staff::find(id)
                .await?
                .ok_or_else(|| laravel::Error::msg("Pegawai tidak ditemukan."))?;
            Ok((Some(pegawai.nama), Some(id)))
        }
        None => Ok((teks.clone(), None)),
    }
}

/// Galat bisnis imunisasi.
fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}
