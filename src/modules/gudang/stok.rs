//! Aksi halaman stok dan penyesuaiannya untuk keempat tabel stok (`Stok_Barang_Controller`,
//! `Stok_Inventaris_Controller`, `Stok_Obat_Klinik_Controller`, dan
//! `Stok_Inventaris_Klinik_Controller` aplikasi lama). Aturan penyesuaiannya: opname
//! menyamakan jumlah ke hasil hitung, koreksi manual menambah atau mengurangi; jejaknya
//! ditulis ke `stok_penyesuaians`.

use laravel::db::values;
use laravel::inertia::{self, Page, Props, props};
use laravel::model::create;
use serde::Serialize;
use serde_json::json;

use super::models::{StokBarang, StokInventaris, StokInventarisKlinik, StokObatKlinik, StokPenyesuaian};
use super::pengaturan_gudang::{ke_galat_aturan, nama_pengguna};

/// Satu baris halaman stok yang dikelompokkan per barang.
#[derive(Serialize)]
pub struct BarisStok {
    pub kode_obat_alkes: String,
    pub nama_obat_alkes: String,
    pub total_stok: i64,
}

/// Satu baris halaman stok inventaris yang dikelompokkan per barang.
#[derive(Serialize)]
pub struct BarisStokInventaris {
    pub kode: String,
    pub nama: String,
    pub total_stok: i64,
}

/// Masukan penyesuaian stok barang dan obat klinik (kolom `kode_obat`).
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPenyesuaianBarang {
    #[validate(required)]
    pub kode_obat: String,
    #[validate(required)]
    pub aktifitas_penyesuaian: String,
    #[validate(required)]
    pub obat_penyesuaian: String,
    pub keterangan_qty_penyesuaian: Option<String>,
    #[validate(required, min_value(0))]
    pub qty_penyesuaian: i64,
    #[validate(required)]
    pub alasan_penyesuaian: String,
}

/// Masukan penyesuaian stok inventaris utama dan klinik (kolom `kode_barang`).
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPenyesuaianInventaris {
    #[validate(required)]
    pub kode_barang: String,
    #[validate(required)]
    pub aktifitas_penyesuaian: String,
    #[validate(required)]
    pub nama_barang: String,
    pub keterangan_qty_penyesuaian: Option<String>,
    #[validate(required, min_value(0))]
    pub qty_penyesuaian: i64,
    #[validate(required)]
    pub alasan_penyesuaian: String,
}

/// Halaman stok barang gudang utama: ringkasan per barang dan seluruh barisnya.
pub async fn halaman_barang() -> laravel::Result<Page> {
    let stok = StokBarang::query().get().await?;
    let mut props: Props = props! {};
    props.insert("stok_obat".to_owned(), nilai(&ringkas_obat(&stok))?);
    props.insert("all_stok_barang".to_owned(), nilai(&stok)?);

    Ok(inertia::render("module/gudang/stok-barang/index", props))
}

/// Halaman stok obat klinik.
pub async fn halaman_obat_klinik() -> laravel::Result<Page> {
    let stok = StokObatKlinik::query().get().await?;
    let mut props: Props = props! {};
    props.insert("stok_obat".to_owned(), nilai(&ringkas_obat_klinik(&stok))?);
    props.insert("all_stok_obat_klinik".to_owned(), nilai(&stok)?);

    Ok(inertia::render("module/gudang/stok-obat-klinik/index", props))
}

/// Halaman stok inventaris gudang utama.
pub async fn halaman_inventaris() -> laravel::Result<Page> {
    let stok = StokInventaris::query().get().await?;
    let mut props: Props = props! {};
    props.insert("stok_inventaris".to_owned(), nilai(&ringkas_inventaris(&stok))?);
    props.insert("all_stok_inventaris".to_owned(), nilai(&stok)?);

    Ok(inertia::render("module/gudang/stok-inventaris/index", props))
}

/// Halaman stok inventaris klinik.
pub async fn halaman_inventaris_klinik() -> laravel::Result<Page> {
    let stok = StokInventarisKlinik::query().get().await?;
    let mut props: Props = props! {};
    props.insert("stok_inventaris".to_owned(), nilai(&ringkas_inventaris_klinik(&stok))?);
    props.insert("all_stok_inventaris_klinik".to_owned(), nilai(&stok)?);

    Ok(inertia::render("module/gudang/stok-inventaris-klinik/index", props))
}

/// Penyesuaian stok barang gudang utama; balasannya JSON seperti lama.
pub async fn penyesuaian_barang(
    pengguna_id: i64,
    masukan: MasukanPenyesuaianBarang,
) -> laravel::Result<serde_json::Value> {
    let baris = StokBarang::query()
        .filter(StokBarang::kode_obat_alkes.eq(&masukan.kode_obat))
        .get()
        .await?;
    let sebelum: i64 = baris.iter().map(|b| b.qty).sum();
    let hasil = tentukan(
        &masukan.aktifitas_penyesuaian,
        masukan.keterangan_qty_penyesuaian.as_deref(),
        masukan.qty_penyesuaian,
        sebelum,
    )?;

    if hasil.mutasi != 0 {
        ubah_stok_barang(pengguna_id, &masukan, &hasil, sebelum).await?;
    }

    Ok(json!({ "success": true, "message": "Penyesuaian Stok Utama Berhasil Dilakukan!" }))
}

/// Penyesuaian stok obat klinik.
pub async fn penyesuaian_obat_klinik(
    pengguna_id: i64,
    masukan: MasukanPenyesuaianBarang,
) -> laravel::Result<serde_json::Value> {
    let baris = StokObatKlinik::query()
        .filter(StokObatKlinik::kode_obat_alkes.eq(&masukan.kode_obat))
        .get()
        .await?;
    let sebelum: i64 = baris.iter().map(|b| b.qty.parse::<i64>().unwrap_or(0)).sum();
    let hasil = tentukan(
        &masukan.aktifitas_penyesuaian,
        masukan.keterangan_qty_penyesuaian.as_deref(),
        masukan.qty_penyesuaian,
        sebelum,
    )?;

    if hasil.mutasi != 0 {
        ubah_stok_obat_klinik(pengguna_id, &masukan, &hasil, sebelum).await?;
    }

    Ok(json!({ "success": true, "message": "Penyesuaian Obat Klinik Berhasil Dilakukan!" }))
}

/// Penyesuaian stok inventaris gudang utama.
pub async fn penyesuaian_inventaris(
    pengguna_id: i64,
    masukan: MasukanPenyesuaianInventaris,
) -> laravel::Result<serde_json::Value> {
    let baris = StokInventaris::query()
        .filter(StokInventaris::kode_barang.eq(&masukan.kode_barang))
        .get()
        .await?;
    let sebelum: i64 = baris.iter().map(|b| b.qty_barang).sum();
    let hasil = tentukan(
        &masukan.aktifitas_penyesuaian,
        masukan.keterangan_qty_penyesuaian.as_deref(),
        masukan.qty_penyesuaian,
        sebelum,
    )?;

    if hasil.mutasi != 0 {
        ubah_stok_inventaris(pengguna_id, &masukan, &hasil, sebelum).await?;
    }

    Ok(json!({ "success": true, "message": "Penyesuaian Inventaris Utama Berhasil Dilakukan!" }))
}

/// Penyesuaian stok inventaris klinik.
pub async fn penyesuaian_inventaris_klinik(
    pengguna_id: i64,
    masukan: MasukanPenyesuaianInventaris,
) -> laravel::Result<serde_json::Value> {
    let baris = StokInventarisKlinik::query()
        .filter(StokInventarisKlinik::kode_barang.eq(&masukan.kode_barang))
        .get()
        .await?;
    let sebelum: i64 = baris.iter().map(|b| b.qty_barang).sum();
    let hasil = tentukan(
        &masukan.aktifitas_penyesuaian,
        masukan.keterangan_qty_penyesuaian.as_deref(),
        masukan.qty_penyesuaian,
        sebelum,
    )?;

    if hasil.mutasi != 0 {
        ubah_stok_inventaris_klinik(pengguna_id, &masukan, &hasil, sebelum).await?;
    }

    Ok(json!({ "success": true, "message": "Penyesuaian Inventaris Klinik Berhasil Dilakukan!" }))
}

/// Hasil penentuan penyesuaian: label jejak, arah perubahan, dan besarnya mutasi.
struct HasilPenyesuaian {
    jenis: &'static str,
    masuk: bool,
    mutasi: i64,
}

/// Tentukan jenis penyesuaian, arah, dan besarnya mutasi menurut form, seperti
/// percabangan aplikasi lama; opname selalu berlabel `STOK OPNAME`, koreksi manual
/// berlabel masuk atau keluar.
fn tentukan(kegiatan: &str, keterangan: Option<&str>, qty: i64, sebelum: i64) -> laravel::Result<HasilPenyesuaian> {
    match kegiatan {
        "stok_opname" => {
            let selisih = qty - sebelum;
            Ok(HasilPenyesuaian {
                jenis: "STOK OPNAME",
                masuk: selisih > 0,
                mutasi: selisih.abs(),
            })
        }
        "koreksi_manual" => match keterangan {
            Some("tambahkan") => Ok(HasilPenyesuaian {
                jenis: "PENYESUAIAN MASUK",
                masuk: true,
                mutasi: qty,
            }),
            Some("kurangi") => Ok(HasilPenyesuaian {
                jenis: "PENYESUAIAN KELUAR",
                masuk: false,
                mutasi: qty,
            }),
            _ => Err(ke_galat_aturan(
                "Keterangan penyesuaian wajib diisi untuk koreksi manual.",
            )),
        },
        _ => Err(ke_galat_aturan("Kegiatan penyesuaian tidak dikenal.")),
    }
}

/// Ubah baris stok barang utama lalu catat jejaknya.
async fn ubah_stok_barang(
    pengguna_id: i64,
    masukan: &MasukanPenyesuaianBarang,
    hasil: &HasilPenyesuaian,
    sebelum: i64,
) -> laravel::Result<()> {
    if hasil.masuk {
        let expired = StokBarang::query()
            .filter(StokBarang::kode_obat_alkes.eq(&masukan.kode_obat))
            .order_by(StokBarang::expired)
            .first()
            .await?
            .map(|b| b.expired);
        create!(StokBarang {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_obat_alkes: masukan.kode_obat.clone(),
            nama_obat_alkes: masukan.obat_penyesuaian.clone(),
            qty: hasil.mutasi,
            tanggal_terima_obat: super::pengaturan_gudang::hari_ini().to_string(),
            expired: expired.unwrap_or_default(),
            nomor_seri: None,
        })
        .await?;
    } else {
        kurangi_barang(&masukan.kode_obat, hasil.mutasi).await?;
    }

    catat(
        pengguna_id,
        &masukan.kode_obat,
        &masukan.obat_penyesuaian,
        &masukan.alasan_penyesuaian,
        sebelum,
        hasil,
        "utama",
    )
    .await
}

/// Ubah baris stok obat klinik lalu catat jejaknya.
async fn ubah_stok_obat_klinik(
    pengguna_id: i64,
    masukan: &MasukanPenyesuaianBarang,
    hasil: &HasilPenyesuaian,
    sebelum: i64,
) -> laravel::Result<()> {
    if hasil.masuk {
        let expired = StokObatKlinik::query()
            .filter(StokObatKlinik::kode_obat_alkes.eq(&masukan.kode_obat))
            .filter(StokObatKlinik::expired.is_not_null())
            .order_by(StokObatKlinik::expired)
            .first()
            .await?
            .and_then(|b| b.expired);
        create!(StokObatKlinik {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_obat_alkes: masukan.kode_obat.clone(),
            nama_obat_alkes: masukan.obat_penyesuaian.clone(),
            nomor_seri: None,
            qty: hasil.mutasi.to_string(),
            tanggal_terima_obat: super::pengaturan_gudang::hari_ini().to_string(),
            expired,
        })
        .await?;
    } else {
        kurangi_obat_klinik(&masukan.kode_obat, hasil.mutasi).await?;
    }

    catat(
        pengguna_id,
        &masukan.kode_obat,
        &masukan.obat_penyesuaian,
        &masukan.alasan_penyesuaian,
        sebelum,
        hasil,
        "klinik",
    )
    .await
}

/// Ubah baris stok inventaris utama lalu catat jejaknya.
async fn ubah_stok_inventaris(
    pengguna_id: i64,
    masukan: &MasukanPenyesuaianInventaris,
    hasil: &HasilPenyesuaian,
    sebelum: i64,
) -> laravel::Result<()> {
    if hasil.masuk {
        let masa = StokInventaris::query()
            .filter(StokInventaris::kode_barang.eq(&masukan.kode_barang))
            .order_by(StokInventaris::masa_akhir_penggunaan)
            .first()
            .await?
            .map(|b| b.masa_akhir_penggunaan);
        create!(StokInventaris {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_pembelian: format!("OPN-{}", super::pengaturan_gudang::waktu_nomor()),
            kode_barang: masukan.kode_barang.clone(),
            nama_barang: masukan.nama_barang.clone(),
            kategori_barang: "inventaris".to_owned(),
            jenis_barang: "inventaris".to_owned(),
            harga_barang: "0".to_owned(),
            qty_barang: hasil.mutasi,
            masa_akhir_penggunaan: masa.unwrap_or_default(),
            detail_barang: "Penyesuaian Stok".to_owned(),
            tanggal_pembelian: super::pengaturan_gudang::hari_ini().to_string(),
            lokasi: None,
            penanggung_jawab: None,
            kondisi: None,
            no_seri: None,
        })
        .await?;
    } else {
        kurangi_inventaris(&masukan.kode_barang, hasil.mutasi).await?;
    }

    catat(
        pengguna_id,
        &masukan.kode_barang,
        &masukan.nama_barang,
        &masukan.alasan_penyesuaian,
        sebelum,
        hasil,
        "utama",
    )
    .await
}

/// Ubah baris stok inventaris klinik lalu catat jejaknya.
async fn ubah_stok_inventaris_klinik(
    pengguna_id: i64,
    masukan: &MasukanPenyesuaianInventaris,
    hasil: &HasilPenyesuaian,
    sebelum: i64,
) -> laravel::Result<()> {
    if hasil.masuk {
        let masa = StokInventarisKlinik::query()
            .filter(StokInventarisKlinik::kode_barang.eq(&masukan.kode_barang))
            .filter(StokInventarisKlinik::masa_akhir_penggunaan.is_not_null())
            .order_by(StokInventarisKlinik::masa_akhir_penggunaan)
            .first()
            .await?
            .and_then(|b| b.masa_akhir_penggunaan);
        create!(StokInventarisKlinik {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_pembelian: format!("OPN-{}", super::pengaturan_gudang::waktu_nomor()),
            kode_barang: masukan.kode_barang.clone(),
            nama_barang: masukan.nama_barang.clone(),
            kategori_barang: "inventaris".to_owned(),
            jenis_barang: "inventaris".to_owned(),
            harga_barang: "0".to_owned(),
            qty_barang: hasil.mutasi,
            masa_akhir_penggunaan: masa,
            detail_barang: "Penyesuaian Stok".to_owned(),
            tanggal_pembelian: super::pengaturan_gudang::hari_ini().to_string(),
            lokasi: None,
            penanggung_jawab: None,
            kondisi: None,
            no_seri: None,
        })
        .await?;
    } else {
        kurangi_inventaris_klinik(&masukan.kode_barang, hasil.mutasi).await?;
    }

    catat(
        pengguna_id,
        &masukan.kode_barang,
        &masukan.nama_barang,
        &masukan.alasan_penyesuaian,
        sebelum,
        hasil,
        "klinik",
    )
    .await
}

/// Kurangi baris stok barang utama berurut (kedaluwarsa terdekat lebih dulu).
async fn kurangi_barang(kode: &str, mut sisa: i64) -> laravel::Result<()> {
    let baris = StokBarang::query()
        .filter(StokBarang::kode_obat_alkes.eq(kode))
        .order_by(StokBarang::expired)
        .order_by(StokBarang::tanggal_terima_obat)
        .get()
        .await?;
    for stok in &baris {
        if sisa <= 0 {
            break;
        }
        let kurang = stok.qty.min(sisa);
        let mut salinan = stok.clone();
        salinan.update_values(values! { qty: stok.qty - kurang }).await?;
        sisa -= kurang;
    }

    Ok(())
}

/// Kurangi baris stok obat klinik berurut (kedatangan terdahulu lebih dulu; `qty` teks).
async fn kurangi_obat_klinik(kode: &str, mut sisa: i64) -> laravel::Result<()> {
    let baris = StokObatKlinik::query()
        .filter(StokObatKlinik::kode_obat_alkes.eq(kode))
        .order_by(StokObatKlinik::tanggal_terima_obat)
        .get()
        .await?;
    for stok in &baris {
        if sisa <= 0 {
            break;
        }
        let qty = stok.qty.parse::<i64>().unwrap_or(0);
        let kurang = qty.min(sisa);
        let mut salinan = stok.clone();
        salinan
            .update_values(values! { qty: (qty - kurang).to_string() })
            .await?;
        sisa -= kurang;
    }

    Ok(())
}

/// Kurangi baris stok inventaris utama berurut (masa pakai terdekat lebih dulu).
async fn kurangi_inventaris(kode: &str, mut sisa: i64) -> laravel::Result<()> {
    let baris = StokInventaris::query()
        .filter(StokInventaris::kode_barang.eq(kode))
        .order_by(StokInventaris::masa_akhir_penggunaan)
        .order_by(StokInventaris::tanggal_pembelian)
        .get()
        .await?;
    for stok in &baris {
        if sisa <= 0 {
            break;
        }
        let kurang = stok.qty_barang.min(sisa);
        let mut salinan = stok.clone();
        salinan
            .update_values(values! { qty_barang: stok.qty_barang - kurang })
            .await?;
        sisa -= kurang;
    }

    Ok(())
}

/// Kurangi baris stok inventaris klinik berurut (masa pakai terdekat lebih dulu).
async fn kurangi_inventaris_klinik(kode: &str, mut sisa: i64) -> laravel::Result<()> {
    let baris = StokInventarisKlinik::query()
        .filter(StokInventarisKlinik::kode_barang.eq(kode))
        .order_by(StokInventarisKlinik::masa_akhir_penggunaan)
        .order_by(StokInventarisKlinik::tanggal_pembelian)
        .get()
        .await?;
    for stok in &baris {
        if sisa <= 0 {
            break;
        }
        let kurang = stok.qty_barang.min(sisa);
        let mut salinan = stok.clone();
        salinan
            .update_values(values! { qty_barang: stok.qty_barang - kurang })
            .await?;
        sisa -= kurang;
    }

    Ok(())
}

/// Catat jejak penyesuaian ke `stok_penyesuaians`.
async fn catat(
    pengguna_id: i64,
    kode: &str,
    nama: &str,
    alasan: &str,
    sebelum: i64,
    hasil: &HasilPenyesuaian,
    jenis_gudang: &str,
) -> laravel::Result<()> {
    let sesudah = if hasil.masuk {
        sebelum + hasil.mutasi
    } else {
        sebelum - hasil.mutasi
    };

    create!(StokPenyesuaian {
        user_input: Some(nama_pengguna(pengguna_id).await),
        kode_obat: kode.to_owned(),
        nama_obat: nama.to_owned(),
        qty_sebelum: sebelum.to_string(),
        qty_mutasi: hasil.mutasi.to_string(),
        qty_sesudah: sesudah.to_string(),
        jenis_penyesuaian: hasil.jenis.to_owned(),
        jenis_gudang: Some(jenis_gudang.to_owned()),
        alasan: alasan.to_owned(),
        user_input_name: nama_pengguna(pengguna_id).await,
    })
    .await?;

    Ok(())
}

/// Ringkasan stok barang per kode dan nama.
fn ringkas_obat(stok: &[StokBarang]) -> Vec<BarisStok> {
    let mut peta: std::collections::BTreeMap<(String, String), i64> = Default::default();
    for baris in stok {
        *peta
            .entry((baris.kode_obat_alkes.clone(), baris.nama_obat_alkes.clone()))
            .or_default() += baris.qty;
    }
    peta.into_iter()
        .map(|((kode, nama), total)| BarisStok {
            kode_obat_alkes: kode,
            nama_obat_alkes: nama,
            total_stok: total,
        })
        .collect()
}

/// Ringkasan stok obat klinik per kode dan nama.
fn ringkas_obat_klinik(stok: &[StokObatKlinik]) -> Vec<BarisStok> {
    let mut peta: std::collections::BTreeMap<(String, String), i64> = Default::default();
    for baris in stok {
        *peta
            .entry((baris.kode_obat_alkes.clone(), baris.nama_obat_alkes.clone()))
            .or_default() += baris.qty.parse::<i64>().unwrap_or(0);
    }
    peta.into_iter()
        .map(|((kode, nama), total)| BarisStok {
            kode_obat_alkes: kode,
            nama_obat_alkes: nama,
            total_stok: total,
        })
        .collect()
}

/// Ringkasan stok inventaris utama per kode dan nama.
fn ringkas_inventaris(stok: &[StokInventaris]) -> Vec<BarisStokInventaris> {
    let mut peta: std::collections::BTreeMap<(String, String), i64> = Default::default();
    for baris in stok {
        *peta
            .entry((baris.kode_barang.clone(), baris.nama_barang.clone()))
            .or_default() += baris.qty_barang;
    }
    peta.into_iter()
        .map(|((kode, nama), total)| BarisStokInventaris {
            kode,
            nama,
            total_stok: total,
        })
        .collect()
}

/// Ringkasan stok inventaris klinik per kode dan nama.
fn ringkas_inventaris_klinik(stok: &[StokInventarisKlinik]) -> Vec<BarisStokInventaris> {
    let mut peta: std::collections::BTreeMap<(String, String), i64> = Default::default();
    for baris in stok {
        *peta
            .entry((baris.kode_barang.clone(), baris.nama_barang.clone()))
            .or_default() += baris.qty_barang;
    }
    peta.into_iter()
        .map(|((kode, nama), total)| BarisStokInventaris {
            kode,
            nama,
            total_stok: total,
        })
        .collect()
}

/// Serialisasi pembantu; galatnya jangan diam-diam.
fn nilai<T: serde::Serialize>(data: &T) -> laravel::Result<serde_json::Value> {
    serde_json::to_value(data).map_err(|e| laravel::Error::msg(e.to_string()))
}
