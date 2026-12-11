//! Aksi master daftar barang: halaman, CRUD, kode otomatis, dan JSON daftar untuk
//! dropdown (`Daftar_Barang_Controller` aplikasi lama tanpa bagian sinkron Redis).

use laravel::db::values;
use laravel::inertia::{self, Page, Props, props};
use laravel::model::create;
use serde::Serialize;

use super::master::{pilihan_kategori, pilihan_satuan};
use super::models::DaftarBarang;
use super::pengaturan_gudang::nama_pengguna;

/// Satu baris halaman daftar barang; `nama_dagang` mengikuti transformasi halaman lama.
#[derive(Serialize)]
pub struct BarisDaftarBarang {
    #[serde(flatten)]
    pub barang: DaftarBarang,
    pub nama_dagang: String,
}

/// Masukan tambah/ubah daftar barang.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanDaftarBarang {
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(max_length(30))]
    pub kode: Option<String>,
    #[validate(required)]
    pub jenis_barang: String,
    pub jenis_inventaris: Option<String>,
    pub jenis_obat: Option<String>,
    pub jenis_generik: Option<String>,
    pub jenis_formularium: Option<String>,
    pub bentuk_obat: Option<String>,
    #[validate(max_length(255))]
    pub nama_dagang: Option<String>,
    #[validate(max_length(255))]
    pub merek: Option<String>,
    #[validate(max_length(255))]
    pub nama_industri: Option<String>,
    #[validate(max_length(255))]
    pub kfa_kode: Option<String>,
    pub deskripsi: Option<String>,
    pub satuan: Option<String>,
    pub satuan_kecil: Option<String>,
    pub nilai_satuan_kecil: Option<i64>,
    pub satuan_sedang: Option<String>,
    pub nilai_satuan_sedang: Option<i64>,
    pub satuan_besar: Option<String>,
    pub nilai_satuan_besar: Option<i64>,
    pub penyimpanan: Option<String>,
    pub barcode: Option<String>,
    pub gudang_kategori: Option<i64>,
    pub bhp: Option<String>,
    pub stok_minimal: Option<i64>,
}

/// Halaman daftar barang beserta pilihan satuan dan kategorinya.
pub async fn halaman() -> laravel::Result<Page> {
    let barang = DaftarBarang::query().order_by(DaftarBarang::id.desc()).get().await?;
    let daftar_barang: Vec<BarisDaftarBarang> = barang
        .into_iter()
        .map(|b| {
            let dagang = dagang_tampil(&b).to_owned();
            BarisDaftarBarang {
                nama_dagang: dagang,
                barang: b,
            }
        })
        .collect();

    let mut props: Props = props! {};
    props.insert("daftarBarang".to_owned(), nilai(&daftar_barang)?);
    props.insert("satuanBarangs".to_owned(), nilai(&pilihan_satuan().await?)?);
    props.insert("kategoriBarangs".to_owned(), nilai(&pilihan_kategori().await?)?);

    Ok(inertia::render("module/master/gudang/daftar-barang/index", props))
}

/// JSON daftar barang untuk dropdown frontend (rute lama `/api/barang/list`).
pub async fn daftar_pilihan() -> laravel::Result<Vec<DaftarBarang>> {
    DaftarBarang::query().order_by(DaftarBarang::nama).get().await
}

/// Tambah barang; tanpa kode, kodenya dibuat otomatis menurut jenis barang.
pub async fn tambah(pengguna_id: i64, masukan: MasukanDaftarBarang) -> laravel::Result<()> {
    let mut isi = isi_barang(&masukan);
    if isi.kode.is_none() {
        isi.kode = Some(kode_otomatis(&masukan.jenis_barang).await?);
    }

    if masukan.jenis_barang == "inventaris" {
        isi.jenis_formularium = None;
        isi.kfa_kode = None;
        isi.nama_industri = None;
        isi.merek = None;
    } else if isi.jenis_generik.as_deref() == Some("Non-Generic") {
        isi.merek = Some("-".to_owned());
    }

    create!(DaftarBarang {
        user_input: Some(nama_pengguna(pengguna_id).await),
        kode: isi.kode,
        nama: isi.nama,
        deskripsi: isi.deskripsi,
        barcode: isi.barcode,
        gudang_kategori: isi.gudang_kategori,
        nilai_satuan_kecil: isi.nilai_satuan_kecil,
        nilai_satuan_sedang: isi.nilai_satuan_sedang,
        nilai_satuan_besar: isi.nilai_satuan_besar,
        stok_minimal: isi.stok_minimal,
        bhp: isi.bhp,
        jenis_barang: isi.jenis_barang,
        nama_dagang: isi.nama_dagang,
        jenis_inventaris: isi.jenis_inventaris,
        satuan: isi.satuan,
        jenis_formularium: isi.jenis_formularium,
        kfa_kode: isi.kfa_kode,
        nama_industri: isi.nama_industri,
        merek: isi.merek,
        satuan_kecil: isi.satuan_kecil,
        satuan_sedang: isi.satuan_sedang,
        satuan_besar: isi.satuan_besar,
        penyimpanan: isi.penyimpanan,
        jenis_obat: isi.jenis_obat,
        jenis_generik: isi.jenis_generik,
        bentuk_obat: isi.bentuk_obat,
    })
    .await?;

    Ok(())
}

/// Ubah barang; seperti lama, inventaris tidak mengubah kolom farmasi.
pub async fn perbarui(pengguna_id: i64, id: i64, masukan: MasukanDaftarBarang) -> laravel::Result<()> {
    let mut barang = DaftarBarang::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    let mut isi = isi_barang(&masukan);

    if masukan.jenis_barang == "inventaris" {
        isi.jenis_formularium = None;
        isi.kfa_kode = None;
        isi.nama_industri = None;
        isi.merek = None;
    } else if isi.jenis_generik.as_deref() == Some("Non-Generic") {
        isi.merek = Some("-".to_owned());
    }

    barang
        .update_values(values! {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode: isi.kode,
            nama: isi.nama,
            deskripsi: isi.deskripsi,
            barcode: isi.barcode,
            gudang_kategori: isi.gudang_kategori,
            nilai_satuan_kecil: isi.nilai_satuan_kecil,
            nilai_satuan_sedang: isi.nilai_satuan_sedang,
            nilai_satuan_besar: isi.nilai_satuan_besar,
            stok_minimal: isi.stok_minimal,
            bhp: isi.bhp,
            jenis_barang: isi.jenis_barang,
            nama_dagang: isi.nama_dagang,
            jenis_inventaris: isi.jenis_inventaris,
            satuan: isi.satuan,
            jenis_formularium: isi.jenis_formularium,
            kfa_kode: isi.kfa_kode,
            nama_industri: isi.nama_industri,
            merek: isi.merek,
            satuan_kecil: isi.satuan_kecil,
            satuan_sedang: isi.satuan_sedang,
            satuan_besar: isi.satuan_besar,
            penyimpanan: isi.penyimpanan,
            jenis_obat: isi.jenis_obat,
            jenis_generik: isi.jenis_generik,
            bentuk_obat: isi.bentuk_obat,
        })
        .await?;

    Ok(())
}

/// Hapus barang.
pub async fn hapus(id: i64) -> laravel::Result<()> {
    DaftarBarang::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(())
}

/// Kode otomatis: `ALK-`, `OBT-`, `INV-` diikuti nomor empat digit berurut.
async fn kode_otomatis(jenis: &str) -> laravel::Result<String> {
    let awalan = match jenis {
        "alkes" => "ALK-",
        "farmasi" => "OBT-",
        "inventaris" => "INV-",
        _ => "UNK-",
    };
    let terakhir: Option<String> = DaftarBarang::query()
        .filter(DaftarBarang::kode.like(format!("{awalan}%")))
        .order_by(DaftarBarang::kode.desc())
        .first()
        .await?
        .and_then(|b| b.kode);

    // Lama: nomor hanya diakui bila tepat empat digit (`/^OBT-(\d{4})$/`), lalu
    // berikutnya ditulis `str_pad(n, 4, '0')`; kode lain membuat nomor mulai 1.
    Ok(super::domain::nomor_berikut(awalan, terakhir.as_deref(), 4))
}

/// `nama_dagang` tampilan: deskripsi untuk inventaris, nama dagang atau merek untuk lainnya.
fn dagang_tampil(barang: &DaftarBarang) -> &str {
    if barang.jenis_barang.as_deref() == Some("inventaris") {
        return barang.deskripsi.as_deref().unwrap_or("-");
    }

    barang.nama_dagang.as_deref().or(barang.merek.as_deref()).unwrap_or("-")
}

/// Kolom barang yang boleh diisi dari masukan form, terpisah dari baris tabelnya.
struct IsiBarang {
    kode: Option<String>,
    nama: String,
    deskripsi: Option<String>,
    barcode: Option<String>,
    gudang_kategori: Option<i64>,
    nilai_satuan_kecil: Option<i64>,
    nilai_satuan_sedang: Option<i64>,
    nilai_satuan_besar: Option<i64>,
    stok_minimal: Option<i64>,
    bhp: Option<String>,
    jenis_barang: Option<String>,
    nama_dagang: Option<String>,
    jenis_inventaris: Option<String>,
    satuan: Option<String>,
    jenis_formularium: Option<String>,
    kfa_kode: Option<String>,
    nama_industri: Option<String>,
    merek: Option<String>,
    satuan_kecil: Option<String>,
    satuan_sedang: Option<String>,
    satuan_besar: Option<String>,
    penyimpanan: Option<String>,
    jenis_obat: Option<String>,
    jenis_generik: Option<String>,
    bentuk_obat: Option<String>,
}

/// Satukan kolom yang boleh diisi dari masukan form.
fn isi_barang(masukan: &MasukanDaftarBarang) -> IsiBarang {
    IsiBarang {
        kode: masukan.kode.clone(),
        nama: masukan.nama.clone(),
        deskripsi: masukan.deskripsi.clone(),
        barcode: masukan.barcode.clone(),
        gudang_kategori: masukan.gudang_kategori,
        nilai_satuan_kecil: masukan.nilai_satuan_kecil,
        nilai_satuan_sedang: masukan.nilai_satuan_sedang,
        nilai_satuan_besar: masukan.nilai_satuan_besar,
        stok_minimal: masukan.stok_minimal,
        bhp: masukan.bhp.clone(),
        jenis_barang: Some(masukan.jenis_barang.clone()),
        nama_dagang: masukan.nama_dagang.clone(),
        jenis_inventaris: masukan.jenis_inventaris.clone(),
        satuan: masukan.satuan.clone(),
        jenis_formularium: masukan.jenis_formularium.clone(),
        kfa_kode: masukan.kfa_kode.clone(),
        nama_industri: masukan.nama_industri.clone(),
        merek: masukan.merek.clone(),
        satuan_kecil: masukan.satuan_kecil.clone(),
        satuan_sedang: masukan.satuan_sedang.clone(),
        satuan_besar: masukan.satuan_besar.clone(),
        penyimpanan: masukan.penyimpanan.clone(),
        jenis_obat: masukan.jenis_obat.clone(),
        jenis_generik: masukan.jenis_generik.clone(),
        bentuk_obat: masukan.bentuk_obat.clone(),
    }
}

/// Serialisasi pembantu; galatnya jangan diam-diam.
fn nilai<T: serde::Serialize>(data: &T) -> laravel::Result<serde_json::Value> {
    serde_json::to_value(data).map_err(|e| laravel::Error::msg(e.to_string()))
}
