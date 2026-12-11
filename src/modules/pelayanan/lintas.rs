//! API lintas modul yang dipanggil kasir/laporan tanpa menyentuh tabel modul ini: penandaan
//! rincian pelayanan terbayar saat kasir membayar. Sumber baris RL 4a/4b di-re-export dari
//! aksi domainnya di `mod.rs`.

use super::models::{SoapBidanTindakan, SoapDokterTindakan};

/// Tandai seluruh rincian tindakan pelayanan (SOAP dokter dan bidan) untuk satu kunjungan
/// menjadi terbayar (`status_kasir = 1`), dipanggil modul `kasir` saat pembayaran tercatat —
/// perilaku `Kasir_Controller::store` lama pada `Pelayanan_Soap_Dokter_Tindakan`.
pub async fn tandai_rincian_terbayar(nomor_register: &str) -> laravel::Result<()> {
    SoapDokterTindakan::query()
        .filter(SoapDokterTindakan::no_rawat.eq(nomor_register))
        .update()
        .status_kasir("1".to_owned())
        .await?;
    SoapBidanTindakan::query()
        .filter(SoapBidanTindakan::no_rawat.eq(nomor_register))
        .update()
        .status_kasir("1".to_owned())
        .await?;

    Ok(())
}
