//! Data master yang dibaca modul lain: prop `tindakanTambahan` halaman pembayaran kasir dan
//! prop `group_lab` formulir order laboratorium. Tabel-tabel ini milik modul `master`; modul
//! lain membacanya hanya lewat fungsi publik di sini.

use serde_json::{Value, json};

use super::models::{GroupLab, GroupLabItem, KategoriTindakan, Tindakan};

/// Satu kategori tindakan pada prop `perawatan_kategori` (bentuk lama: `id` dan `nama`).
#[derive(serde::Serialize)]
pub struct BarisKategori {
    pub id: i64,
    pub nama: String,
}

/// Satu tindakan pada prop `perawatan_tindakan`. `kategori` berisi id kategorinya seperti
/// pemilih halaman lama yang mencocokkan `perawatan_kategori_id` dengan id kategori.
#[derive(serde::Serialize)]
pub struct BarisTindakan {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub kategori: Option<i64>,
    pub tarif_perawat: f64,
    pub tarif_dokter: f64,
}

/// Daftar kategori tindakan untuk dropdown halaman pembayaran kasir: `[{id, nama}]`.
pub async fn daftar_kategori_tindakan() -> laravel::Result<serde_json::Value> {
    let baris: Vec<KategoriTindakan> = KategoriTindakan::query().order_by(KategoriTindakan::nama).get().await?;
    let isi: Vec<BarisKategori> = baris
        .iter()
        .map(|k| BarisKategori {
            id: k.id,
            nama: k.nama.clone(),
        })
        .collect();

    serde_json::to_value(&isi).map_err(|e| laravel::Error::msg(e.to_string()))
}

/// Daftar tindakan untuk halaman pembayaran kasir:
/// `[{id, nama, kategori, tarif_perawat, tarif_dokter}]`.
pub async fn daftar_tindakan() -> laravel::Result<serde_json::Value> {
    let baris: Vec<Tindakan> = Tindakan::query().order_by(Tindakan::nama).get().await?;
    let isi: Vec<BarisTindakan> = baris
        .iter()
        .map(|t| BarisTindakan {
            id: t.id,
            kode: t.kode.clone(),
            nama: t.nama.clone(),
            kategori: t.kategori_id,
            tarif_perawat: t.tarif_perawat.to_f64().unwrap_or(0.0),
            tarif_dokter: t.tarif_dokter.to_f64().unwrap_or(0.0),
        })
        .collect();

    serde_json::to_value(&isi).map_err(|e| laravel::Error::msg(e.to_string()))
}

/// Prop `tindakanTambahan` halaman pembayaran kasir, bentuknya sama dengan lama:
/// `{"perawatan_kategori": [...], "perawatan_tindakan": [...]}`. Dua kueri.
pub async fn tindakan_tambahan() -> laravel::Result<Value> {
    Ok(json!({
        "perawatan_kategori": daftar_kategori_tindakan().await?,
        "perawatan_tindakan": daftar_tindakan().await?,
    }))
}

/// Satu group lab beserta urutan itemnya; `parameter_id` menunjuk parameter milik modul
/// `penunjang`, yang dilengkapinya sendiri dari modelnya. Bentuk ini dibaca modul `penunjang`
/// untuk prop `group_lab` formulir order laboratorium.
#[derive(serde::Serialize)]
pub struct BarisGroupLab {
    pub id: i64,
    pub nama: String,
    pub items: Vec<ItemGroupLab>,
}

/// Satu item group lab: parameter yang dirujuk item itu, berurutan.
#[derive(serde::Serialize)]
pub struct ItemGroupLab {
    pub id: i64,
    pub urutan: i16,
    pub parameter_id: i64,
}

/// Daftar group lab beserta itemnya, diurut nama lalu urutan item; dua kueri berapa pun
/// groupnya. Dibaca modul `penunjang` untuk prop `group_lab` formulir order laboratorium; modul
/// itu melengkapi rincian parameter dari tabel miliknya sendiri.
pub async fn daftar_group_lab() -> laravel::Result<serde_json::Value> {
    let groups: Vec<GroupLab> = GroupLab::query().order_by(GroupLab::nama).get().await?;
    if groups.is_empty() {
        return Ok(json!([]));
    }
    let ids: Vec<i64> = groups.iter().map(|g| g.id).collect();
    let items: Vec<GroupLabItem> = GroupLabItem::query()
        .filter(GroupLabItem::group_id.is_in(&ids))
        .order_by(GroupLabItem::urutan)
        .order_by(GroupLabItem::id)
        .get()
        .await?;

    let isi: Vec<BarisGroupLab> = groups
        .iter()
        .map(|g| BarisGroupLab {
            id: g.id,
            nama: g.nama.clone(),
            items: items
                .iter()
                .filter(|i| i.group_id == g.id)
                .map(|i| ItemGroupLab {
                    id: i.id,
                    urutan: i.urutan,
                    parameter_id: i.parameter_id,
                })
                .collect(),
        })
        .collect();

    serde_json::to_value(&isi).map_err(|e| laravel::Error::msg(e.to_string()))
}
