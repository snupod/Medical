//! Pengurangan stok apotek: FEFO dengan kunci baris dan ledger yang tidak pernah diubah.
//!
//! Perilaku `PengurangStokApotek` dan `PenyerahObat::kembalikan` aplikasi lama: batch paling
//! cepat kedaluwarsa dipakai lebih dulu, tiap batch dikurangi dengan pernyataan bersyarat, dan
//! setiap perubahan menjadi baris ledger `apotek_stok_mutasi`.

use std::collections::BTreeMap;

use jiff::civil::Date;
use laravel::db::{self, col};
use laravel::model::create;
use laravel::numeric::Decimal;

/// Konversi nominal hitung (f64) ke desimal kolom.
fn desimal(angka: f64) -> Decimal {
    Decimal::try_from(angka).unwrap_or_default()
}

use crate::kernel::galat::{Galat, JenisGalat};

use super::domain::gerbang;
use super::models::{ResepItem, StokMutasi};

/// Serahkan obat satu resep: potong stok FEFO dengan rujukan `apotek_resep`
/// (perilaku `PenyerahObat::serahkan`); kembalikan banyaknya baris ledger yang lahir.
pub async fn serahkan_resep(resep_id: i64, petugas: i64) -> laravel::Result<usize> {
    let items: Vec<ResepItem> = ResepItem::query()
        .filter(ResepItem::apotek_resep_id.eq(resep_id))
        .get()
        .await?;
    if items.is_empty() {
        return Err(Galat::baru(JenisGalat::AturanBisnis, "Resep tanpa item tidak dapat diproses.").into());
    }
    let kebutuhan = kebutuhan_dari(
        &items
            .iter()
            .map(|i| (i.kode_barang.clone(), i.qty.to_f64().unwrap_or(0.0)))
            .collect::<Vec<_>>(),
    );
    let mutasi = kurangi(
        &kebutuhan,
        "apotek_resep",
        resep_id,
        &format!("pendaftaran:{resep_id}"),
        petugas,
    )
    .await?;
    Ok(mutasi.len())
}

/// Satu batch stok yang terbaca dengan kunci baris.
#[derive(Debug, laravel::db::FromRow)]
struct Batch {
    id: i64,
    expired: Option<Date>,
    satuan: Option<String>,
    qty: Decimal,
}

/// Kurangi stok untuk tiap kode barang; kembalikan baris ledger yang lahir.
pub async fn kurangi(
    kebutuhan: &BTreeMap<String, f64>,
    referensi_tipe: &str,
    referensi_id: i64,
    referensi_ref: &str,
    petugas: i64,
) -> laravel::Result<Vec<StokMutasi>> {
    let mut semua = Vec::new();
    for (kode, qty) in kebutuhan {
        if *qty <= 0.0 {
            continue;
        }
        semua.extend(kurangi_satu(kode, *qty, referensi_tipe, referensi_id, referensi_ref, petugas).await?);
    }
    Ok(semua)
}

/// Kurangi satu kode barang dari batch-batch FEFO di dalam satu transaksi.
async fn kurangi_satu(
    kode: &str,
    qty: f64,
    referensi_tipe: &str,
    referensi_id: i64,
    referensi_ref: &str,
    petugas: i64,
) -> laravel::Result<Vec<StokMutasi>> {
    let kode = kode.to_owned();
    let referensi_tipe = referensi_tipe.to_owned();
    let referensi_ref = referensi_ref.to_owned();
    db::transaction(async move |_| {
        let mut sisa = qty;
        let mut lahir = Vec::new();
        for batch in batches(&kode).await? {
            if sisa <= 0.0001 {
                break;
            }
            let tersedia = batch.qty.to_f64().unwrap_or(0.0);
            let diambil = tersedia.min(sisa);
            if diambil <= 0.0 {
                continue;
            }
            let terkurangi = db::table("stok_apoteks")
                .filter(col("id").eq(batch.id) & col("qty").ge(diambil))
                .decrement("qty", diambil)
                .await?;
            if terkurangi == 0 {
                continue;
            }
            let mutasi = create!(StokMutasi {
                kode_obat: kode.clone(),
                batch: None,
                expired: batch.expired.map(|e| e.to_string()),
                tipe: "keluar".to_owned(),
                qty: desimal(diambil),
                satuan: batch.satuan.clone(),
                qty_sebelum: batch.qty.clone(),
                qty_sesudah: desimal(tersedia - diambil),
                referensi_tipe: Some(referensi_tipe.clone()),
                referensi_id: Some(referensi_id),
                referensi_ref: Some(referensi_ref.clone()),
                catatan: None,
                user_input: Some(petugas),
            })
            .await?;
            sisa -= diambil;
            lahir.push(mutasi);
        }
        if sisa > 0.0001 {
            return Err(stok_kurang(&kode, qty, qty - sisa));
        }
        Ok(lahir)
    })
    .await
}

/// Batches satu kode barang urut kedaluwarsa terdekat lebih dulu, dengan kunci baris.
async fn batches(kode: &str) -> laravel::Result<Vec<Batch>> {
    db::table("stok_apoteks")
        .filter(col("kode_obat").eq(kode) & col("qty").gt(0.0))
        .order_by(col("expired").asc())
        .order_by(col("id").asc())
        .lock_for_update()
        .get::<Batch>()
        .await
}

/// Pengembalian stok untuk mutasi `keluar` yang belum dibalik, seperti `PenyerahObat::kembalikan`.
pub async fn kembalikan(
    referensi_tipe: &str,
    referensi_id: i64,
    petugas: i64,
    catatan: &str,
) -> laravel::Result<Vec<StokMutasi>> {
    let keluar: Vec<StokMutasi> = StokMutasi::query()
        .filter(
            StokMutasi::referensi_tipe.eq(referensi_tipe)
                & StokMutasi::referensi_id.eq(referensi_id)
                & StokMutasi::tipe.eq("keluar")
                & StokMutasi::dibalik_oleh.is_null(),
        )
        .order_by(StokMutasi::id)
        .lock_for_update()
        .get()
        .await?;
    if keluar.is_empty() {
        return Ok(Vec::new());
    }
    let catatan = catatan.to_owned();
    db::transaction(async move |_| {
        let mut dikembalikan = Vec::new();
        for baris in &keluar {
            let Some(pembalikan) = kembalikan_batch(baris, petugas, &catatan).await? else {
                continue;
            };
            let mut asal = baris.clone();
            laravel::model::update!(asal {
                dibalik_oleh: Some(pembalikan.id)
            })
            .await?;
            dikembalikan.push(pembalikan);
        }
        Ok(dikembalikan)
    })
    .await
}

/// Kembalikan satu baris keluar ke batchnya: tambah qty lalu catat mutasi penyesuaian.
/// `None` bila batch asalnya sudah tidak ada.
async fn kembalikan_batch(baris: &StokMutasi, petugas: i64, catatan: &str) -> laravel::Result<Option<StokMutasi>> {
    let Some(sebelum) = saldo_batch(&baris.kode_obat, &baris.expired).await? else {
        return Ok(None);
    };
    let sesudah = sebelum + baris.qty.to_f64().unwrap_or(0.0);
    let mut perbarui = db::table("stok_apoteks").filter(col("kode_obat").eq(&baris.kode_obat));
    if let Some(tanggal) = &baris.expired {
        perbarui = perbarui.filter(col("expired").eq(tanggal));
    }
    perbarui.update(db::values! { "qty": sesudah }).await?;
    let pembalikan = create!(StokMutasi {
        kode_obat: baris.kode_obat.clone(),
        batch: baris.batch.clone(),
        expired: baris.expired.clone(),
        tipe: "penyesuaian".to_owned(),
        qty: baris.qty.clone(),
        satuan: baris.satuan.clone(),
        qty_sebelum: desimal(sebelum),
        qty_sesudah: desimal(sesudah),
        referensi_tipe: Some(baris.referensi_tipe.clone().unwrap_or_default()),
        referensi_id: baris.referensi_id,
        referensi_ref: baris.referensi_ref.clone(),
        catatan: Some(catatan.to_owned()),
        user_input: Some(petugas),
    })
    .await?;

    Ok(Some(pembalikan))
}

/// Saldo satu batch di stok apotek; `None` bila batch asalnya sudah tidak ada.
async fn saldo_batch(kode: &str, expired: &Option<String>) -> laravel::Result<Option<f64>> {
    let mut cari = db::table("stok_apoteks").filter(col("kode_obat").eq(kode));
    if let Some(tanggal) = expired {
        cari = cari.filter(col("expired").eq(tanggal));
    }
    let nilai: Option<Decimal> = cari.value("qty").await?;
    Ok(nilai.and_then(|v| v.to_f64()))
}

/// Galat stok kurang dengan pesan yang sama seperti lama.
fn stok_kurang(kode: &str, diminta: f64, tersedia: f64) -> laravel::Error {
    Galat::baru(
        JenisGalat::AturanBisnis,
        format!(
            "Stok {} tidak cukup. Diminta {}, tersedia {}.",
            kode,
            gerbang::format_angka(diminta),
            gerbang::format_angka(tersedia.max(0.0))
        ),
    )
    .into()
}

/// Jumlah stok tersedia per kode barang (stok apotek aktif, kedaluwarsa tidak lewat).
pub async fn saldo(kode_barang: &[String]) -> laravel::Result<BTreeMap<String, f64>> {
    if kode_barang.is_empty() {
        return Ok(BTreeMap::new());
    }
    let hari = crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang())?;
    let kumpulan = kode_barang.to_vec();
    let baris = db::table("stok_apoteks")
        .select(["kode_obat", "qty"])
        .filter(col("kode_obat").is_in(&kumpulan) & col("qty").gt(0.0) & col("expired").ge(hari))
        .get::<(String, Decimal)>()
        .await?;
    let mut hasil: BTreeMap<String, f64> = BTreeMap::new();
    for (kode, qty) in baris {
        *hasil.entry(kode).or_default() += qty.to_f64().unwrap_or(0.0);
    }
    Ok(hasil)
}

/// Saldo stok satu kode barang; dipakai halaman stok terbuka.
pub async fn saldo_satu(kode: &str) -> laravel::Result<f64> {
    let hari = crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang())?;
    let jumlah: Decimal = db::query!(
        "SELECT COALESCE(SUM(qty), 0) FROM stok_apoteks WHERE kode_obat = {kode} AND qty > 0 AND expired >= {hari}"
    )
    .scalar()
    .await?
    .unwrap_or_default();
    Ok(jumlah.to_f64().unwrap_or(0.0))
}

/// Ubah kunci kebutuhan menjadi peta kode → jumlah.
pub fn kebutuhan_dari(pasangan: &[(String, f64)]) -> BTreeMap<String, f64> {
    let mut hasil: BTreeMap<String, f64> = BTreeMap::new();
    for (kode, qty) in pasangan {
        *hasil.entry(kode.clone()).or_default() += qty;
    }
    hasil
}

/// Jumlah baris ledger keluar yang belum dibalik untuk satu rujukan.
pub async fn sudah_mempotong(referensi_tipe: &str, referensi_id: i64) -> laravel::Result<bool> {
    StokMutasi::query()
        .filter(
            StokMutasi::referensi_tipe.eq(referensi_tipe)
                & StokMutasi::referensi_id.eq(referensi_id)
                & StokMutasi::tipe.eq("keluar")
                & StokMutasi::dibalik_oleh.is_null(),
        )
        .exists()
        .await
}
