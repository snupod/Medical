//! Implementasi kontrak [`KunciAtomik`] di atas kunci atomik cache framework, yang berlaku lintas
//! proses pada penyimpanan `database` dan `redis`.

use std::time::Duration;

use async_trait::async_trait;
use laravel::cache::{self, LockTimeout};
use laravel::container::singleton;

use super::galat::{dari_galat_framework, ke_galat_framework};
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::kontrak::kunci::{BagianKritis, Bungkus, KunciAtomik};

struct KunciCache;

#[async_trait]
impl KunciAtomik for KunciCache {
    async fn pakai(
        &self,
        nama: &str,
        lama: Duration,
        tunggu: Duration,
        bagian: BagianKritis,
    ) -> Result<Bungkus, Galat> {
        cache::lock(nama, lama)
            .map_err(dari_galat_framework)?
            .block(tunggu)
            .get(move || async move { bagian.await.map_err(ke_galat_framework) })
            .await
            .map_err(|galat| {
                if galat.is::<LockTimeout>() {
                    Galat::baru(
                        JenisGalat::KunciSibuk,
                        "Proses lain sedang menyimpan data yang sama. Ulangi sesaat lagi.",
                    )
                } else {
                    // Pertahankan kategori HTTP galat bagian kritis (mis. konflik
                    // faktur ganda) alih-alih selalu menjadi galat sistem.
                    match galat.status().as_u16() {
                        409 => Galat::baru(JenisGalat::Konflik, galat.to_string()),
                        422 => Galat::baru(JenisGalat::AturanBisnis, galat.to_string()),
                        403 => Galat::baru(JenisGalat::TidakBerizin, galat.to_string()),
                        404 => Galat::baru(JenisGalat::TidakAda, galat.to_string()),
                        _ => dari_galat_framework(galat),
                    }
                }
            })
    }
}

/// Daftarkan kunci atomik ke container di bawah kontraknya.
#[singleton(as = dyn KunciAtomik)]
async fn kunci_atomik() -> laravel::Result<KunciCache> {
    Ok(KunciCache)
}
