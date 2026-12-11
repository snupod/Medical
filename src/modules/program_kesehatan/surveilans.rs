//! Surveilans STP/SKDR: master penyakit, laporan mingguan, dan alert KLB
//! (perilaku `LayananSurveilans`).

use jiff::civil::Date;
use laravel::model::create;
use serde_json::{Value, json};

use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::waktu::tanggal;

use super::models::{StpLaporan, StpPenyakit};

/// Masukan master penyakit surveilans.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPenyakit {
    #[validate(required, max_length(20))]
    pub kode: String,
    #[validate(required, max_length(150))]
    pub nama: String,
    #[validate(required, max_length(40))]
    pub kategori: String,
    pub klb_ambang: Option<i32>,
}

/// Masukan laporan mingguan.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanLapor {
    #[validate(required)]
    pub penyakit_id: i64,
    #[validate(required, min_value(2000), max_value(2100))]
    pub tahun: i32,
    #[validate(required, min_value(1), max_value(53))]
    pub minggu_ke: i32,
    pub suspek: Option<i32>,
    pub konfirmasi: Option<i32>,
}

/// Saringan halaman surveilans: tahun dan minggu epidemiologi.
#[laravel::query]
pub struct Saringan {
    pub tahun: Option<i32>,
    pub minggu: Option<i32>,
}

/// Halaman surveilans: master penyakit, laporan terbaru, dan alert periode ini.
pub async fn halaman(saringan: &Saringan) -> laravel::Result<(Vec<Value>, Vec<Value>, Vec<Value>, Value)> {
    let (tahun, minggu) = periode(saringan);
    let penyakits: Vec<StpPenyakit> = StpPenyakit::query().order_by(StpPenyakit::kode).get().await?;
    let laporan: Vec<StpLaporan> = StpLaporan::query()
        .order_by(StpLaporan::id.desc())
        .limit(200)
        .get()
        .await?;
    let alerts = daftar_alert(tahun, minggu).await?;
    Ok((
        penyakits
            .iter()
            .map(|p| json!({ "id": p.id, "kode": p.kode, "nama": p.nama, "kategori": p.kategori, "klb_ambang": p.klb_ambang }))
            .collect(),
        laporan_json(&laporan).await?,
        alerts,
        json!({ "tahun": tahun, "minggu": minggu }),
    ))
}

/// Tambah master penyakit; kodenya unik.
pub async fn tambah_penyakit(masukan: &MasukanPenyakit) -> laravel::Result<()> {
    let bentrok = StpPenyakit::query()
        .filter(StpPenyakit::kode.eq(&masukan.kode))
        .exists()
        .await?;
    if bentrok {
        return Err(galat(format!("Kode penyakit {} sudah terdaftar.", masukan.kode)));
    }
    create!(StpPenyakit {
        kode: masukan.kode.clone(),
        nama: masukan.nama.clone(),
        kategori: masukan.kategori.clone(),
        klb_ambang: masukan.klb_ambang.unwrap_or(1),
    })
    .await?;
    Ok(())
}

/// Catat laporan mingguan; idempoten per penyakit, tahun, dan minggu, KLB otomatis dari ambang.
pub async fn lapor_mingguan(masukan: &MasukanLapor) -> laravel::Result<()> {
    if masukan.minggu_ke < 1 || masukan.minggu_ke > 53 {
        return Err(galat("Minggu epidemiologi harus di antara 1-53."));
    }
    let penyakit = StpPenyakit::find(masukan.penyakit_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Penyakit tidak ditemukan."))?;
    let suspek = masukan.suspek.unwrap_or(0);
    let konfirmasi = masukan.konfirmasi.unwrap_or(0);
    if suspek < 0 || konfirmasi < 0 {
        return Err(galat("Jumlah suspek/konfirmasi tidak boleh negatif."));
    }
    let klb = konfirmasi >= penyakit.klb_ambang;
    laporan_idempoten(masukan, suspek, konfirmasi, klb).await?;
    Ok(())
}

/// Alert KLB satu tahun dan minggu; dipakai halaman dan rute alert.
pub async fn daftar_alert(tahun: i32, minggu: i32) -> laravel::Result<Vec<Value>> {
    let laporan: Vec<StpLaporan> = StpLaporan::query()
        .filter(StpLaporan::tahun.eq(tahun) & StpLaporan::minggu_ke.eq(minggu) & StpLaporan::klb.eq(true))
        .order_by(StpLaporan::id.desc())
        .get()
        .await?;
    laporan_json(&laporan).await
}

/// Tahun dan minggu saringan, jatuh kembali ke minggu berjalan seperti lama.
fn periode(saringan: &Saringan) -> (i32, i32) {
    let hari = tanggal(crate::adaptor::waktu::sekarang()).unwrap_or_else(|_| Date::constant(2000, 1, 1));
    let minggu_sekarang = hari.iso_week_date().week() as i32;
    (
        saringan.tahun.unwrap_or(hari.iso_week_date().year() as i32),
        saringan.minggu.unwrap_or(minggu_sekarang),
    )
}

/// Baris laporan dengan nama penyakitnya; satu kueri tambahan berapa pun barisnya.
async fn laporan_json(laporan: &[StpLaporan]) -> laravel::Result<Vec<Value>> {
    let id: Vec<i64> = laporan.iter().map(|l| l.penyakit_id).collect();
    let penyakit = penyakit_kumpulan(&id).await?;
    Ok(laporan
        .iter()
        .map(|l| {
            json!({
                "id": l.id, "penyakit_id": l.penyakit_id, "penyakit": penyakit.get(&l.penyakit_id).cloned(),
                "tahun": l.tahun, "minggu_ke": l.minggu_ke, "suspek": l.suspek,
                "konfirmasi": l.konfirmasi, "klb": l.klb,
            })
        })
        .collect())
}

/// Perbarui atau buat satu laporan per kunci uniknya.
async fn laporan_idempoten(masukan: &MasukanLapor, suspek: i32, konfirmasi: i32, klb: bool) -> laravel::Result<()> {
    laravel::db::transaction(async move |_| {
        let cari = StpLaporan::query().filter(
            StpLaporan::penyakit_id.eq(masukan.penyakit_id)
                & StpLaporan::tahun.eq(masukan.tahun)
                & StpLaporan::minggu_ke.eq(masukan.minggu_ke),
        );
        if let Some(mut lama) = cari.first().await? {
            laravel::model::update!(lama {
                suspek: suspek,
                konfirmasi: konfirmasi,
                klb: klb
            })
            .await?;
            return Ok(());
        }
        create!(StpLaporan {
            penyakit_id: masukan.penyakit_id,
            tahun: masukan.tahun,
            minggu_ke: masukan.minggu_ke,
            suspek: suspek,
            konfirmasi: konfirmasi,
            klb: klb,
        })
        .await?;
        Ok(())
    })
    .await
}

/// Nama penyakit per id.
async fn penyakit_kumpulan(id: &[i64]) -> laravel::Result<std::collections::BTreeMap<i64, Value>> {
    if id.is_empty() {
        return Ok(Default::default());
    }
    Ok(StpPenyakit::query()
        .filter(StpPenyakit::id.is_in(id.to_vec()))
        .get()
        .await?
        .iter()
        .map(|p| (p.id, json!({ "id": p.id, "kode": p.kode, "nama": p.nama })))
        .collect())
}

/// Galat bisnis surveilans.
fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}
