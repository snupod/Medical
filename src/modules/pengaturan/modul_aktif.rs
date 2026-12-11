//! Modul yang aktif pada fasilitas aktif: fungsi baca untuk kode di luar modul ini dan penyedia
//! kontrak [`PenyediaModul`] untuk modul lain.

use async_trait::async_trait;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::Galat;
use crate::kernel::kontrak::PenyediaModul;

use super::{Modul, ModulKlinik, SettingFasilitas};

/// Fasilitas aktif beserta modul yang terpasang aktif padanya, atau `None` bila belum ada
/// fasilitas. Modul diambil dalam satu kueri bersama fasilitasnya, berurutan menurut `urutan`.
/// Bila ada beberapa fasilitas, yang paling akhir ditetapkan aktif yang dipakai.
pub async fn fasilitas_aktif() -> laravel::Result<Option<SettingFasilitas>> {
    SettingFasilitas::query()
        .order_by(SettingFasilitas::aktif.desc())
        .order_by(SettingFasilitas::id)
        .with(SettingFasilitas::modul_aktif.query(|modul| modul.order_by(Modul::urutan)))
        .first()
        .await
}

/// Kode modul yang aktif pada fasilitas aktif; kosong bila belum ada fasilitas sama sekali.
pub async fn kode_modul_aktif() -> laravel::Result<Vec<&'static str>> {
    Ok(fasilitas_aktif()
        .await?
        .map_or_else(Vec::new, |fasilitas| kode_modul_pada(&fasilitas)))
}

/// Kode modul aktif pada `fasilitas` yang sudah dimuat, berurutan menurut `urutan` modul: yang
/// terpasang padanya, atau daftar bawaan menurut jenisnya bila belum ada modul terpasang.
pub fn kode_modul_pada(fasilitas: &SettingFasilitas) -> Vec<&'static str> {
    let terpasang: Vec<&'static str> = fasilitas.modul_aktif.iter().map(|modul| modul.kode.kode()).collect();

    if terpasang.is_empty() {
        ModulKlinik::aktif_terurut(fasilitas.jenis)
    } else {
        terpasang
    }
}

/// Penyedia [`PenyediaModul`]: modul aktif dibaca dari fasilitas, bukan dari konfigurasi.
struct PenyediaModulAktif;

#[async_trait]
impl PenyediaModul for PenyediaModulAktif {
    async fn modul_aktif(&self) -> Result<Vec<String>, Galat> {
        kode_modul_aktif()
            .await
            .map(|kode| kode.into_iter().map(str::to_owned).collect())
            .map_err(dari_galat_framework)
    }
}

/// Daftarkan penyedia modul aktif ke container di bawah kontraknya.
#[singleton(as = dyn PenyediaModul)]
async fn penyedia_modul() -> laravel::Result<PenyediaModulAktif> {
    Ok(PenyediaModulAktif)
}
