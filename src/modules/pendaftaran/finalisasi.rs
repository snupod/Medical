//! Finalisasi kunjungan: titik seluruh aturan keselamatan obat ditegakkan. Aturannya milik
//! modul `apotek` lewat kontrak [`GerbangKunjungan`]; status finalnya tersimpan di baris
//! kunjungan. Bypass yang dilewati wajib tercatat beserta petugas dan alasannya.

use super::kontrak::{GerbangKunjungan, KonteksKunjungan};
use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};

use super::domain::{self, Temuan};
use super::models::Pendaftaran;

/// Masukan finalisasi: indeks temuan yang dilewati beserta alasannya.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanFinal {
    pub temuan_bypass: Option<Vec<usize>>,
    #[validate(max_length(1000))]
    pub alasan_bypass: Option<String>,
}

/// Masukan pembatalan finalisasi.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanBatalFinal {
    #[validate(required, min_length(5), max_length(1000))]
    pub alasan: String,
}

/// Periksa kunjungan tanpa mengubah apa pun: seluruh temuan untuk layar konfirmasi, beserta
/// tanda ada yang memblokir (ada temuan sama sekali, sebelum bypass apa pun).
pub async fn periksa(baris: &Pendaftaran) -> Result<(bool, Vec<Temuan>), Galat> {
    let temuan = gerbang_periksa(baris).await?;

    Ok((!temuan.is_empty(), temuan))
}

/// Finalkan kunjungan: gerbang ditegakkan, bypass dicatat penyedianya, stok dipotong penyedianya,
/// lalu kunjungan ditandai final.
pub async fn finalkan(baris: &mut Pendaftaran, petugas: i64, input: MasukanFinal) -> Result<usize, Galat> {
    if baris.final_hasil {
        return Err(Galat::baru(JenisGalat::AturanBisnis, domain::SUDAH_FINAL));
    }

    let konteks = konteks(baris);
    let temuan = gerbang_periksa(baris).await?;
    let sah = domain::sah_bypass(
        &temuan,
        input.temuan_bypass.as_deref().unwrap_or_default(),
        input.alasan_bypass.as_deref(),
    )?;

    let memblokir: Vec<&Temuan> = domain::yang_memblokir(&temuan, &sah);
    if !memblokir.is_empty() {
        return Err(Galat::baru(
            JenisGalat::AturanBisnis,
            domain::pesan_penolakan(&memblokir),
        ));
    }

    let mut stok = 0;
    if let Ok(gerbang) = laravel::resolve::<dyn GerbangKunjungan>().await {
        stok = gerbang
            .terapkan(&konteks, &sah, input.alasan_bypass.as_deref(), petugas)
            .await?;
    }

    baris
        .update()
        .final_hasil(true)
        .final_hasil_oleh(Some(petugas))
        .final_hasil_tanggal(Some(laravel::now().timestamp()))
        .await
        .map_err(dari_galat_framework)?;

    Ok(stok)
}

/// Batalkan finalisasi: stok yang dipotong dikembalikan penyedianya, status finalnya dilepas.
pub async fn batal_finalkan(baris: &mut Pendaftaran, petugas: i64, input: MasukanBatalFinal) -> Result<usize, Galat> {
    if !baris.final_hasil {
        return Err(Galat::baru(JenisGalat::AturanBisnis, domain::BELUM_FINAL));
    }

    let mut stok = 0;
    if let Ok(gerbang) = laravel::resolve::<dyn GerbangKunjungan>().await {
        stok = gerbang
            .terapkan(&konteks(baris), &[], Some(&input.alasan), petugas)
            .await?;
    }

    baris
        .update()
        .final_hasil(false)
        .final_hasil_oleh(Some(petugas))
        .final_hasil_tanggal(Some(laravel::now().timestamp()))
        .await
        .map_err(dari_galat_framework)?;

    Ok(stok)
}

/// Temuan gerbang atas kunjungan ini; tanpa penyedia, kunjungan dianggap tidak ada temuan
/// (tidak ada resep yang perlu diperiksa).
async fn gerbang_periksa(baris: &Pendaftaran) -> Result<Vec<Temuan>, Galat> {
    match laravel::resolve::<dyn GerbangKunjungan>().await {
        Ok(gerbang) => gerbang.periksa(&konteks(baris)).await,
        Err(_) => Ok(Vec::new()),
    }
}

/// Konteks gerbang dari baris kunjungan.
fn konteks(baris: &Pendaftaran) -> KonteksKunjungan {
    KonteksKunjungan {
        id: baris.id,
        nomor_register: baris.nomor_register.clone(),
        tanggal: baris.tanggal_kujungan.clone(),
        tanggal_pulang: baris.tanggal_pulang.map(|t| t.to_string()),
    }
}
