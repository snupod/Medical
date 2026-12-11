//! Penyedia kontrak modul lain, dipasang di samping kodenyanya: `PenyediaStatusKunjungan`
//! untuk `pendaftaran` dan `PerekamRekonsiliasi` untuk `rawat_inap` (pola
//! `sdm_payroll/posker_pengguna.rs`). Pemakai mengambilnya lewat `laravel::resolve`, test
//! menggantinya lewat `app.swap_as`.

use std::collections::BTreeMap;

use async_trait::async_trait;
use laravel::container::singleton;
use serde_json::Value;

use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::Galat;
use crate::modules::pendaftaran::kontrak::{PenyediaStatusKunjungan, StatusKunjungan};
use crate::modules::rawat_inap::domain::TitikRekonsiliasi;
use crate::modules::rawat_inap::kontrak::{ObatRekonsiliasi, PerekamRekonsiliasi};

use super::models::StatusKunjungan as BarisStatus;
use super::rekonsiliasi;

/// Pembaca keadaan tahap kunjungan dari tabel `pelayanan_statuses` milik modul ini.
pub struct PenyediaTahap;

#[async_trait]
impl PenyediaStatusKunjungan for PenyediaTahap {
    async fn muat(&self, nomor_register: &[String]) -> Result<BTreeMap<String, StatusKunjungan>, Galat> {
        let baris: Vec<BarisStatus> = BarisStatus::query()
            .filter(BarisStatus::nomor_register.is_in(nomor_register))
            .get()
            .await
            .map_err(dari_galat_framework)?;

        Ok(baris
            .into_iter()
            .map(|b| {
                (
                    b.nomor_register.clone(),
                    StatusKunjungan {
                        status_daftar: b.status_daftar as i64,
                        status_perawat: b.status_perawat as i64,
                        status_dokter: b.status_dokter as i64,
                        status_bidan: b.status_bidan as i64,
                        waktu: b.updated_at,
                    },
                )
            })
            .collect())
    }
}

/// Daftarkan pembaca tahap kunjungan ke container di bawah kontraknya.
#[singleton(as = dyn PenyediaStatusKunjungan)]
async fn penyedia_status_kunjungan() -> laravel::Result<PenyediaTahap> {
    Ok(PenyediaTahap)
}

/// Perekam rekonsiliasi obat yang mengerjakan aksi [`rekonsiliasi`] modul ini.
pub struct PerekamTitik;

#[async_trait]
impl PerekamRekonsiliasi for PerekamTitik {
    async fn daftar(&self, pendaftaran_id: Option<i64>) -> Result<Value, Galat> {
        rekonsiliasi::daftar(pendaftaran_id).await.map_err(dari_galat_framework)
    }

    async fn catat(
        &self,
        pendaftaran_id: i64,
        titik: TitikRekonsiliasi,
        daftar: &[ObatRekonsiliasi],
        catatan: Option<&str>,
        petugas: i64,
    ) -> Result<(), Galat> {
        rekonsiliasi::catat(pendaftaran_id, titik, daftar, catatan, petugas)
            .await
            .map_err(dari_galat_framework)
    }
}

/// Daftarkan perekam rekonsiliasi ke container di bawah kontraknya.
#[singleton(as = dyn PerekamRekonsiliasi)]
async fn penyedia_rekonsiliasi() -> laravel::Result<PerekamTitik> {
    Ok(PerekamTitik)
}
