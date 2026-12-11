use std::any::Any;
use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use async_trait::async_trait;

use crate::kernel::galat::{Galat, JenisGalat};

/// Nilai balik bagian kritis, dibungkus supaya sifatnya tetap bisa dipakai sebagai objek.
pub type Bungkus = Box<dyn Any + Send>;

/// Bagian yang dijalankan di dalam kunci. Ia memiliki datanya sendiri, karena bisa saja menunggu
/// proses lain selesai lebih dulu.
pub type BagianKritis = Pin<Box<dyn Future<Output = Result<Bungkus, Galat>> + Send + 'static>>;

/// Kunci atomik: bagian kritis dengan nama yang sama tidak pernah berjalan bersamaan, betapapun
/// banyak proses server yang menangani permintaan. Dipakai untuk nomor berurutan seperti nomor rekam
/// medis (`terbesar + 1`), yang tanpa kunci bisa menghasilkan nomor ganda. Disediakan adaptor framework.
#[async_trait]
pub trait KunciAtomik: Send + Sync {
    /// Jalankan `bagian` sambil memegang kunci `nama`, paling lama `lama`. Bila proses lain sedang
    /// memegangnya, tunggu sampai `tunggu`; lewat dari itu gagal [`JenisGalat::KunciSibuk`].
    async fn pakai(&self, nama: &str, lama: Duration, tunggu: Duration, bagian: BagianKritis)
    -> Result<Bungkus, Galat>;
}

/// Bentuk [`KunciAtomik::pakai`] yang mengetik nilai baliknya: jalankan `bagian` di dalam kunci `nama`.
pub async fn dengan_kunci<T, F>(
    kunci: &dyn KunciAtomik,
    nama: &str,
    lama: Duration,
    tunggu: Duration,
    bagian: F,
) -> Result<T, Galat>
where
    T: Send + 'static,
    F: Future<Output = Result<T, Galat>> + Send + 'static,
{
    let bungkus = kunci
        .pakai(
            nama,
            lama,
            tunggu,
            Box::pin(async move { bagian.await.map(|nilai| Box::new(nilai) as Bungkus) }),
        )
        .await?;

    bungkus
        .downcast::<T>()
        .map(|nilai| *nilai)
        .map_err(|_| Galat::baru(JenisGalat::Sistem, "hasil bagian kritis tidak sesuai tipenya."))
}
