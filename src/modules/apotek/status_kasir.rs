//! API publik modul `apotek` untuk kasir: menandai faktur apotek terbayar setelah kasir
//! mencatat pembayarannya (perilaku `Kasir_Controller::kasiradd` bagian pasca-simpan aplikasi
//! lama). Tabel `apoteks` dan baris prabayarnya hanya diubah lewat sini.

use laravel::model::update;

use super::models::{Apotek, ApotekPrebayar};

/// Tandai faktur `kode_faktur` sudah dibayar kasir: `apoteks.status_kasir = 1`.
///
/// Aplikasi lama hanya mengubah header faktur apotek; baris `apotek_prebayars` tidak diubah
/// (kolomnya tidak punya penanda status kasir), jadi di sini juga hanya header.
/// Faktur yang tidak ada diabaikan: kasir tetap sah mencatat pembayaran faktur tanpa nota
/// apotek (mis. faktur tindakan murni), sama seperti `first()` lama yang boleh kosong.
pub async fn tandai_terbayar(kode_faktur: &str) -> laravel::Result<()> {
    if let Some(mut faktur) = Apotek::query()
        .filter(Apotek::kode_faktur.eq(kode_faktur))
        .first()
        .await?
    {
        update!(faktur { status_kasir: 1 }).await?;
    }

    Ok(())
}

/// Banyaknya faktur apotek dengan `kode_faktur` yang masih menunggu kasir; pembaca untuk
/// test dan pemeriksaan lintas modul.
pub async fn status_kasir(kode_faktur: &str) -> laravel::Result<Option<i32>> {
    Ok(Apotek::query()
        .filter(Apotek::kode_faktur.eq(kode_faktur))
        .first()
        .await?
        .map(|f| f.status_kasir))
}

/// Baris prabayar satu faktur; dibaca modul `kasir` untuk rincian pembayarannya.
pub async fn prabayar(kode_faktur: &str) -> laravel::Result<Vec<ApotekPrebayar>> {
    ApotekPrebayar::query()
        .filter(ApotekPrebayar::kode_faktur.eq(kode_faktur))
        .order_by(ApotekPrebayar::id)
        .get()
        .await
}
