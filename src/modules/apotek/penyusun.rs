//! Merangkai konteks gerbang keselamatan dari database; satu-satunya bagian yang mengenal tabel.

use std::collections::BTreeMap;

use jiff::civil::Date;
use serde_json::Value;

use crate::kernel::waktu::tanggal;

use super::domain::gerbang::{self, ItemResep, KonteksGerbang, SyaratDimensi, SyaratVariabel};
use super::models::{Resep, ResepItem, RestriksiDimensi, RestriksiHari, RestriksiVariabel};

/// Asal resep yang diakui instalasi ini; satu definisi seperti `config/apotek` lama.
pub const ASAL_RESEP_SAH: &[&str] = &["P", "I", "AP1"];

/// Bangun konteks untuk satu resep beserta seluruh master yang relevan.
pub async fn untuk_resep(resep: &Resep, tanggal_pulang: Option<Date>) -> laravel::Result<KonteksGerbang> {
    let items = ResepItem::query()
        .filter(ResepItem::apotek_resep_id.eq(resep.id))
        .order_by(ResepItem::id)
        .get()
        .await?;
    let kodes: Vec<String> = items.iter().map(|i| i.kode_barang.clone()).collect();

    Ok(KonteksGerbang {
        tanggal_tindakan: tanggal(resep.tanggal)?,
        tanggal_pulang,
        items: items.iter().map(item_resep).collect(),
        stok: super::pengurang::saldo(&kodes).await?,
        restriksi_hari: restriksi_hari(&kodes).await?,
        restriksi_variabel: restriksi_variabel(&kodes).await?,
        formularium_resep: resep.formularium as u8,
        // Diagnosis episode dan DPJP dibaca dari episode pelayanan; keduanya disambungkan
        // bersama modul `pelayanan` (F4-05). Selama itu daftarnya kosong.
        diagnosis: Vec::new(),
        dpjp: dpjp(resep).await?,
        asal_resep_sah: ASAL_RESEP_SAH.iter().map(|s| s.to_string()).collect(),
        usia_pasien: usia_pasien(resep).await?,
        jenis_kelamin_pasien: jenis_kelamin_pasien(resep).await?,
        restriksi_dimensi: restriksi_dimensi(&kodes).await?,
    })
}

fn item_resep(i: &ResepItem) -> ItemResep {
    ItemResep {
        id: i.id,
        nama: i.nama_barang.clone(),
        kode_barang: i.kode_barang.clone(),
        ruang_id: i.ruang_id.unwrap_or(0),
        qty: i.qty.to_f64().unwrap_or(0.0),
        satuan: i.satuan.clone().unwrap_or_default(),
        asal_resep: i.asal_resep.clone(),
        sisa_layanan: i.sisa_layanan_qty.as_ref().and_then(|v| v.to_f64()),
    }
}

/// Restriksi hari aktif per kode barang.
async fn restriksi_hari(kodes: &Vec<String>) -> laravel::Result<BTreeMap<String, Vec<i32>>> {
    let baris = RestriksiHari::query()
        .filter(RestriksiHari::aktif.eq(true) & RestriksiHari::kode_barang.is_in(kodes))
        .get()
        .await?;
    let mut hasil: BTreeMap<String, Vec<i32>> = BTreeMap::new();
    for b in baris {
        hasil.entry(b.kode_barang).or_default().push(b.hari);
    }
    Ok(hasil)
}

/// Restriksi variabel aktif per kode barang.
async fn restriksi_variabel(kodes: &Vec<String>) -> laravel::Result<BTreeMap<String, SyaratVariabel>> {
    let baris = RestriksiVariabel::query()
        .filter(RestriksiVariabel::aktif.eq(true) & RestriksiVariabel::kode_barang.is_in(kodes))
        .get()
        .await?;
    let mut hasil: BTreeMap<String, SyaratVariabel> = BTreeMap::new();
    for b in baris {
        let syarat = SyaratVariabel {
            formularium: b.formularium.map(|v| v as u8),
            diagnosis: kode_json(b.diagnosis),
            dpjp: kode_json(b.dpjp),
        };
        if syarat.formularium.is_some() || !syarat.diagnosis.is_empty() || !syarat.dpjp.is_empty() {
            hasil.insert(b.kode_barang, syarat);
        }
    }
    Ok(hasil)
}

/// Restriksi dimensi aktif per kode barang; beberapa aturan bergabung menjadi satu syarat.
async fn restriksi_dimensi(kodes: &Vec<String>) -> laravel::Result<BTreeMap<String, SyaratDimensi>> {
    let baris = RestriksiDimensi::query()
        .filter(RestriksiDimensi::aktif.eq(true) & RestriksiDimensi::kode_barang.is_in(kodes))
        .get()
        .await?;
    let mut hasil: BTreeMap<String, SyaratDimensi> = BTreeMap::new();
    for b in baris {
        let syarat = hasil.entry(b.kode_barang).or_default();
        if b.jenis_kelamin.is_some() {
            syarat.jenis_kelamin = b.jenis_kelamin;
        }
        if b.usia_min.is_some() {
            syarat.usia_min = b.usia_min;
        }
        if b.usia_max.is_some() {
            syarat.usia_max = b.usia_max;
        }
    }
    Ok(hasil)
}

/// Daftar kode dari kolom JSON; nilai bukan daftar diabaikan.
fn kode_json(nilai: Option<Value>) -> Vec<String> {
    nilai
        .and_then(|v| v.as_array().map(|a| a.to_owned()))
        .unwrap_or_default()
        .iter()
        .filter_map(|e| e.as_str().map(str::to_owned))
        .collect()
}

/// Kode dokter penanggung jawab dari master sdm.
async fn dpjp(resep: &Resep) -> laravel::Result<Vec<String>> {
    let Some(dokter_id) = resep.dokter_id else {
        return Ok(Vec::new());
    };
    let Some(kode) = crate::modules::sdm_payroll::Dokter::find(dokter_id)
        .await?
        .and_then(|d| d.kode)
    else {
        return Ok(Vec::new());
    };
    Ok(vec![kode])
}

/// Usia pasien penerima resep dalam tahun penuh.
async fn usia_pasien(resep: &Resep) -> laravel::Result<Option<i32>> {
    let Some(pasien) = pasien_resep(resep).await? else {
        return Ok(None);
    };
    let Some(lahir) = pasien.tanggal_lahir else {
        return Ok(None);
    };
    let tindakan = tanggal(resep.tanggal)?;
    let usia = lahir
        .until(tindakan)
        .map_err(|e| laravel::Error::msg(e.to_string()))?
        .get_years();
    Ok(Some(usia as i32))
}

/// Jenis kelamin pasien: L atau P.
async fn jenis_kelamin_pasien(resep: &Resep) -> laravel::Result<Option<String>> {
    Ok(pasien_resep(resep).await?.and_then(|p| p.jenis_kelamin))
}

/// Pasien penerima resep.
async fn pasien_resep(resep: &Resep) -> laravel::Result<Option<crate::modules::pasien::Pasien>> {
    match resep.pasien_id {
        Some(id) => Ok(crate::modules::pasien::Pasien::find(id).await?),
        None => Ok(None),
    }
}

/// Pengenal episode satu resep, mis. `pendaftaran:12`; dipakai jejak audit bypass.
pub fn episode_ref(resep: &Resep) -> String {
    format!("{}:{}", resep.episode_type, resep.episode_id.unwrap_or(0))
}

/// Ringkasan satu temuan menjadi JSON untuk prop halaman dan rincian audit.
pub fn temuan_ke_json(temuan: &gerbang::Temuan) -> Value {
    serde_json::json!({
        "jenis": temuan.jenis.nilai(),
        "kode": temuan.jenis.kode(),
        "label": temuan.jenis.label(),
        "pesan": temuan.pesan,
        "context": temuan
            .konteks
            .iter()
            .map(|(k, v)| (k.to_string(), serde_json::Value::from(v.clone())))
            .collect::<serde_json::Map<String, serde_json::Value>>(),
        "bypassable": temuan.jenis.boleh_dilewati(),
    })
}
