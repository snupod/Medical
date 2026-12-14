//! Stok apotek dan stok terbuka (open stock).
//!
//! Titik kait: `stok_minimal` dan konversi satuan besar/sedang membaca master barang milik
//! modul `gudang`; selama belum tersambung, minimal dianggap 0 dan konversi 1 unit. Sumber
//! batch stok klinik kini tersambung lewat [`super::batch_gudang`], dan penambahan dari form
//! tetap dilayani.

use std::str::FromStr;

use jiff::civil::Date;
use laravel::model::create;
use serde::Serialize;
use serde_json::{Value, json};

use super::models::{StokApotek, StokTerbuka};

/// Konversi nominal masukan (f64) ke desimal kolom.
fn desimal(angka: f64) -> laravel::numeric::Decimal {
    laravel::numeric::Decimal::try_from(angka).unwrap_or_default()
}
use super::pengurang;

/// Masukan penambahan stok apotek; `expired` wajib karena sumber batch stok klinik belum
/// tersambung (titik kait modul `gudang`).
#[laravel::input]
#[validate(anyone)]
pub struct MasukanTambah {
    #[validate(required, max_length(100))]
    pub kode_obat: String,
    #[validate(required, max_length(191))]
    pub nama_obat: String,
    #[validate(required, min_value(1))]
    pub qty: i64,
    #[validate(required)]
    pub satuan: String,
    #[validate(required)]
    pub expired: Date,
}

/// Masukan stok terbuka baru.
#[derive(Clone)]
#[laravel::input]
#[validate(anyone)]
pub struct MasukanTerbuka {
    #[validate(required, max_length(100))]
    pub kode_obat: String,
    #[validate(required, max_length(191))]
    pub nama_obat: String,
    #[validate(required, min_value(0.0))]
    pub volume: f64,
    #[validate(required)]
    pub satuan: String,
}

/// Masukan pembaruan stok terbuka.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanTerbukaUbah {
    #[validate(required, min_value(0.0))]
    pub volume: f64,
    #[validate(required, min_value(0.0))]
    pub ukuran: f64,
    #[validate(required)]
    pub satuan: String,
    #[validate(required)]
    pub tanggal_kadaluarsa: Date,
}

/// Baris stok apotek pada prop halaman.
#[derive(Serialize)]
pub struct BarisStok {
    pub id: i64,
    pub kode_obat: String,
    pub nama_obat: String,
    pub qty: f64,
    pub satuan: String,
    pub expired: String,
    pub user_input: String,
}

/// Halaman stok apotek: seluruh baris batch dan stok klinik milik gudang.
pub async fn halaman() -> laravel::Result<(Vec<BarisStok>, Vec<Value>)> {
    let batch: Vec<StokApotek> = StokApotek::query()
        .order_by(StokApotek::id.desc())
        .limit(500)
        .get()
        .await?;
    let baris = batch
        .iter()
        .map(|s| BarisStok {
            id: s.id,
            kode_obat: s.kode_obat.clone(),
            nama_obat: s.nama_obat.clone(),
            qty: s.qty.to_f64().unwrap_or(0.0),
            satuan: s.satuan.clone(),
            expired: s.expired.to_string(),
            user_input: s.user_input.clone(),
        })
        .collect();
    Ok((baris, stok_klinik().await))
}

/// Obat tersedia untuk pemilih resep: batch stok diagregasi per nama+kode, qty dijumlahkan,
/// satuan diambil dari baris pertama. `limit` adalah batas baris batch dari pemanggil.
pub async fn tersedia(search: Option<&str>, limit: u64) -> laravel::Result<Vec<Value>> {
    let mut kueri = StokApotek::query().order_by(StokApotek::nama_obat);
    if let Some(kata) = search.map(str::trim).filter(|k| !k.is_empty()) {
        kueri = kueri.filter(StokApotek::nama_obat.like(format!("%{kata}%")));
    }
    let batch: Vec<StokApotek> = kueri.limit(limit).get().await?;

    let mut baris: Vec<Value> = Vec::new();
    for s in &batch {
        let qty = s.qty.to_f64().unwrap_or(0.0);
        if let Some(ada) = baris.iter_mut().find(|b| {
            b["kode_obat"].as_str() == Some(s.kode_obat.as_str())
                && b["nama_obat"].as_str() == Some(s.nama_obat.as_str())
        }) {
            let jumlah = ada["qty"].as_f64().unwrap_or(0.0) + qty;
            ada["qty"] = json!(jumlah);
        } else {
            baris.push(json!({
                "kode_obat": s.kode_obat,
                "nama_obat": s.nama_obat,
                "qty": qty,
                "satuan": s.satuan,
            }));
        }
    }

    Ok(baris)
}

/// Stok klinik yang bisa ditambah ke apotek: daftar obat klinik dari API publik modul
/// `gudang`; kosong bila `gudang` menolak (perilaku titik kait yang aman).
async fn stok_klinik() -> Vec<Value> {
    super::batch_gudang::prop_stok_klinik().await
}

/// Tambah batch stok apotek yang lahir dari pemotongan stok klinik (bukan form): pelakunya
/// "System", tanggal kedaluwarsa mengikuti batch gudang yang dipotong, dan mutasinya tetap
/// dicatat ledger seperti batch dari form.
pub async fn tambah_batch(
    kode_obat: &str,
    nama_obat: &str,
    qty: f64,
    satuan: &str,
    tanggal: Date,
) -> laravel::Result<StokApotek> {
    let baris = create!(StokApotek {
        kode_obat: kode_obat.to_owned(),
        nama_obat: nama_obat.to_owned(),
        qty: desimal(qty),
        satuan: satuan.to_owned(),
        expired: tanggal,
        user_input: "System".to_owned(),
    })
    .await?;
    catat_masuk(&baris, None).await?;
    Ok(baris)
}

/// Tambah stok apotek sebagai batch baru; catat ke ledger supaya perubahannya tertelusur.
pub async fn tambah(masukan: &MasukanTambah, petugas: Option<i64>) -> laravel::Result<()> {
    let baris = create!(StokApotek {
        kode_obat: masukan.kode_obat.clone(),
        nama_obat: masukan.nama_obat.clone(),
        qty: desimal(masukan.qty as f64),
        satuan: masukan.satuan.clone(),
        expired: masukan.expired,
        user_input: nama_petugas(petugas).await,
    })
    .await?;
    catat_masuk(&baris, petugas).await?;
    Ok(())
}

/// Ledger masuk untuk satu batch yang baru diterima.
async fn catat_masuk(baris: &StokApotek, petugas: Option<i64>) -> laravel::Result<()> {
    create!(super::models::StokMutasi {
        kode_obat: baris.kode_obat.clone(),
        batch: None,
        expired: Some(baris.expired.to_string()),
        tipe: "masuk".to_owned(),
        qty: baris.qty.clone(),
        satuan: Some(baris.satuan.clone()),
        qty_sebelum: laravel::numeric::Decimal::default(),
        qty_sesudah: baris.qty.clone(),
        referensi_tipe: Some("stok_apotek_batch".to_owned()),
        referensi_id: Some(baris.id),
        referensi_ref: Some(format!("stok_apoteks:{}", baris.id)),
        catatan: None,
        user_input: petugas,
    })
    .await?;
    Ok(())
}

/// Daftar stok terbuka terbaru.
pub async fn daftar_terbuka() -> laravel::Result<Vec<Value>> {
    let baris: Vec<StokTerbuka> = StokTerbuka::query().order_by(StokTerbuka::id.desc()).get().await?;
    Ok(baris
        .iter()
        .map(|s| {
            json!({
                "id": s.id, "kode_obat": s.kode_obat, "nama_obat": s.nama_obat,
                "volume": s.volume.to_f64().unwrap_or(0.0), "satuan": s.satuan, "ukuran": s.ukuran.to_f64().unwrap_or(0.0),
                "tanggal_kadaluarsa": s.tanggal_kadaluarsa.to_string(),
            })
        })
        .collect())
}

/// Buka satu obat: catat sebagai stok terbuka lalu potong satu unit batch FEFO.
pub async fn buka(masukan: &MasukanTerbuka, petugas: i64) -> laravel::Result<StokTerbuka> {
    let isi = masukan.clone();
    laravel::db::transaction(async move |_| {
        let terbuka = create!(StokTerbuka {
            kode_obat: isi.kode_obat.clone(),
            nama_obat: isi.nama_obat.clone(),
            volume: desimal(isi.volume),
            satuan: isi.satuan.clone(),
            ukuran: desimal(isi.volume),
            tanggal_kadaluarsa: Date::constant(2000, 1, 1),
        })
        .await?;
        let kebutuhan = pengurang::kebutuhan_dari(&[(isi.kode_obat.clone(), 1.0)]);
        let mutasi = pengurang::kurangi(&kebutuhan, "apotek_stok_terbuka", terbuka.id, &isi.kode_obat, petugas).await?;
        let mut diisi = terbuka;
        laravel::model::update!(diisi {
            tanggal_kadaluarsa: tanggal_kadaluarsa(&mutasi)?,
        })
        .await?;
        Ok(diisi)
    })
    .await
}

/// Perbarui satu stok terbuka.
pub async fn perbarui(id: i64, masukan: &MasukanTerbukaUbah) -> laravel::Result<()> {
    let mut baris = cari_terbuka(id).await?;
    laravel::model::update!(baris {
        volume: desimal(masukan.volume),
        ukuran: desimal(masukan.ukuran),
        satuan: masukan.satuan.clone(),
        tanggal_kadaluarsa: masukan.tanggal_kadaluarsa,
    })
    .await?;
    Ok(())
}

/// Isi ulang satu stok terbuka dari batch FEFO; volume kembali ke ukuran penuhnya.
pub async fn isi_ulang(id: i64, petugas: i64) -> laravel::Result<Option<Value>> {
    let terbuka = cari_terbuka(id).await?;
    if pengurang::saldo_satu(&terbuka.kode_obat).await? < 1.0 {
        let mut kosong = terbuka;
        laravel::model::update!(kosong {
            volume: laravel::numeric::Decimal::default()
        })
        .await?;
        return Ok(Some(json!({
            "status": "warning",
            "message": "Stok obat habis. Volume diset ke 0.",
        })));
    }
    let kebutuhan = pengurang::kebutuhan_dari(&[(terbuka.kode_obat.clone(), 1.0)]);
    let mutasi = pengurang::kurangi(&kebutuhan, "apotek_stok_terbuka", id, &terbuka.kode_obat, petugas).await?;
    let mut diisi = terbuka;
    laravel::model::update!(diisi {
        volume: diisi.ukuran.clone(),
        tanggal_kadaluarsa: tanggal_kadaluarsa(&mutasi)?,
    })
    .await?;
    Ok(None)
}

/// Hapus satu stok terbuka.
pub async fn hapus(id: i64) -> laravel::Result<()> {
    let terbuka = cari_terbuka(id).await?;
    terbuka.delete().await?;
    Ok(())
}

/// Tanggal kedaluwarsa batch yang dipotong pada mutasi terbaru.
fn tanggal_kadaluarsa(mutasi: &[super::models::StokMutasi]) -> laravel::Result<Date> {
    let teks = mutasi
        .first()
        .and_then(|m| m.expired.clone())
        .unwrap_or_else(|| "2000-01-01".to_owned());
    Date::from_str(&teks).map_err(|e| laravel::Error::msg(e.to_string()))
}

/// Stok terbuka `id`.
async fn cari_terbuka(id: i64) -> laravel::Result<StokTerbuka> {
    StokTerbuka::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Stok terbuka tidak ditemukan."))
}

/// Nama petugas dari akunnya; tanpa akun menjadi "System" seperti lama.
async fn nama_petugas(petugas: Option<i64>) -> String {
    match petugas {
        Some(id) => match crate::modules::akses::User::find(id).await {
            Ok(Some(pengguna)) => pengguna.name,
            _ => "System".to_owned(),
        },
        None => "System".to_owned(),
    }
}
