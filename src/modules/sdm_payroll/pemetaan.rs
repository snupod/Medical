//! Pemetaan dokter ke subspesialis medis: halaman daftar hitungannya, pemasangan, dan pelepasan.
//! Idempoten; penanda `utama` tunggal per dokter (lama `LayananSubspesialis`).

use std::collections::BTreeMap;

use laravel::db;
use laravel::pagination::Paginator;
use serde::Serialize;

use crate::modules::master::{Spesialis, Subspesialis};

use super::models::{Dokter as DokterPemilik, DokterSubspesialis};

/// Baris pemetaan pada halaman, beserta banyaknya dokter terpasang.
#[derive(Serialize)]
pub struct BarisSubspesialis {
    pub id: i64,
    pub nama: String,
    pub spesialis_id: Option<i64>,
    #[serde(rename = "spesialis")]
    pub relasi_spesialis: Option<BarisSpesialis>,
    pub dokters_count: i64,
}

/// Spesialis pada halaman pemetaan.
#[derive(Clone, Serialize)]
pub struct BarisSpesialis {
    pub id: i64,
    pub nama: String,
    pub kode: Option<String>,
}

/// Isi halaman pemetaan.
#[derive(Serialize)]
pub struct Halaman {
    pub daftar: Paginator<BarisSubspesialis>,
    #[serde(rename = "subspesialis")]
    pub pilihan_subspesialis: Vec<BarisSubspesialis>,
    #[serde(rename = "spesialis")]
    pub pilihan_spesialis: Vec<BarisSpesialis>,
    pub dokters: Vec<DokterPemilikMapping>,
}

/// Dokter pada dropdown pemetaan (200 pertama seperti lama).
#[derive(Serialize)]
pub struct DokterPemilikMapping {
    pub id: i64,
    pub nama: String,
}

/// Halaman pemetaan: daftar pemetaan dengan hitungan dokternya (satu kueri agregat), daftar
/// penuh, spesialis, dan dokter. Lima kueri.
pub async fn halaman() -> laravel::Result<Halaman> {
    let daftar = Subspesialis::query().order_by(Subspesialis::nama).paginate(25).await?;
    let jumlah = hitungan().await?;
    let id_kumpulan: Vec<i64> = daftar.items().iter().map(|s| s.id_spesialis).collect();
    let peta_spesialis = spesialis_id(&id_kumpulan).await?;
    let isi = daftar.map(|s| baris(&s, &peta_spesialis, jumlah.get(&s.id).copied().unwrap_or(0)));

    let penuh = Subspesialis::query()
        .order_by(Subspesialis::nama)
        .get()
        .await?
        .into_iter()
        .map(|s| baris(&s, &peta_spesialis, jumlah.get(&s.id).copied().unwrap_or(0)))
        .collect();
    let pilihan_spesialis: Vec<BarisSpesialis> = Spesialis::query()
        .order_by(Spesialis::nama)
        .get()
        .await?
        .into_iter()
        .map(|s| BarisSpesialis {
            id: s.id,
            nama: s.nama,
            kode: Some(s.kode),
        })
        .collect();
    let dokters: Vec<DokterPemilikMapping> = DokterPemilik::query()
        .order_by(DokterPemilik::nama)
        .limit(200)
        .get()
        .await?
        .into_iter()
        .map(|d| DokterPemilikMapping { id: d.id, nama: d.nama })
        .collect();

    Ok(Halaman {
        daftar: isi,
        pilihan_subspesialis: penuh,
        pilihan_spesialis,
        dokters,
    })
}

fn baris(s: &Subspesialis, spesialis_pemetaan: &BTreeMap<i64, BarisSpesialis>, jumlah: i64) -> BarisSubspesialis {
    BarisSubspesialis {
        id: s.id,
        nama: s.nama.clone(),
        spesialis_id: Some(s.id_spesialis),
        relasi_spesialis: spesialis_pemetaan.get(&s.id_spesialis).cloned(),
        dokters_count: jumlah,
    }
}

/// Banyaknya dokter pada setiap subspesialis_pemetaan (lama: agregat `groupBy`).
async fn hitungan() -> laravel::Result<BTreeMap<i64, i64>> {
    let baris: Vec<(i64, i64)> = db::query!(
        "SELECT subspesialis_id, CAST(COUNT(*) AS SIGNED) AS agregat
         FROM dokter_subspesialis
         GROUP BY subspesialis_id"
    )
    .select_as()
    .await?;

    Ok(baris.into_iter().collect())
}

/// Peta id spesialis_pemetaan → namanya.
async fn spesialis_id(ids: &[i64]) -> laravel::Result<BTreeMap<i64, BarisSpesialis>> {
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    Ok(Spesialis::query()
        .filter(Spesialis::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|s| {
            (
                s.id,
                BarisSpesialis {
                    id: s.id,
                    nama: s.nama,
                    kode: Some(s.kode),
                },
            )
        })
        .collect())
}

/// Masukan pemasangan dokter ke subspesialis_pemetaan.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPasang {
    #[validate(required, exists(DokterPemilik::id))]
    pub dokter_id: i64,
    #[validate(required, exists(Subspesialis::id))]
    pub subspesialis_id: i64,
    pub utama: Option<bool>,
}

/// Masukan pelepasan.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanLepas {
    #[validate(required)]
    pub dokter_id: i64,
    #[validate(required)]
    pub subspesialis_id: i64,
}

/// Pasang dokter ke subspesialis_pemetaan: pasangan yang sudah ada diperbarui, bukan diduplikasi; penanda
/// `utama` menurunkan penanda utama lainnya. Dokter atau subspesialis_pemetaan yang tidak ada ditolak
/// dengan pesan (lama `withErrors`).
pub async fn pasang(input: MasukanPasang) -> laravel::Result<()> {
    db::transaction(async move |_| {
        if input.utama.unwrap_or(false) {
            DokterSubspesialis::query()
                .filter(DokterSubspesialis::dokter_id.eq(input.dokter_id))
                .update()
                .utama(false)
                .await?;
        }

        let sudah = DokterSubspesialis::query()
            .filter(DokterSubspesialis::dokter_id.eq(input.dokter_id))
            .filter(DokterSubspesialis::subspesialis_id.eq(input.subspesialis_id))
            .first()
            .await?;
        match sudah {
            Some(mut baris) => {
                baris.update().utama(input.utama.unwrap_or(false)).await?;
            }
            None => {
                create_pivot(&input).await?;
            }
        }
        Ok(())
    })
    .await?;

    Ok(())
}

/// Melepas dokter dari subspesialis_pemetaan; idempoten tanpa galat bila tidak ada.
pub async fn lepas(input: MasukanLepas) -> laravel::Result<()> {
    DokterSubspesialis::query()
        .filter(DokterSubspesialis::dokter_id.eq(input.dokter_id))
        .filter(DokterSubspesialis::subspesialis_id.eq(input.subspesialis_id))
        .delete()
        .await?;

    Ok(())
}

/// Hapus seluruh pemetaan dokter (bersama penghapusan dokternya).
pub async fn hapus_pivot_dokter(dokter_id: i64) -> laravel::Result<()> {
    DokterSubspesialis::query()
        .filter(DokterSubspesialis::dokter_id.eq(dokter_id))
        .delete()
        .await
        .map(|_| ())
}

async fn create_pivot(input: &MasukanPasang) -> laravel::Result<()> {
    db::table("dokter_subspesialis")
        .insert(db::values! {
            "dokter_id": input.dokter_id,
            "subspesialis_id": input.subspesialis_id,
            "utama": input.utama.unwrap_or(false),
        })
        .await?;
    Ok(())
}
