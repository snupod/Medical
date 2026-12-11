//! Aksi tutup kas harian: rekap transaksi per tanggal, pencocokan uang fisik, dan pembukaan
//! kembali (perilaku `LayananTutupKas` aplikasi lama).

use jiff::civil::Date;

use laravel::model::create;
use laravel::pagination::Paginator;
use serde::Serialize;

use crate::adaptor::galat::{dari_galat_framework, ke_galat_framework};
use crate::adaptor::waktu::sekarang;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::waktu::tanggal;
use crate::modules::akses;

use super::domain::{self, RekapHari, TransaksiHari};
use super::models::{Kasir, KasirTutup};

/// Konversi nominal hitung (f64) ke desimal kolom.
fn desimal(angka: f64) -> laravel::numeric::Decimal {
    laravel::numeric::Decimal::try_from(angka).unwrap_or_default()
}

/// Baca nominal desimal kolom sebagai f64 untuk DTO.
fn angka(nilai: &laravel::numeric::Decimal) -> f64 {
    nilai.to_f64().unwrap_or(0.0)
}

/// Baca nominal desimal opsional kolom sebagai f64 untuk DTO.
fn angka_opsi(nilai: &Option<laravel::numeric::Decimal>) -> Option<f64> {
    nilai.as_ref().and_then(|v| v.to_f64())
}

/// Ringkasan rekap satu tanggal untuk prop halaman.
#[derive(Serialize)]
pub struct Ringkasan {
    pub tanggal: String,
    pub jumlah_transaksi: u32,
    pub total_tagihan: f64,
    pub tunai: f64,
    pub non_tunai: f64,
}

/// Baris riwayat penutupan pada prop halaman.
#[derive(Serialize)]
pub struct BarisTutup {
    pub id: i64,
    pub tanggal: String,
    pub jumlah_transaksi: u32,
    pub total_tagihan: f64,
    pub tunai: f64,
    pub non_tunai: f64,
    pub kas_awal: f64,
    pub kas_diharapkan: f64,
    pub kas_aktual: Option<f64>,
    pub selisih: Option<f64>,
    pub catatan: Option<String>,
    pub penutup: Option<String>,
}

/// Masukan tutup kas, sama dengan validasi halaman lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanTutup {
    #[validate(required)]
    pub tanggal: Date,
    #[validate(required, min_value(0))]
    pub kas_awal: f64,
    #[validate(min_value(0))]
    pub kas_aktual: Option<f64>,
    #[validate(max_length(191))]
    pub catatan: Option<String>,
}

/// Saringan halaman tutup kas: tanggal opsional, hari ini bila kosong.
#[laravel::query]
pub struct Saringan {
    pub tanggal: Option<Date>,
}

/// Halaman tutup kas: rekap tanggal terpilih, penutupan hari itu, dan riwayat 30 terakhir.
/// Nama penutup dimuat sekali per halaman.
pub async fn halaman(tanggal: Date) -> laravel::Result<(Ringkasan, Option<KasirTutup>, Paginator<BarisTutup>)> {
    let ringkasan = ringkasan(tanggal.to_string()).await?;
    let penutupan = KasirTutup::query()
        .filter(KasirTutup::tanggal.eq(tanggal))
        .first()
        .await?;
    let riwayat = KasirTutup::query()
        .order_by(KasirTutup::tanggal.desc())
        .paginate(30)
        .await?;

    let id_penutup: Vec<i64> = riwayat.items().iter().filter_map(|t| t.ditutup_oleh).collect();
    let nama_map: std::collections::BTreeMap<i64, String> = if id_penutup.is_empty() {
        Default::default()
    } else {
        akses::User::query()
            .filter(akses::User::id.is_in(&id_penutup))
            .get()
            .await?
            .into_iter()
            .map(|u| (u.id, u.name))
            .collect()
    };

    Ok((
        ringkasan,
        penutupan,
        riwayat.map(|t| BarisTutup {
            id: t.id,
            tanggal: t.tanggal.to_string(),
            jumlah_transaksi: t.jumlah_transaksi,
            total_tagihan: angka(&t.total_tagihan),
            tunai: angka(&t.tunai),
            non_tunai: angka(&t.non_tunai),
            kas_awal: angka(&t.kas_awal),
            kas_diharapkan: angka(&t.kas_diharapkan),
            kas_aktual: angka_opsi(&t.kas_aktual),
            selisih: angka_opsi(&t.selisih),
            catatan: t.catatan,
            penutup: t.ditutup_oleh.and_then(|id| nama_map.get(&id).cloned()),
        }),
    ))
}

/// Rekap transaksi satu tanggal dari faktur kasir hari itu; nominal lama berformat Indonesia
/// sehingga diurai ulang sebelum dijumlahkan.
pub async fn ringkasan(tanggal: String) -> laravel::Result<Ringkasan> {
    domain::cek_tanggal_tutup(&tanggal).map_err(ke_galat_framework)?;

    let hari = tanggal.parse::<Date>().map_err(|_| galat_tanggal())?;
    let baris = Kasir::query().filter(Kasir::tanggal.eq(hari)).get().await?;
    let transaksi: Vec<TransaksiHari> = baris
        .iter()
        .map(|t| TransaksiHari {
            total: angka(&t.total),
            nominal: [
                t.payment_nominal_1.as_ref().and_then(|v| v.to_f64()).unwrap_or(0.0),
                t.payment_nominal_2.as_ref().and_then(|v| v.to_f64()).unwrap_or(0.0),
                t.payment_nominal_3.as_ref().and_then(|v| v.to_f64()).unwrap_or(0.0),
            ],
            metode: [
                t.payment_method_1.clone(),
                t.payment_method_2.clone(),
                t.payment_method_3.clone(),
            ],
        })
        .collect();
    let rekap: RekapHari = domain::rekap_hari(&transaksi);

    Ok(Ringkasan {
        tanggal,
        jumlah_transaksi: rekap.jumlah_transaksi,
        total_tagihan: rekap.total_tagihan,
        tunai: rekap.tunai,
        non_tunai: rekap.non_tunai,
    })
}

/// Tutup kas: simpan rekap beku dan hitung selisih terhadap kas fisik. Tanggal masa depan
/// ditolak; penutupan hari yang sama diperbarui.
pub async fn tutup(oleh: Option<i64>, input: MasukanTutup) -> laravel::Result<KasirTutup> {
    let hari_ini = tanggal(sekarang()).map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    if input.tanggal > hari_ini {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::AturanBisnis,
            "Kas untuk tanggal yang belum berjalan tidak dapat ditutup.",
        )));
    }

    let rekap = ringkasan(input.tanggal.to_string()).await?;
    let (diharapkan, selisih) = domain::kas_diharapkan_dan_selisih(input.kas_awal, rekap.tunai, input.kas_aktual);

    if let Some(mut lama) = KasirTutup::query()
        .filter(KasirTutup::tanggal.eq(input.tanggal))
        .first()
        .await
        .map_err(dari_galat_framework)?
    {
        laravel::model::update!(lama {
            jumlah_transaksi: rekap.jumlah_transaksi,
            total_tagihan: desimal(rekap.total_tagihan),
            tunai: desimal(rekap.tunai),
            non_tunai: desimal(rekap.non_tunai),
            kas_awal: desimal(domain::bulat2(input.kas_awal)),
            kas_diharapkan: desimal(diharapkan),
            kas_aktual: input.kas_aktual.map(desimal),
            selisih: selisih.map(desimal),
            catatan: input.catatan.clone(),
            ditutup_oleh: oleh,
            ditutup_pada: Some(sekarang())
        })
        .await
        .map_err(dari_galat_framework)?;

        return Ok(lama);
    }

    create!(KasirTutup {
        tanggal: input.tanggal,
        jumlah_transaksi: rekap.jumlah_transaksi,
        total_tagihan: desimal(rekap.total_tagihan),
        tunai: desimal(rekap.tunai),
        non_tunai: desimal(rekap.non_tunai),
        kas_awal: desimal(domain::bulat2(input.kas_awal)),
        kas_diharapkan: desimal(diharapkan),
        kas_aktual: input.kas_aktual.map(desimal),
        selisih: selisih.map(desimal),
        catatan: input.catatan.clone(),
        ditutup_oleh: oleh,
        ditutup_pada: Some(sekarang()),
    })
    .await
}

/// Buka kembali penutupan agar bisa dihitung ulang; barisnya dihapus dan rekap hilang bersama.
pub async fn buka_kembali(tanggal: Date) -> laravel::Result<()> {
    let Some(tutup) = KasirTutup::query()
        .filter(KasirTutup::tanggal.eq(tanggal))
        .first()
        .await
        .map_err(dari_galat_framework)?
    else {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::AturanBisnis,
            "Kas tanggal ini belum ditutup.",
        )));
    };

    tutup.delete().await?;

    Ok(())
}

/// Galat tanggal tutup kas yang tidak terbaca.
fn galat_tanggal() -> laravel::Error {
    ke_galat_framework(Galat::baru(
        JenisGalat::AturanBisnis,
        "Tanggal tutup kas tidak valid. Gunakan format YYYY-MM-DD.",
    ))
}
