//! Kait pasca-pembayaran kasir: menandai faktur apotek dan rincian tindakan kunjungan terbayar
//! pada modul pemiliknya, sama seperti bagian akhir `kasiradd` aplikasi lama. Modul `apotek` dan
//! `pelayanan` lebih dasar dari `kasir`, jadi panggilan langsung ke API publiknya sah.

/// Tandai status terbayar pada modul pemiliknya: `status_kasir` faktur apotek untuk
/// `kode_faktur`, dan status rincian tindakan SOAP kunjungan `no_rawat` (berisi nomor register,
/// seperti `no_rawat_hidden` form lama yang dicocokkan ke nomor register kunjungan).
///
/// Faktur tanpa nota apotek atau pembayaran tanpa nomor kunjungan dilewati diam-diam, seperti
/// `first()` lama yang boleh kosong; pembayarannya tetap sah tercatat. Penandaannya idempoten.
pub async fn terapkan(kode_faktur: &str, no_rawat: Option<&str>) -> laravel::Result<()> {
    crate::modules::apotek::status_kasir::tandai_terbayar(kode_faktur).await?;
    if let Some(nomor) = no_rawat {
        crate::modules::pelayanan::tandai_rincian_terbayar(nomor).await?;
    }

    Ok(())
}
