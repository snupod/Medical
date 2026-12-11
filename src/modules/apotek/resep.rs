//! Aksi resep: menulis draf, membaca daftar/detail, dan membatalkan.

use jiff::civil::Date;
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use serde::Serialize;
use serde_json::{Value, json};

use crate::kernel::galat::{Galat, JenisGalat};

use super::domain::gerbang;
use super::models::{AuditBypass, Resep, ResepItem};
use super::pengurang;
use super::penyusun;

/// Konversi nominal masukan (f64) ke desimal kolom.
fn desimal(angka: f64) -> laravel::numeric::Decimal {
    laravel::numeric::Decimal::try_from(angka).unwrap_or_default()
}

/// Satu baris item pada form resep.
#[laravel::input]
#[validate(anyone)]
#[derive(Clone)]
pub struct ItemMasukan {
    #[validate(required, max_length(100))]
    pub kode_barang: String,
    #[validate(required, max_length(191))]
    pub nama_barang: String,
    #[validate(required, min_value(0.0001), max_value(999999.0))]
    pub qty: f64,
    pub satuan: Option<String>,
    pub ruang_id: Option<i64>,
    pub asal_resep: Option<String>,
    pub sisa_layanan_qty: Option<f64>,
    #[validate(max_length(1000))]
    pub instruksi: Option<String>,
    #[validate(max_length(191))]
    pub signa: Option<String>,
}

/// Masukan form resep baru; bentuknya sama dengan `SimpanResepRequest` lama.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    pub pendaftaran_id: Option<i64>,
    #[validate(required, exists(crate::modules::pasien::Pasien::id))]
    pub pasien_id: i64,
    pub dokter_id: Option<i64>,
    #[validate(required)]
    pub tanggal: Date,
    #[validate(required, min_value(1), max_value(3))]
    pub formularium: i32,
    #[validate(required, min_items(1), max_items(100))]
    pub items: Vec<ItemMasukan>,
}

/// Baris daftar resep pada prop halaman.
#[derive(Serialize)]
pub struct BarisResep {
    pub id: i64,
    pub episode_type: String,
    pub episode_id: Option<i64>,
    pub status: String,
    pub formularium: i32,
    pub tanggal: String,
    pub pasien: Option<Value>,
    pub jumlah_item: i64,
}

/// Masukan pembatalan resep; catatan wajib karena menjadi alasan pada ledger.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanBatal {
    #[validate(required, min_length(5), max_length(1000))]
    pub catatan: String,
}

/// Simpan resep sebagai draf beserta itemnya dalam satu transaksi.
pub async fn tulis(input: Masukan, dibuat_oleh: i64) -> laravel::Result<Resep> {
    let items = input.items.clone();
    let pasien_id = input.pasien_id;
    let pendaftaran_id = input.pendaftaran_id;
    let dokter_id = input.dokter_id;
    let tanggal = input.tanggal;
    let formularium = input.formularium;
    let resep = laravel::db::transaction(async move |_| {
        let resep = create!(Resep {
            episode_type: "pendaftaran".to_owned(),
            episode_id: pendaftaran_id,
            pasien_id: Some(pasien_id),
            pendaftaran_id,
            dokter_id,
            tanggal: tengah_malam(tanggal)?,
            formularium,
            status: "draf".to_owned(),
            dibuat_oleh: Some(dibuat_oleh),
        })
        .await?;
        for item in &items {
            create!(ResepItem {
                apotek_resep_id: resep.id,
                kode_barang: item.kode_barang.clone(),
                nama_barang: item.nama_barang.clone(),
                qty: desimal(item.qty),
                satuan: item.satuan.clone(),
                ruang_id: item.ruang_id,
                asal_resep: item.asal_resep.clone(),
                sisa_layanan_qty: item.sisa_layanan_qty.map(desimal),
                instruksi: item.instruksi.clone(),
                signa: item.signa.clone(),
            })
            .await?;
        }
        Ok(resep)
    })
    .await?;
    Ok(resep)
}

/// Tanggal pilihan form menjadi waktu tengah malam UTC pada kolom `date_time`.
fn tengah_malam(tanggal: Date) -> laravel::Result<laravel::time::Timestamp> {
    Ok(tanggal
        .to_datetime(jiff::civil::time(0, 0, 0, 0))
        .in_tz("UTC")
        .map_err(|e| laravel::Error::msg(e.to_string()))?
        .timestamp())
}

/// Daftar resep berpaginasi dengan jumlah itemnya; dua kueri berapa pun isinya.
pub async fn daftar(status: Option<String>) -> laravel::Result<Paginator<BarisResep>> {
    let mut cari = Resep::query().order_by(Resep::id.desc());
    if let Some(status) = status.filter(|s| !s.is_empty()) {
        cari = cari.filter(Resep::status.eq(status));
    }
    let halaman = cari.paginate(25).await?;
    let id_kumpulan: Vec<i64> = halaman.items().iter().map(|r| r.id).collect();
    let jumlah = jumlah_item(&id_kumpulan).await?;
    let pasien = nama_pasien(halaman.items()).await?;

    Ok(halaman.map(|r| {
        let pasien_id = r.pasien_id;
        BarisResep {
            id: r.id,
            episode_type: r.episode_type.clone(),
            episode_id: r.episode_id,
            status: r.status.clone(),
            formularium: r.formularium,
            tanggal: r.tanggal.to_string(),
            pasien: pasien_id.and_then(|id| pasien.get(&id).cloned()),
            jumlah_item: jumlah.get(&r.id).copied().unwrap_or(0),
        }
    }))
}

/// Jumlah item resep per id; satu kueri.
async fn jumlah_item(ids: &[i64]) -> laravel::Result<std::collections::BTreeMap<i64, i64>> {
    if ids.is_empty() {
        return Ok(Default::default());
    }
    let baris = laravel::db::table("apotek_resep_items")
        .select(["apotek_resep_id"])
        .filter(laravel::db::col("apotek_resep_id").is_in(ids.to_vec()))
        .get::<i64>()
        .await?;
    let mut hasil = std::collections::BTreeMap::new();
    for id in baris {
        *hasil.entry(id).or_default() += 1;
    }
    Ok(hasil)
}

/// Nama pasien per id untuk daftar; satu kueri lewat modul pasien.
async fn nama_pasien(reseps: &[Resep]) -> laravel::Result<std::collections::BTreeMap<i64, Value>> {
    let id: Vec<i64> = reseps.iter().filter_map(|r| r.pasien_id).collect();
    if id.is_empty() {
        return Ok(Default::default());
    }
    let baris = crate::modules::pasien::Pasien::query()
        .filter(crate::modules::pasien::Pasien::id.is_in(&id))
        .get()
        .await?;
    Ok(baris
        .into_iter()
        .map(|p| (p.id, json!({ "id": p.id, "nama": p.nama, "no_rm": p.no_rm })))
        .collect())
}

/// Detail satu resep beserta temuan gerbang dan audit bypass-nya; tanpa mengubah apa pun.
pub async fn detail(resep_id: i64, tanggal_pulang: Option<Date>) -> laravel::Result<Value> {
    let resep = Resep::find(resep_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Resep tidak ditemukan."))?;
    let konteks = penyusun::untuk_resep(&resep, tanggal_pulang).await?;
    let hasil = gerbang::periksa(&konteks);
    let pasien = pasien_resep(&resep).await?;

    Ok(json!({
        "id": resep.id,
        "episode_type": resep.episode_type,
        "episode_id": resep.episode_id,
        "status": resep.status,
        "formularium": resep.formularium,
        "tanggal": resep.tanggal.to_string(),
        "pasien": pasien.map(|p| json!({ "id": p.id, "nama": p.nama, "no_rm": p.no_rm })),
        "items": item_json(resep_id).await?,
        "temuan": hasil.temuan.iter().map(penyusun::temuan_ke_json).collect::<Vec<_>>(),
        "auditBypass": audit_json(resep_id).await?,
        "sudahMempotongStok": pengurang::sudah_mempotong("apotek_resep", resep_id).await?,
    }))
}

/// Item satu resep sebagai JSON.
async fn item_json(resep_id: i64) -> laravel::Result<Vec<Value>> {
    Ok(ResepItem::query()
        .filter(ResepItem::apotek_resep_id.eq(resep_id))
        .order_by(ResepItem::id)
        .get()
        .await?
        .iter()
        .map(|i| {
            json!({
                "id": i.id,
                "kode_barang": i.kode_barang,
                "nama_barang": i.nama_barang,
                "qty": i.qty.to_f64().unwrap_or(0.0),
                "satuan": i.satuan,
                "ruang_id": i.ruang_id,
                "asal_resep": i.asal_resep,
                "sisa_layanan_qty": i.sisa_layanan_qty.as_ref().and_then(|v| v.to_f64()),
                "instruksi": i.instruksi,
                "signa": i.signa,
            })
        })
        .collect())
}

/// Riwayat audit bypass satu episode.
async fn audit_json(resep_id: i64) -> laravel::Result<Vec<Value>> {
    let resep = Resep::find(resep_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Resep tidak ditemukan."))?;
    let episode = penyusun::episode_ref(&resep);
    Ok(AuditBypass::query()
        .filter(AuditBypass::episode_ref.eq(episode))
        .order_by(AuditBypass::id.desc())
        .get()
        .await?
        .iter()
        .map(|a| {
            json!({
                "jenis": a.jenis_pelanggaran,
                "kode_barang": a.kode_barang,
                "nama_barang": a.nama_barang,
                "alasan": a.alasan,
                "disetujui_oleh": a.disetujui_oleh,
                "pada": a.disetujui_pada.map(|t| t.to_string()),
            })
        })
        .collect())
}

/// Batalkan resep dan kembalikan stok bila sudah pernah diserahkan (perilaku `PembatalResep`).
pub async fn batalkan(resep_id: i64, petugas: i64, catatan: &str) -> laravel::Result<usize> {
    let resep = Resep::find(resep_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Resep tidak ditemukan."))?;
    if resep.status == "dibatalkan" {
        return Err(Galat::baru(
            JenisGalat::AturanBisnis,
            "Resep berstatus 'dibatalkan' tidak dapat diproses lebih lanjut.",
        )
        .into());
    }
    let mut dibatalkan = resep.clone();
    update!(dibatalkan {
        status: "dibatalkan".to_owned()
    })
    .await?;

    let dikembalikan = pengurang::kembalikan("apotek_resep", resep_id, petugas, catatan).await?;
    Ok(dikembalikan.len())
}

/// Pasien satu resep; dipakai halaman dan pesan.
pub async fn pasien_resep(resep: &Resep) -> laravel::Result<Option<crate::modules::pasien::Pasien>> {
    match resep.pasien_id {
        Some(id) => Ok(crate::modules::pasien::Pasien::find(id).await?),
        None => Ok(None),
    }
}
