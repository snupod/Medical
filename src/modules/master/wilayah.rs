//! Wilayah Indonesia: daftar provinsi dan dropdown berantai kabupaten → kecamatan → desa. Data
//! pemetaannya dibawa dari aplikasi lama; di sini hanya dibaca.

use std::collections::BTreeMap;

use laravel::db::{self, FromRow, col};
use serde::Serialize;
use serde_json::{Value, json};

use super::models::{Desa, Kabupaten, Kecamatan, Provinsi};

/// Satu wilayah pada daftar provinsi: bentuk yang dibaca form pasien.
#[derive(Clone, FromRow, Serialize)]
pub struct Wilayah {
    pub id: i64,
    pub name: String,
    pub code: String,
}

/// Tingkat wilayah, dari provinsi sampai desa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tingkat {
    Provinsi,
    Kabupaten,
    Kecamatan,
    Desa,
}

impl Tingkat {
    fn tabel(self) -> &'static str {
        match self {
            Self::Provinsi => "indonesia_provinces",
            Self::Kabupaten => "indonesia_cities",
            Self::Kecamatan => "indonesia_districts",
            Self::Desa => "indonesia_villages",
        }
    }
}

/// Daftar provinsi, diurut nama.
pub async fn provinsi() -> laravel::Result<Vec<Wilayah>> {
    Ok(Provinsi::query()
        .order_by(Provinsi::name)
        .get()
        .await?
        .into_iter()
        .map(|p| Wilayah {
            id: p.id,
            name: p.name,
            code: p.code,
        })
        .collect())
}

/// Kabupaten/kota dalam provinsi bernomor `id`, diurut nama; kosong bila provinsinya tidak ada.
pub async fn kabupaten(id: i64) -> laravel::Result<Vec<Value>> {
    let Some(provinsi) = Provinsi::find(id).await? else {
        return Ok(Vec::new());
    };

    Ok(Kabupaten::query()
        .filter(Kabupaten::province_code.eq(&provinsi.code))
        .order_by(Kabupaten::name)
        .get()
        .await?
        .into_iter()
        .map(|k| json!({ "id": k.id, "name": k.name, "code": k.code, "province_code": k.province_code }))
        .collect())
}

/// Kecamatan dalam kabupaten/kota bernomor `id`, diurut nama; kosong bila kabupatennya tidak ada.
pub async fn kecamatan(id: i64) -> laravel::Result<Vec<Value>> {
    let Some(kabupaten) = Kabupaten::find(id).await? else {
        return Ok(Vec::new());
    };

    Ok(Kecamatan::query()
        .filter(Kecamatan::city_code.eq(&kabupaten.code))
        .order_by(Kecamatan::name)
        .get()
        .await?
        .into_iter()
        .map(|k| json!({ "id": k.id, "name": k.name, "code": k.code, "city_code": k.city_code }))
        .collect())
}

/// Desa/kelurahan dalam kecamatan bernomor `id`, diurut nama; kosong bila kecamatannya tidak ada.
pub async fn desa(id: i64) -> laravel::Result<Vec<Value>> {
    let Some(kecamatan) = Kecamatan::find(id).await? else {
        return Ok(Vec::new());
    };

    Ok(Desa::query()
        .filter(Desa::district_code.eq(&kecamatan.code))
        .order_by(Desa::name)
        .get()
        .await?
        .into_iter()
        .map(|d| json!({ "id": d.id, "name": d.name, "code": d.code, "district_code": d.district_code }))
        .collect())
}

/// Peta kode → wilayah untuk sekumpulan kode sekaligus (halaman daftar pegawai). Satu kueri per
/// tingkat; kode yang tidak ada tidak muncul di peta.
pub async fn kumpulan(
    tingkat: Tingkat,
    kode_kumpulan: impl IntoIterator<Item = impl AsRef<str>>,
) -> laravel::Result<BTreeMap<String, Wilayah>> {
    let kode_kumpulan: Vec<String> = kode_kumpulan
        .into_iter()
        .map(|kode| kode.as_ref().to_owned())
        .filter(|kode| !kode.is_empty())
        .collect();
    if kode_kumpulan.is_empty() {
        return Ok(BTreeMap::new());
    }

    let baris: Vec<Wilayah> = db::table(tingkat.tabel())
        .filter(col("code").is_in(&kode_kumpulan))
        .get()
        .await?;

    Ok(baris.into_iter().map(|w| (w.code.clone(), w)).collect())
}

/// Kode wilayah dari masukan form, yang boleh berupa kode atau nomor id (lama `resolveRegionCode`).
/// Kosong bila masukannya kosong; nilai yang tidak dikenal dikembalikan apa adanya. Bila masukan
/// kebetulan merupakan kode satu baris sekaligus nomor id baris lain, kode diutamakan seperti lama.
/// Satu kueri.
pub async fn kode(tingkat: Tingkat, nilai: &str) -> laravel::Result<Option<String>> {
    if nilai.is_empty() {
        return Ok(None);
    }

    let id = nilai.parse::<i64>().ok();
    let kandidat: Vec<String> = db::table(tingkat.tabel())
        .filter(db::any([col("code").eq(nilai), col("id").eq(id)]))
        .pluck("code")
        .await?;

    let terpilih = kandidat
        .iter()
        .find(|kode| kode.as_str() == nilai)
        .or_else(|| kandidat.first())
        .cloned()
        .unwrap_or_else(|| nilai.to_owned());
    Ok(Some(terpilih))
}
