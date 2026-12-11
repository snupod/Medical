//! Sumber batch stok klinik untuk apotek: daftar obat dan pengambilan batch FEFO dari tabel
//! `stok_obat_klinik` milik modul `gudang`.
//!
//! Perilaku `Stok_Apotek_Controller` aplikasi lama: halaman stok apotek menyertakan daftar
//! obat klinik yang tersedia (jumlah per kode), dan penambahan stok memotong batch gudang
//! urut kedaluwarsa terdekat lebih dulu (FEFO). Aplikasi lama membacanya langsung dari tabel
//! gudang karena satu database; v2 juga satu database, jadi sambungannya lewat API publik
//! modul `gudang` di `stok_klinik`, bukan HTTP ber-kunci `GUDANG_API_KEY` (jalur HTTP hanya
//! untuk instalasi terpisah, dan tidak dipakai halaman ini di aplikasi lama).
//!
//! Tanggal kedaluwarsa batch yang lahir di stok apotek **dihitung dari data batch** (`expired`
//! pada baris gudang yang dipotong), bukan dari form; `stok_minimal` master barang tetap
//! dianggap 0 sesuai catatan #011.

use std::str::FromStr;

use jiff::civil::Date;
use laravel::db::col;
use serde_json::{Value, json};

use super::models::StokApotek;
use crate::modules::gudang::BarisObatKlinik;

/// Daftar obat klinik yang masih ada stoknya (jumlah per kode > 0), urut nama; satu kueri
/// berapa pun batchnya. Aneh bila modul `gudang` menolak; galatnya diteruskan.
pub async fn daftar_obat_tersedia() -> laravel::Result<Vec<BarisObatKlinik>> {
    crate::modules::gudang::stok_klinik_tersedia().await
}

/// Batch FEFO satu kode di stok klinik (kedaluwarsa terdekat, lalu kedatangan terdahulu);
/// bentuk batchnya milik modul `gudang`.
async fn batch_fefo(kode: &str) -> laravel::Result<Vec<crate::modules::gudang::BatchStokKlinik>> {
    crate::modules::gudang::stok_klinik_batch(kode).await
}

/// Jumlah total stok klinik satu kode; 0 bila tidak ada.
pub async fn total_stok(kode: &str) -> laravel::Result<i64> {
    crate::modules::gudang::stok_klinik_total(kode).await
}

/// Ambil `qty` unit `kode_obat` dari stok klinik FEFO dan kembalikan baris batch apotek yang
/// lahir: satu batch gudang bisa melahirkan lebih dari satu baris bila harus memotong dua
/// batch. Galat 422 bila stok tidak mencukupi, pesannya seperti lama. Setiap pemotongan
/// dicatat modul `gudang` pada jejak penyesuaiannya.
///
/// Tanggal kedaluwarsa tiap baris hasil mengikuti `expired` batch yang dipotong; batch gudang
/// tanpa tanggal kedaluwarsa (kolomnya boleh kosong) mewarisi tanggal batch FEFO terdekat
/// yang lain, dan bila semuanya kosong memakai hari ini.
pub async fn ambil_dari_gudang(
    kode_obat: &str,
    nama_obat: &str,
    qty: i64,
    satuan: &str,
    hari: Date,
) -> laravel::Result<Vec<StokApotek>> {
    let baris = batch_fefo(kode_obat).await?;
    let tersedia: i64 = baris.iter().map(|b| b.qty).sum();
    if tersedia < qty {
        return Err(laravel::abort_with(
            422,
            format!("Stok tidak mencukupi. Tersedia: {tersedia}, Diminta: {qty}"),
        ));
    }

    let mut sisa = qty;
    let mut lahir = Vec::new();
    let mut tanggal: Option<String> = baris.iter().filter_map(|b| b.expired.clone()).min();
    for batch in &baris {
        if sisa <= 0 {
            break;
        }
        if batch.qty <= 0 {
            continue;
        }
        let diambil = batch.qty.min(sisa);
        crate::modules::gudang::potong_stok_klinik(batch.id, diambil).await?;
        sisa -= diambil;
        if let Some(expired) = &batch.expired {
            tanggal = Some(expired.clone());
        }
        lahir.push((diambil, tanggal.clone().unwrap_or_else(|| hari.to_string())));
    }

    let mut hasil = Vec::new();
    for (diambil, expired) in lahir {
        let tanggal = Date::from_str(&expired).map_err(|e| laravel::Error::msg(e.to_string()))?;
        let baris = super::stok::tambah_batch(kode_obat, nama_obat, diambil as f64, satuan, tanggal).await?;
        hasil.push(baris);
    }

    Ok(hasil)
}

/// Prop `stok_obat_klinik` untuk halaman stok apotek; kosong bila modul `gudang` belum
/// terdaftar (bukan galat, seperti titik kait lain).
pub async fn prop_stok_klinik() -> Vec<Value> {
    match daftar_obat_tersedia().await {
        Ok(baris) => baris
            .iter()
            .map(|b| {
                json!({
                    "kode_obat_alkes": b.kode_obat_alkes,
                    "nama_obat_alkes": b.nama_obat_alkes,
                    "total_stok": b.total_stok,
                    "satuan": b.satuan,
                    "satuan_kecil": b.satuan_kecil,
                    "satuan_sedang": b.satuan_sedang,
                    "satuan_besar": b.satuan_besar,
                })
            })
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// Penghitung batch untuk pemeriksaan (test dan pengukuran kueri).
pub async fn banyak_batch_klinik(kode: &str) -> laravel::Result<i64> {
    Ok(laravel::db::table(crate::modules::gudang::TABEL_STOK_OBAT_KLINIK)
        .filter(col("kode_obat_alkes").eq(kode))
        .count()
        .await? as i64)
}
