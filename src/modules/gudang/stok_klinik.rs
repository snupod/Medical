//! API publik modul `gudang` untuk stok obat klinik: daftar obat tersedia, batch FEFO satu
//! kode, total stok, dan pemotongan batch.
//!
//! Dipakai modul `apotek` untuk menyambung sumber batch stok kliniknya (perilaku halaman stok
//! apotek lama yang membaca langsung tabel ini karena satu database). Pemotongan dicatat pada
//! jejak penyesuaian seperti penyesuaian manual, dengan pelaku "System" karena berasal dari
//! kait antarmodul, bukan form.

use std::collections::BTreeMap;

use laravel::model::{create, update};

use super::models::{DaftarBarang, StokObatKlinik, StokPenyesuaian};

/// Nama tabel stok obat klinik; dibaca modul lain untuk pemeriksaan.
pub const TABEL_STOK_OBAT_KLINIK: &str = "stok_obat_klinik";

/// Satu obat klinik yang masih ada stoknya, bentuk prop daftar pilihan modul `apotek`.
#[derive(serde::Serialize)]
pub struct BarisObatKlinik {
    pub kode_obat_alkes: String,
    pub nama_obat_alkes: String,
    pub total_stok: i64,
    pub satuan: Option<String>,
    pub satuan_kecil: Option<String>,
    pub satuan_sedang: Option<String>,
    pub satuan_besar: Option<String>,
}

/// Satu batch stok klinik; `expired` teks `YYYY-MM-DD` bisa kosong seperti tabelnya.
#[derive(Clone, Debug)]
pub struct BatchStokKlinik {
    pub id: i64,
    pub expired: Option<String>,
    pub qty: i64,
}

/// Daftar obat klinik yang masih ada stoknya (jumlah per kode > 0), urut nama; satu kueri
/// berapa pun batchnya, dikelompokkan di memori. Satuannya dibaca dari daftar barang master
/// karena tabel stok kliniknya tidak menyimpan kolom satuan.
pub async fn stok_klinik_tersedia() -> laravel::Result<Vec<BarisObatKlinik>> {
    let baris: Vec<StokObatKlinik> = StokObatKlinik::query().order_by(StokObatKlinik::id).get().await?;
    let mut kelompok: BTreeMap<String, (String, i64)> = BTreeMap::new();
    for baris in baris {
        let jumlah: i64 = baris.qty.trim().parse().unwrap_or(0);
        if jumlah <= 0 {
            continue;
        }
        let masuk = kelompok
            .entry(baris.kode_obat_alkes.clone())
            .or_insert_with(|| (baris.nama_obat_alkes.clone(), 0));
        masuk.1 += jumlah;
    }

    let kode: Vec<String> = kelompok.keys().cloned().collect();
    let master: BTreeMap<String, DaftarBarang> = if kode.is_empty() {
        Default::default()
    } else {
        DaftarBarang::query()
            .filter(DaftarBarang::kode.is_in(&kode))
            .get()
            .await?
            .into_iter()
            .map(|b| (b.kode.clone().unwrap_or_default(), b))
            .collect()
    };

    Ok(kelompok
        .into_iter()
        .map(|(kode, (nama, total))| {
            let barang = master.get(&kode);
            BarisObatKlinik {
                kode_obat_alkes: kode,
                nama_obat_alkes: nama,
                total_stok: total,
                satuan: barang.and_then(|b| b.satuan.clone()),
                satuan_kecil: barang.and_then(|b| b.satuan_kecil.clone()),
                satuan_sedang: barang.and_then(|b| b.satuan_sedang.clone()),
                satuan_besar: barang.and_then(|b| b.satuan_besar.clone()),
            }
        })
        .collect())
}

/// Batch satu kode stok klinik, urut FEFO: kedaluwarsa terdekat lebih dulu (teks ISO urut
/// leksikal), yang tanpa tanggal di belakangnya; kedatangan lebih dahulu jadi kunci kedua.
pub async fn stok_klinik_batch(kode: &str) -> laravel::Result<Vec<BatchStokKlinik>> {
    let baris: Vec<StokObatKlinik> = StokObatKlinik::query()
        .filter(StokObatKlinik::kode_obat_alkes.eq(kode))
        .order_by(StokObatKlinik::id)
        .get()
        .await?;
    let mut batch: Vec<BatchStokKlinik> = baris
        .iter()
        .filter_map(|b| {
            let jumlah: i64 = b.qty.trim().parse().ok()?;
            Some(BatchStokKlinik {
                id: b.id,
                expired: b.expired.clone(),
                qty: jumlah,
            })
        })
        .collect();
    batch.sort_by(|a, b| {
        (a.expired.is_none(), a.expired.clone().unwrap_or_default())
            .cmp(&(b.expired.is_none(), b.expired.clone().unwrap_or_default()))
    });
    Ok(batch)
}

/// Jumlah total stok klinik satu kode; 0 bila tidak ada.
pub async fn stok_klinik_total(kode: &str) -> laravel::Result<i64> {
    let batch = stok_klinik_batch(kode).await?;
    Ok(batch.iter().map(|b| b.qty).sum())
}

/// Potong `qty` unit dari satu batch stok klinik dan catat jejak penyesuaiannya.
///
/// Dipanggil modul `apotek` saat stok apotek lahir dari batch klinik; idempoten pada barisnya
/// sendiri karena kuantitas yang dipotong sudah dihitung pemanggil (FEFO per batch).
pub async fn potong_stok_klinik(id: i64, qty: i64) -> laravel::Result<()> {
    let Some(mut baris) = StokObatKlinik::find(id).await? else {
        return Err(laravel::abort_with(422, "Batch stok klinik tidak ditemukan."));
    };
    let sebelum: i64 = baris.qty.trim().parse().unwrap_or(0);
    let sesudah = sebelum - qty;
    update!(baris {
        qty: sesudah.to_string()
    })
    .await?;

    create!(StokPenyesuaian {
        user_input: Some("System".to_owned()),
        kode_obat: baris.kode_obat_alkes.clone(),
        nama_obat: baris.nama_obat_alkes.clone(),
        qty_sebelum: sebelum.to_string(),
        qty_mutasi: qty.to_string(),
        qty_sesudah: sesudah.to_string(),
        jenis_penyesuaian: "PENYESUAIAN KELUAR".to_owned(),
        jenis_gudang: Some("klinik".to_owned()),
        alasan: "Pemindahan stok klinik ke apotek".to_owned(),
        user_input_name: "System".to_owned(),
    })
    .await?;

    Ok(())
}
