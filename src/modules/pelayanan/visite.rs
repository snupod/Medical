//! Visite dokter (perilaku `LayananVisite`): satu dokter tidak dicatat dua kali pada tanggal
//! dan pendaftaran yang sama; penyelesaian dan pembatalan hanya dari status terjadwal.

use laravel::model::create;
use laravel::pagination::Paginator;
use serde::Serialize;

use crate::modules::sdm_payroll::Dokter;

use super::domain;
use super::models::Visite;

/// Masukan pencatatan visite.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    pub pendaftaran_id: Option<i64>,
    pub pasien_id: Option<i64>,
    #[validate(required)]
    pub dokter_id: i64,
    #[validate(required)]
    pub tanggal: jiff::civil::Date,
    pub jam: Option<String>,
    pub catatan: Option<String>,
}

/// Baris daftar visite.
#[derive(Serialize)]
pub struct BarisVisite {
    pub id: i64,
    pub pendaftaran_id: Option<i64>,
    pub pasien_id: Option<i64>,
    pub dokter_id: i64,
    pub dokter: Option<String>,
    pub pasien: Option<String>,
    pub tanggal: String,
    pub jam: Option<String>,
    pub catatan: Option<String>,
    pub status: String,
}

/// Saringan halaman daftar visite.
#[laravel::query]
pub struct Saringan {
    pub tanggal: Option<String>,
    pub q: Option<String>,
}

/// Halaman daftar visite: saring tanggal dan nama dokter, terbaru dahulu.
pub async fn halaman(saringan: &Saringan) -> laravel::Result<(Paginator<BarisVisite>, Vec<DokterRingkas>)> {
    let mut kueri = Visite::query()
        .order_by(Visite::tanggal.desc())
        .order_by(Visite::id.desc());
    if let Some(tanggal) = saringan
        .tanggal
        .as_deref()
        .and_then(|t| t.parse::<jiff::civil::Date>().ok())
    {
        kueri = kueri.filter(Visite::tanggal.eq(tanggal));
    }
    let halaman = kueri.paginate(25).await?;

    let id_dokter: Vec<i64> = halaman.items().iter().map(|v| v.dokter_id).collect();
    let id_pasien: Vec<i64> = halaman.items().iter().filter_map(|v| v.pasien_id).collect();
    let nama_dokter = nama_dokter(&id_dokter).await?;
    let nama_pasien = nama_pasien(&id_pasien).await?;

    Ok((
        halaman.map(|v| BarisVisite {
            id: v.id,
            pendaftaran_id: v.pendaftaran_id,
            pasien_id: v.pasien_id,
            dokter_id: v.dokter_id,
            dokter: nama_dokter.get(&v.dokter_id).cloned(),
            pasien: v.pasien_id.and_then(|id| nama_pasien.get(&id).cloned()),
            tanggal: v.tanggal.to_string(),
            jam: v.jam.map(|j| j.to_string()),
            catatan: v.catatan.clone(),
            status: v.status.clone(),
        }),
        daftar_dokter().await?,
    ))
}

/// Ringkasan dokter untuk pilihan halaman.
#[derive(Serialize)]
pub struct DokterRingkas {
    pub id: i64,
    pub nama: String,
}

/// Peta id dokter menjadi namanya; satu kueri.
async fn nama_dokter(id: &[i64]) -> laravel::Result<std::collections::BTreeMap<i64, String>> {
    if id.is_empty() {
        return Ok(Default::default());
    }
    Ok(Dokter::query()
        .filter(Dokter::id.is_in(id))
        .get()
        .await?
        .into_iter()
        .map(|d| (d.id, d.nama))
        .collect())
}

/// Peta id pasien menjadi namanya; satu kueri.
async fn nama_pasien(id: &[i64]) -> laravel::Result<std::collections::BTreeMap<i64, String>> {
    use crate::modules::pasien::Pasien;

    if id.is_empty() {
        return Ok(Default::default());
    }
    Ok(Pasien::query()
        .filter(Pasien::id.is_in(id))
        .get()
        .await?
        .into_iter()
        .map(|p| (p.id, p.nama))
        .collect())
}

/// Daftar dokter untuk pilihan halaman (lama: semua dokter, nama naik).
async fn daftar_dokter() -> laravel::Result<Vec<DokterRingkas>> {
    Ok(Dokter::query()
        .order_by(Dokter::nama)
        .get()
        .await?
        .into_iter()
        .map(|d| DokterRingkas { id: d.id, nama: d.nama })
        .collect())
}

/// Catat visite baru; gagal bila dokter yang sama sudah terjadwal pada tanggal dan pendaftaran
/// yang sama.
pub async fn catat(input: Masukan, oleh: Option<i64>) -> laravel::Result<()> {
    let jam = input
        .jam
        .as_deref()
        .and_then(|jam| jam.parse::<jiff::civil::Time>().ok());
    let sudah = sudah_terjadwal(&input).await?;
    if sudah {
        return Err(laravel::Error::msg(domain::VISITE_DUPLIKAT));
    }

    create!(Visite {
        pendaftaran_id: input.pendaftaran_id,
        pasien_id: input.pasien_id,
        dokter_id: input.dokter_id,
        tanggal: input.tanggal,
        jam,
        catatan: input.catatan.clone(),
        dibuat_oleh: oleh,
    })
    .await?;

    Ok(())
}

/// Dokter yang sama sudah terjadwal pada tanggal dan pendaftaran (atau tanpa pendaftaran) itu.
async fn sudah_terjadwal(input: &Masukan) -> laravel::Result<bool> {
    let mut kueri = Visite::query()
        .filter(Visite::dokter_id.eq(input.dokter_id))
        .filter(Visite::tanggal.eq(input.tanggal));
    kueri = match input.pendaftaran_id {
        Some(id) => kueri.filter(Visite::pendaftaran_id.eq(id)),
        None => kueri.filter(Visite::pendaftaran_id.is_null()),
    };

    kueri.exists().await
}

/// Tandai visite selesai; hanya yang terjadwal.
pub async fn selesaikan(id: i64) -> laravel::Result<()> {
    let mut visite = Visite::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    if visite.status != TERJADWAL {
        return Err(laravel::Error::msg(domain::VISITE_SELESAI_TERJADWAL));
    }
    visite
        .update_values(laravel::db::values! { status: "selesai".to_owned() })
        .await?;

    Ok(())
}

/// Batalkan visite; hanya yang terjadwal.
pub async fn batalkan(id: i64) -> laravel::Result<()> {
    let mut visite = Visite::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    if visite.status != TERJADWAL {
        return Err(laravel::Error::msg(domain::VISITE_BATAL_TERJADWAL));
    }
    visite
        .update_values(laravel::db::values! { status: "batal".to_owned() })
        .await?;

    Ok(())
}

/// Status visite terjadwal.
const TERJADWAL: &str = "terjadwal";
