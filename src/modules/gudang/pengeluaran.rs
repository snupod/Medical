//! Aksi pengeluaran barang (`Pengeluaran_Barang_Controller` aplikasi lama): halaman,
//! simpan retur atau keluar tak terduga beserta pengurangannya, pembentukan kode,
//! dan dua JSON daftar pembelian untuk formnya.
//!
//! Catatan: aplikasi lama menyisipkan `pembelian_id` yang tidak ada kolomnya pada tabel
//! `pengeluaran_barang`, sehingga semua simpanannya selalu gagal; kolom itu tidak
//! disalin dan penyimpanan tidak lagi mengirimnya.

use laravel::db;
use laravel::db::values;
use laravel::inertia::{self, Page};
use laravel::model::create;
use serde_json::json;

use super::pengaturan_gudang::{nama_pengguna, tanggal_nomor};
use super::{
    domain,
    models::{
        DaftarBarang, Pembelian, PembelianInventarisDetail, PembelianObatDetail, PengeluaranBarang,
        PengeluaranBarangItem, SatuanBarang, StokBarang, StokInventaris, StokInventarisKlinik, StokObatKlinik,
        Supplier,
    },
};

/// Satu item retur yang dikirim form: kode, nama, batch, dan jumlah.
#[laravel::input]
#[validate(anyone)]
pub struct ItemRetur {
    #[validate(required, max_length(255))]
    pub kode: String,
    #[validate(required, max_length(255))]
    pub nama: String,
    pub batch: Option<String>,
    #[validate(min_value(1))]
    pub qty: Option<f64>,
}

/// Satu item keluar tak terduga yang merujuk rincian pembelian.
#[laravel::input]
#[validate(anyone)]
pub struct ItemTidakTerduga {
    #[validate(required, max_length(255))]
    pub barang_id: String,
    #[validate(min_value(1))]
    pub qty: Option<f64>,
}

/// Masukan simpan pengeluaran barang.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPengeluaran {
    #[validate(required)]
    pub jenis_pengeluaran: String,
    pub supplier_id: Option<String>,
    pub keterangan: Option<String>,
    #[validate(required)]
    pub tanggal_return: jiff::civil::Date,
    #[validate(required)]
    pub kode_barang_keluar: String,
    #[validate(required)]
    pub nama_pemeriksa: String,
    #[validate(required)]
    pub nama_approver: String,
    pub pembelian_id: Option<String>,
    pub retur_items: Option<Vec<ItemRetur>>,
    pub barang_items: Option<Vec<ItemTidakTerduga>>,
}

/// Halaman pengeluaran barang: pilihan supplier, barang, satuan, dan batch pembelian.
pub async fn halaman() -> laravel::Result<Page> {
    let suppliers: Vec<Supplier> = Supplier::query().order_by(Supplier::nama).get().await?;
    let barangs: Vec<DaftarBarang> = DaftarBarang::query().get().await?;
    let satuan: Vec<SatuanBarang> = SatuanBarang::query().get().await?;
    let batch_obat: Vec<PembelianObatDetail> = PembelianObatDetail::query().get().await?;
    let batch_inventaris: Vec<PembelianInventarisDetail> = PembelianInventarisDetail::query().get().await?;

    Ok(inertia::render(
        "module/gudang/pengeluaran-barang/index",
        json!({
            "title": "Pengeluaran Barang",
            "suppliers": serde_json::to_value(&suppliers).expect("supplier terserialisasi"),
            "barangs": serde_json::to_value(&barangs).expect("barang terserialisasi"),
            "satuan": serde_json::to_value(&satuan).expect("satuan terserialisasi"),
            "batch": {
                "obat": serde_json::to_value(&batch_obat).expect("batch terserialisasi"),
                "inventaris": serde_json::to_value(&batch_inventaris).expect("batch terserialisasi"),
            },
        }),
    ))
}

/// Simpan pengeluaran barang: header dan itemnya, lalu kurangi stok sumbernya
/// dalam satu transaksi. Retur wajib menyebut supplier.
pub async fn simpan(pengguna_id: i64, masukan: MasukanPengeluaran) -> laravel::Result<()> {
    if masukan.jenis_pengeluaran.starts_with("return") && masukan.supplier_id.as_deref().unwrap_or("").is_empty() {
        return Err(super::pengaturan_gudang::ke_galat_aturan("Pilih supplier untuk retur"));
    }

    db::transaction(async move |_| {
        let pengeluaran = create!(PengeluaranBarang {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_barang_keluar: masukan.kode_barang_keluar.clone(),
            jenis_pengeluaran: masukan.jenis_pengeluaran.clone(),
            supplier_id: masukan.supplier_id.clone(),
            tanggal_return: masukan.tanggal_return,
            nama_pemeriksa: masukan.nama_pemeriksa.clone(),
            nama_approver: masukan.nama_approver.clone(),
            keterangan: masukan.keterangan.clone(),
        })
        .await?;

        if masukan.jenis_pengeluaran.starts_with("return") {
            simpan_retur(
                pengguna_id,
                pengeluaran.id,
                &masukan.jenis_pengeluaran,
                &masukan.retur_items,
            )
            .await?;
        } else {
            simpan_tidak_terduga(
                pengguna_id,
                pengeluaran.id,
                &masukan.jenis_pengeluaran,
                &masukan.barang_items,
            )
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(())
}

/// Kode pengeluaran berikutnya: `RTR-tanggal-` untuk retur, `BKTD-tanggal-` untuk lainnya.
pub async fn kode_berikutnya(jenis: &str) -> laravel::Result<String> {
    let retur = jenis.starts_with("return");
    let awalan = format!("{}{}-", if retur { "RTR" } else { "BKTD" }, tanggal_nomor());
    let mut cari = PengeluaranBarang::query()
        .filter(PengeluaranBarang::kode_barang_keluar.like(format!("{awalan}%")))
        .order_by(PengeluaranBarang::kode_barang_keluar.desc());
    if retur {
        cari = cari
            .filter(PengeluaranBarang::jenis_pengeluaran.is_in(vec!["return".to_owned(), "return_utama".to_owned()]));
    } else {
        cari = cari.filter(
            PengeluaranBarang::jenis_pengeluaran
                .is_in(vec!["tidak_terduga".to_owned(), "tidak_terduga_utama".to_owned()]),
        );
    }
    let terakhir: Option<String> = cari.first().await?.map(|p| p.kode_barang_keluar);

    Ok(domain::nomor_berikut_tanggal(&awalan, terakhir.as_deref()))
}

/// JSON daftar faktur pembelian untuk form pengeluaran (rute lama `/api/pembelians`).
pub async fn daftar_pembelian() -> laravel::Result<serde_json::Value> {
    let pembelians: Vec<Pembelian> = Pembelian::query()
        .order_by(Pembelian::tanggal_faktur.desc())
        .get()
        .await?;

    Ok(json!({
        "success": true,
        "data": serde_json::to_value(&pembelians).expect("pembelian terserialisasi"),
    }))
}

/// JSON gabungan rincian obat dan inventaris untuk form pengeluaran
/// (rute lama `/api/pembelian-details`), dengan nama kolom yang disamakan seperti lama.
pub async fn daftar_rincian_pembelian() -> laravel::Result<serde_json::Value> {
    let obat: Vec<PembelianObatDetail> = PembelianObatDetail::query()
        .order_by(PembelianObatDetail::nomor_faktur)
        .get()
        .await?;
    let inventaris: Vec<PembelianInventarisDetail> = PembelianInventarisDetail::query()
        .order_by(PembelianInventarisDetail::kode)
        .get()
        .await?;

    let mut gabung = Vec::new();
    for detail in obat {
        gabung.push(json!({
            "nomor_faktur": detail.nomor_faktur,
            "kode_obat_alkes": detail.kode_obat_alkes,
            "nama_obat_alkes": detail.nama_obat_alkes,
            "qty": detail.qty,
            "exp": detail.exp,
            "batch": detail.batch,
        }));
    }
    for detail in inventaris {
        gabung.push(json!({
            "nomor_faktur": detail.kode,
            "kode_obat_alkes": detail.kode_barang,
            "nama_obat_alkes": detail.nama_barang,
            "qty": detail.qty_barang,
            "exp": detail.masa_akhir_penggunaan,
            "batch": detail.batch,
        }));
    }

    Ok(json!({ "success": true, "data": gabung }))
}

/// Simpan item retur dan kurangi stok sumbernya; gudang utama memakai batch
/// `nomor_seri`/`no_seri`, klinik memakai baris pertama berkode sama.
async fn simpan_retur(
    pengguna_id: i64,
    pengeluaran_id: i64,
    jenis: &str,
    items: &Option<Vec<ItemRetur>>,
) -> laravel::Result<()> {
    let utama = jenis == "return_utama";
    for item in items.iter().flatten() {
        let Some(qty) = item.qty.filter(|qty| *qty > 0.0) else {
            continue;
        };

        create!(PengeluaranBarangItem {
            user_input: Some(nama_pengguna(pengguna_id).await),
            pengeluaran_id,
            kode_obat_alkes: item.kode.clone(),
            nama_obat_alkes: item.nama.clone(),
            batch: item.batch.clone(),
            qty: qty as i64,
        })
        .await?;

        if item.kode.starts_with("FIP") {
            kurangi_inventaris(utama, &item.kode, item.batch.as_deref(), qty).await?;
        } else if utama {
            kurangi_stok_utama_seri(&item.kode, item.batch.as_deref(), qty).await?;
        } else {
            kurangi_obat_klinik(&item.kode, qty).await?;
        }
    }

    Ok(())
}

/// Simpan item keluar tak terduga dari rincian pembelian lalu kurangi stoknya.
async fn simpan_tidak_terduga(
    pengguna_id: i64,
    pengeluaran_id: i64,
    jenis: &str,
    items: &Option<Vec<ItemTidakTerduga>>,
) -> laravel::Result<()> {
    let utama = jenis == "tidak_terduga_utama";
    for item in items.iter().flatten() {
        let Some(qty) = item.qty.filter(|qty| *qty > 0.0) else {
            continue;
        };
        let id_rincian: i64 = item.barang_id.parse().unwrap_or(0);

        let Some((kode, nama, batch)) = rincian_pembelian(id_rincian).await? else {
            continue;
        };

        create!(PengeluaranBarangItem {
            user_input: Some(nama_pengguna(pengguna_id).await),
            pengeluaran_id,
            kode_obat_alkes: kode.clone(),
            nama_obat_alkes: nama.clone(),
            batch: batch.clone(),
            qty: qty as i64,
        })
        .await?;

        if kode.starts_with("FIP") {
            kurangi_inventaris(utama, &kode, batch.as_deref(), qty).await?;
        } else if utama {
            kurangi_stok_utama_seri(&kode, batch.as_deref(), qty).await?;
        } else {
            kurangi_obat_klinik(&kode, qty).await?;
        }
    }

    Ok(())
}

/// Cari rincian pembelian dari dua tabel sumbernya menurut id item form.
async fn rincian_pembelian(id: i64) -> laravel::Result<Option<(String, String, Option<String>)>> {
    if let Some(detail) = PembelianObatDetail::find(id).await? {
        return Ok(Some((
            detail.kode_obat_alkes,
            detail.nama_obat_alkes,
            Some(detail.batch),
        )));
    }
    if let Some(detail) = PembelianInventarisDetail::find(id).await? {
        return Ok(Some((detail.kode_barang, detail.nama_barang, detail.batch)));
    }

    Ok(None)
}

/// Kurangi stok inventaris utama atau klinik menurut no_seri.
async fn kurangi_inventaris(utama: bool, kode: &str, batch: Option<&str>, qty: f64) -> laravel::Result<()> {
    if utama {
        kurangi_inventaris_utama(kode, batch, qty).await
    } else {
        kurangi_inventaris_klinik(kode, batch, qty).await
    }
}

/// Kurangi stok inventaris utama menurut no_seri.
async fn kurangi_inventaris_utama(kode: &str, batch: Option<&str>, qty: f64) -> laravel::Result<()> {
    let mut cari = StokInventaris::query().filter(StokInventaris::kode_barang.eq(kode));
    if let Some(noseri) = batch.filter(|b| !b.is_empty()) {
        cari = cari.filter(StokInventaris::no_seri.eq(noseri));
    }

    if let Some(stok) = cari.first().await? {
        let sisa = (stok.qty_barang as f64 - qty).max(0.0) as i64;
        let mut salinan = stok.clone();
        salinan.update_values(values! { qty_barang: sisa }).await?;
    }

    Ok(())
}

/// Kurangi stok inventaris klinik menurut no_seri.
async fn kurangi_inventaris_klinik(kode: &str, batch: Option<&str>, qty: f64) -> laravel::Result<()> {
    let mut cari = StokInventarisKlinik::query().filter(StokInventarisKlinik::kode_barang.eq(kode));
    if let Some(noseri) = batch.filter(|b| !b.is_empty()) {
        cari = cari.filter(StokInventarisKlinik::no_seri.eq(noseri));
    }

    if let Some(stok) = cari.first().await? {
        let sisa = (stok.qty_barang as f64 - qty).max(0.0) as i64;
        let mut salinan = stok.clone();
        salinan.update_values(values! { qty_barang: sisa }).await?;
    }

    Ok(())
}

/// Kurangi stok barang utama menurut nomor seri batchnya.
async fn kurangi_stok_utama_seri(kode: &str, batch: Option<&str>, qty: f64) -> laravel::Result<()> {
    let mut cari = StokBarang::query().filter(StokBarang::kode_obat_alkes.eq(kode));
    if let Some(noseri) = batch.filter(|b| !b.is_empty()) {
        cari = cari.filter(StokBarang::nomor_seri.eq(noseri));
    }

    if let Some(stok) = cari.first().await? {
        let sisa = (stok.qty as f64 - qty).max(0.0) as i64;
        let mut salinan = stok.clone();
        salinan.update_values(values! { qty: sisa }).await?;
    }

    Ok(())
}

/// Kurangi baris pertama stok obat klinik berkode sama.
async fn kurangi_obat_klinik(kode: &str, qty: f64) -> laravel::Result<()> {
    if let Some(stok) = StokObatKlinik::query()
        .filter(StokObatKlinik::kode_obat_alkes.eq(kode))
        .first()
        .await?
    {
        let sekarang = stok.qty.parse::<i64>().unwrap_or(0) as f64;
        let sisa = (sekarang - qty).max(0.0) as i64;
        let mut salinan = stok.clone();
        salinan.update_values(values! { qty: sisa.to_string() }).await?;
    }

    Ok(())
}
