//! Aksi data master gudang: satuan, kategori, dan supplier. Pesan flash dan prop halaman
//! sama dengan aplikasi lama (`Satuan_Barang_Controller` dan kawan-kawannya).

use laravel::db::values;
use laravel::inertia::{self, Page, Props, props};
use laravel::model::create;
use laravel::validation::invalid;

use super::models::{KategoriBarang, SatuanBarang, Supplier};

/// Masukan satu nama (satuan dan kategori barang).
#[laravel::input]
#[validate(anyone)]
pub struct MasukanNama {
    #[validate(required, max_length(255))]
    pub nama: String,
}

/// Masukan supplier.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanSupplier {
    #[validate(required, max_length(50))]
    pub kode: String,
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(max_length(255))]
    pub nama_pic: Option<String>,
    #[validate(max_length(50))]
    pub telepon_pic: Option<String>,
}

/// Halaman satuan barang; seluruh barisnya seperti lama.
pub async fn halaman_satuan() -> laravel::Result<Page> {
    let satuan_barangs = SatuanBarang::query().order_by(SatuanBarang::id.desc()).get().await?;

    Ok(inertia::render(
        "module/master/gudang/satuan-barang/index",
        props_satu("satuanBarangs", &satuan_barangs)?,
    ))
}

/// Halaman kategori barang.
pub async fn halaman_kategori() -> laravel::Result<Page> {
    let kategori_barangs = KategoriBarang::query()
        .order_by(KategoriBarang::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "module/master/gudang/kategori-barang/index",
        props_satu("kategoriBarangs", &kategori_barangs)?,
    ))
}

/// Halaman supplier.
pub async fn halaman_supplier() -> laravel::Result<Page> {
    let suppliers = Supplier::query().order_by(Supplier::id.desc()).get().await?;

    Ok(inertia::render(
        "module/master/gudang/supplier/index",
        props_satu("suppliers", &suppliers)?,
    ))
}

/// Pilihan satuan (id dan nama) untuk halaman daftar barang.
pub async fn pilihan_satuan() -> laravel::Result<Vec<(i64, Option<String>)>> {
    Ok(SatuanBarang::query()
        .order_by(SatuanBarang::nama)
        .get()
        .await?
        .into_iter()
        .map(|s| (s.id, s.nama))
        .collect())
}

/// Pilihan kategori (id dan nama) untuk halaman daftar barang.
pub async fn pilihan_kategori() -> laravel::Result<Vec<(i64, String)>> {
    Ok(KategoriBarang::query()
        .order_by(KategoriBarang::nama)
        .get()
        .await?
        .into_iter()
        .map(|k| (k.id, k.nama))
        .collect())
}

/// Daftar supplier lengkap untuk halaman pembelian dan pengeluaran.
pub async fn daftar_supplier() -> laravel::Result<Vec<Supplier>> {
    Supplier::query().order_by(Supplier::nama).get().await
}

/// Tambah satuan; nama yang sudah ada ditolak (collation database tak membedakan
/// huruf besar-kecil, sama seperti `whereRaw('LOWER(nama)')` aplikasi lama).
pub async fn tambah_satuan(masukan: MasukanNama) -> laravel::Result<()> {
    let nama = seragamkan(&masukan.nama);

    if SatuanBarang::query()
        .filter(SatuanBarang::nama.eq(&nama))
        .exists()
        .await?
    {
        invalid!(nama => "Data Satuan Barang sudah ada.");
    }

    create!(SatuanBarang { nama: Some(nama) }).await?;

    Ok(())
}

/// Tambah kategori; aturan keunikannya sama dengan satuan.
pub async fn tambah_kategori(masukan: MasukanNama) -> laravel::Result<()> {
    let nama = seragamkan(&masukan.nama);

    if KategoriBarang::query()
        .filter(KategoriBarang::nama.eq(&nama))
        .exists()
        .await?
    {
        invalid!(nama => "Data Kategori Barang sudah ada.");
    }

    create!(KategoriBarang { nama }).await?;

    Ok(())
}

/// Tambah supplier; seperti lama, keunikan tidak diperiksa.
pub async fn tambah_supplier(masukan: MasukanSupplier) -> laravel::Result<()> {
    create!(Supplier {
        kode: masukan.kode,
        nama: masukan.nama,
        nama_pic: masukan.nama_pic.unwrap_or_default(),
        telepon_pic: masukan.telepon_pic.unwrap_or_default(),
    })
    .await?;

    Ok(())
}

/// Ubah satu baris satuan barang.
pub async fn ubah_satuan(id: i64, nama: &str) -> laravel::Result<()> {
    let mut baris = SatuanBarang::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    baris.update_values(values! { nama: Some(nama.to_owned()) }).await?;

    Ok(())
}

/// Ubah satu baris kategori barang.
pub async fn ubah_kategori(id: i64, nama: &str) -> laravel::Result<()> {
    let mut baris = KategoriBarang::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    baris.update_values(values! { nama: nama.to_owned() }).await?;

    Ok(())
}

/// Ubah supplier.
pub async fn ubah_supplier(id: i64, masukan: MasukanSupplier) -> laravel::Result<()> {
    let mut supplier = Supplier::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    supplier
        .update_values(values! {
            kode: masukan.kode,
            nama: masukan.nama,
            nama_pic: masukan.nama_pic,
            telepon_pic: masukan.telepon_pic,
        })
        .await?;

    Ok(())
}

/// Hapus satu baris satuan barang.
pub async fn hapus_satuan(id: i64) -> laravel::Result<()> {
    SatuanBarang::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(())
}

/// Hapus satu baris kategori barang.
pub async fn hapus_kategori(id: i64) -> laravel::Result<()> {
    KategoriBarang::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(())
}

/// Hapus satu baris supplier.
pub async fn hapus_supplier(id: i64) -> laravel::Result<()> {
    Supplier::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(())
}

/// Satukan kapitalisasi nama seperti lama (`ucfirst(strtolower(...))`).
fn seragamkan(nama: &str) -> String {
    let kecil = nama.to_lowercase();
    let mut huruf = kecil.chars();
    match huruf.next() {
        Some(pertama) => pertama.to_uppercase().collect::<String>() + huruf.as_str(),
        None => String::new(),
    }
}

/// Prop satu daftar model.
fn props_satu<T: serde::Serialize>(nama: &str, baris: &[T]) -> laravel::Result<Props> {
    let mut props = props! {};
    props.insert(
        nama.to_owned(),
        serde_json::to_value(baris).map_err(|e| laravel::Error::msg(e.to_string()))?,
    );

    Ok(props)
}
