//! Alat ukur untuk suite performa di `tests/performa/`. Suite itu dijalankan terpisah karena
//! latensi hanya sah diukur di mode release:
//!
//! ```shell
//! cargo test --release --test performa -- --ignored --nocapture
//! ```

use std::future::Future;
use std::ops::Range;
use std::time::{Duration, Instant};

use laravel::Result;

use super::hitung_query;

/// Berapa kali aksi dijalankan sebelum diukur, supaya koneksi dan tembolok sudah hangat.
const PEMANASAN: usize = 5;

/// Jumlah sampel tiap pengukuran.
const ITERASI: usize = 50;

/// Anggaran latensi menurut jenis proses.
#[derive(Clone, Copy)]
pub enum Anggaran {
    /// Membaca data: satu baris atau satu halaman daftar.
    Baca,
    /// Menyimpan data, termasuk di dalam transaksi.
    Tulis,
    /// Laporan dan ekspor.
    Laporan,
}

impl Anggaran {
    /// Batas latensi p95. Nilai awal dari rencana proyek, dikalibrasi di Gerbang 1 (catatan #002).
    pub const fn p95(self) -> Duration {
        match self {
            Self::Baca => Duration::from_millis(50),
            Self::Tulis => Duration::from_millis(150),
            Self::Laporan => Duration::from_millis(1_000),
        }
    }
}

/// Ukur durasi `aksi`, cetak ringkasannya, lalu gagalkan test bila p95 melebihi [`Anggaran::p95`].
pub async fn periksa<R, Fut: Future<Output = R>>(nama: &str, anggaran: Anggaran, mut aksi: impl FnMut() -> Fut) {
    for _ in 0..PEMANASAN {
        aksi().await;
    }

    let mut sampel: Vec<Duration> = Vec::with_capacity(ITERASI);
    for _ in 0..ITERASI {
        let mulai = Instant::now();
        aksi().await;
        sampel.push(mulai.elapsed());
    }
    sampel.sort_unstable();

    let (p50, p95, maks) = (di(&sampel, 50), di(&sampel, 95), sampel[ITERASI - 1]);
    println!(
        "{nama}: p50 {p50:?}, p95 {p95:?}, maks {maks:?} (anggaran p95 {})",
        anggaran.p95().as_millis()
    );

    assert!(
        p95 <= anggaran.p95(),
        "{nama}: p95 {p95:?} melebihi anggaran {}",
        anggaran.p95().as_millis()
    );
}

/// Nilai pada `persen` persen dari sampel yang sudah terurut.
fn di(sampel: &[Duration], persen: usize) -> Duration {
    sampel[(persen * sampel.len()).div_ceil(100) - 1]
}

/// Pastikan jumlah kueri `aksi` tidak berubah mengikuti jumlah data, tanda bebas N+1. `siapkan`
/// menambahkan baris untuk nomor pada `rentang`, dan dipanggil untuk `0..sedikit` lalu
/// `sedikit..banyak`. Kembalikan jumlah kueri `aksi`, yang juga pasti bukan nol.
pub async fn kueri_konstan<S, SF, A, AF>(sedikit: usize, banyak: usize, siapkan: S, aksi: A) -> Result<usize>
where
    S: Fn(Range<usize>) -> SF,
    SF: Future<Output = Result<()>>,
    A: Fn() -> AF,
    AF: Future<Output = Result<()>>,
{
    let hitung = async |rentang: Range<usize>| -> Result<usize> {
        siapkan(rentang).await?;

        let hitung = hitung_query::mulai();
        aksi().await?;
        Ok(hitung.total())
    };

    let (kecil, besar) = (hitung(0..sedikit).await?, hitung(sedikit..banyak).await?);
    assert!(
        kecil > 0,
        "tidak ada kueri terhitung; penghitung query tidak bekerja di test ini"
    );
    assert_eq!(
        kecil, besar,
        "jumlah kueri berubah mengikuti jumlah data, tanda N+1: {kecil} -> {besar}"
    );

    Ok(besar)
}
