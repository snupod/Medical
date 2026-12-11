//! Depo farmasi: daftar depo, stok sendiri, dan distribusi keluar (perilaku `LayananDepo`).

use laravel::model::create;
use serde_json::{Value, json};

use crate::kernel::galat::{Galat, JenisGalat};

use super::models::{DepoFarmasi, DepoStok};

/// Konversi nominal masukan (f64) ke desimal kolom.
fn desimal(angka: f64) -> laravel::numeric::Decimal {
    laravel::numeric::Decimal::try_from(angka).unwrap_or_default()
}

/// Masukan depo farmasi baru.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    pub ruang_id: Option<i64>,
    #[validate(required, max_length(20))]
    pub kode: String,
    #[validate(required, max_length(120))]
    pub nama: String,
    #[validate(max_length(100))]
    pub ruang: Option<String>,
}

/// Masukan stok barang ke satu depo.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanStok {
    #[validate(required, max_length(50))]
    pub kode_barang: String,
    #[validate(max_length(150))]
    pub nama_barang: Option<String>,
    #[validate(max_length(20))]
    pub satuan: Option<String>,
    #[validate(required)]
    pub qty: f64,
}

/// Masukan distribusi keluar dari satu depo.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanDistribusi {
    #[validate(required, max_length(50))]
    pub kode_barang: String,
    #[validate(required)]
    pub qty: f64,
    #[validate(max_length(50))]
    pub no_rawat: Option<String>,
}

/// Baris halaman depo beserta stoknya.
#[derive(serde::Serialize)]
pub struct BarisDepo {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub ruang: Option<String>,
    pub aktif: bool,
    pub stoks: Vec<Value>,
}

/// Halaman depo berpaginasi; `ruangans` kosong sampai modul rawat inap tersambung (titik kait).
pub async fn halaman() -> laravel::Result<(Vec<BarisDepo>, Vec<Value>)> {
    let depo: Vec<DepoFarmasi> = DepoFarmasi::query()
        .order_by(DepoFarmasi::id.desc())
        .limit(200)
        .get()
        .await?;
    let id: Vec<i64> = depo.iter().map(|d| d.id).collect();
    let stok = if id.is_empty() {
        Vec::new()
    } else {
        DepoStok::query()
            .filter(DepoStok::depo_id.is_in(&id))
            .order_by(DepoStok::kode_barang)
            .get()
            .await?
    };
    let baris = depo
        .iter()
        .map(|d| BarisDepo {
            id: d.id,
            kode: d.kode.clone(),
            nama: d.nama.clone(),
            ruang: d.ruang.clone(),
            aktif: d.aktif,
            stoks: stok
                .iter()
                .filter(|s| s.depo_id == d.id)
                .map(|s| json!({ "kode_barang": s.kode_barang, "nama_barang": s.nama_barang, "satuan": s.satuan, "qty": s.qty.to_f64().unwrap_or(0.0) }))
                .collect(),
        })
        .collect();
    Ok((baris, Vec::new()))
}

/// Catat depo farmasi baru; kodenya unik.
pub async fn tambah(masukan: &Masukan) -> laravel::Result<()> {
    if DepoFarmasi::query()
        .filter(DepoFarmasi::kode.eq(&masukan.kode))
        .exists()
        .await?
    {
        return Err(galat("Kode depo sudah dipakai.".to_owned()));
    }
    create!(DepoFarmasi {
        ruang_id: masukan.ruang_id,
        kode: masukan.kode.clone(),
        nama: masukan.nama.clone(),
        ruang: masukan.ruang.clone(),
        aktif: true,
    })
    .await?;
    Ok(())
}

/// Tambah stok barang pada satu depo; jumlah menumpuk pada baris yang sama.
pub async fn tambah_stok(depo_id: i64, masukan: &MasukanStok) -> laravel::Result<()> {
    if masukan.qty <= 0.0 {
        return Err(galat("Jumlah harus lebih dari nol.".to_owned()));
    }
    laravel::db::transaction(async move |_| {
        let ada = DepoStok::query()
            .filter(DepoStok::depo_id.eq(depo_id) & DepoStok::kode_barang.eq(&masukan.kode_barang))
            .lock_for_update()
            .first()
            .await?;
        match ada {
            Some(mut baris) => {
                laravel::model::update!(baris {
                    qty: desimal(baris.qty.to_f64().unwrap_or(0.0) + masukan.qty)
                })
                .await?;
            }
            None => {
                create!(DepoStok {
                    depo_id,
                    kode_barang: masukan.kode_barang.clone(),
                    nama_barang: masukan
                        .nama_barang
                        .clone()
                        .unwrap_or_else(|| masukan.kode_barang.clone()),
                    satuan: masukan.satuan.clone().unwrap_or_else(|| "pcs".to_owned()),
                    qty: desimal(masukan.qty),
                })
                .await?;
            }
        }
        Ok(())
    })
    .await
}

/// Distribusikan stok keluar dari depo; kembalikan sisa stoknya.
pub async fn distribusi(depo_id: i64, masukan: &MasukanDistribusi) -> laravel::Result<f64> {
    if masukan.qty <= 0.0 {
        return Err(galat("Jumlah harus lebih dari nol.".to_owned()));
    }
    laravel::db::transaction(async move |_| {
        let baris = DepoStok::query()
            .filter(DepoStok::depo_id.eq(depo_id) & DepoStok::kode_barang.eq(&masukan.kode_barang))
            .lock_for_update()
            .first()
            .await?;
        let mut stok =
            baris.ok_or_else(|| galat(format!("Barang {} belum tercatat pada depo ini.", masukan.kode_barang)))?;
        if stok.qty.to_f64().unwrap_or(0.0) < masukan.qty {
            return Err(galat(format!(
                "Stok tidak mencukupi. Sisa tersedia: {}.",
                terformat(stok.qty.to_f64().unwrap_or(0.0))
            )));
        }
        let sisa = stok.qty.to_f64().unwrap_or(0.0) - masukan.qty;
        laravel::model::update!(stok { qty: desimal(sisa) }).await?;
        Ok(sisa)
    })
    .await
}

/// Angka dua desimal berformat Indonesia, rapi tanpa nol berlebihan seperti lama.
fn terformat(nilai: f64) -> String {
    let teks = format!("{nilai:.2}").replace('.', ",");
    let (utuh, desimal) = teks.split_once(',').unwrap_or((teks.as_str(), ""));
    let mut berkelompok = String::new();
    for (i, c) in utuh.chars().enumerate() {
        if i > 0 && (utuh.len() - i) % 3 == 0 {
            berkelompok.push('.');
        }
        berkelompok.push(c);
    }
    let desimal = desimal.trim_end_matches('0');
    if desimal.is_empty() {
        berkelompok
    } else {
        format!("{berkelompok},{desimal}")
    }
}

/// Galat bisnis depo.
fn galat(pesan: String) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}

/// Depo `id`; dipakai handler rute `{depo}`.
pub async fn cari(id: i64) -> laravel::Result<DepoFarmasi> {
    DepoFarmasi::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Depo tidak ditemukan."))
}
