//! Endpoint server-ke-server (`/api/gudang-utama/*` dan `/api/gudang-klinik/*`) yang
//! dilindungi kunci API (`Gudang_utama_Controller` dan `Gudang_Klinik_Controller`
//! aplikasi lama). Instalasi klinik dan gudang utama kini berbagi satu basis data,
//! sehingga jalur HTTP ke instalasi luar tidak disalin; bentuk JSON-nya tetap sama.

use laravel::db::values;
use laravel::model::create;
use serde::Serialize;
use serde_json::json;

use super::{
    models::{
        DaftarBarang, PermintaanBarang, PermintaanBarangDetail, PermintaanBarangKonfirmasi, SettingHargaJualUtama,
        StokBarang, StokInventaris,
    },
    pengaturan_gudang::{gudang_utama_aktif, hari_ini, nama_pengguna},
};

/// Masukan pembaruan stok lewat API gudang utama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanUpdateStok {
    #[validate(required, max_length(255))]
    pub kode_obat: String,
    #[validate(required)]
    pub qty: f64,
    #[validate(required)]
    #[serde(rename = "type")]
    pub tipe: String,
    pub keterangan: Option<String>,
}

/// Masukan sinkron stok massal.
#[laravel::input]
#[validate(anyone)]
pub struct ItemSinkron {
    #[validate(required, max_length(255))]
    pub kode_obat: String,
    #[validate(required, min_value(0))]
    pub qty: f64,
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanSinkron {
    #[validate(required, max_items(1000))]
    pub items: Vec<ItemSinkron>,
}

/// Masukan permintaan barang lewat API gudang utama.
#[laravel::input]
#[validate(anyone)]
#[derive(Serialize)]
pub struct ItemPermintaanApi {
    #[validate(required, max_length(255))]
    pub kode_barang: String,
    #[validate(required, max_length(255))]
    pub nama_barang: String,
    #[validate(min_value(1))]
    pub jumlah: i64,
    #[validate(required)]
    pub jenis_barang: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanPermintaanApi {
    #[validate(required, max_length(255))]
    pub kode_request: String,
    #[validate(required, max_length(255))]
    pub kode_klinik: String,
    #[validate(required, max_length(255))]
    pub nama_klinik: String,
    #[validate(required)]
    pub status: String,
    #[validate(required, max_items(200))]
    pub items: Vec<ItemPermintaanApi>,
}

/// Masukan perubahan status permintaan dari gudang utama.
#[laravel::input]
#[validate(anyone)]
pub struct ItemStatusPermintaan {
    #[validate(max_length(255))]
    pub kode_obat_alkes: Option<String>,
    #[validate(max_length(255))]
    pub kode_obat: Option<String>,
    #[validate(max_length(255))]
    pub nama_obat_alkes: Option<String>,
    pub qty: Option<i64>,
    pub jenis_barang: Option<String>,
    pub tanggal_terima_obat: Option<String>,
    pub expired: Option<String>,
    pub harga_dasar: Option<i64>,
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanStatusPermintaan {
    #[validate(required, max_length(255))]
    pub kode_request: String,
    #[validate(required)]
    pub status: String,
    pub items: Option<Vec<ItemStatusPermintaan>>,
}

/// Masukan konfirmasi permintaan yang dikirim gudang utama ke klinik.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanKonfirmasiKlinik {
    #[validate(required, max_length(255))]
    pub kode_request: String,
    pub tanggal_input: Option<String>,
    pub detail_tanggal: Option<String>,
    pub kode_klinik: Option<String>,
    pub nama_klinik: Option<String>,
}

/// Masukan proses permintaan yang dikirim gudang utama ke klinik.
#[laravel::input]
#[validate(anyone)]
pub struct ItemProsesKlinik {
    #[validate(required, max_length(255))]
    pub kode_obat: String,
    #[validate(min_value(1))]
    pub jumlah: i64,
    pub jenis_barang: Option<String>,
    pub nama_obat_alkes: Option<String>,
    pub nama_obat: Option<String>,
    pub harga_dasar: Option<String>,
    pub tanggal_terima_obat: Option<String>,
    pub expired: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanProsesKlinik {
    #[validate(required, max_items(500))]
    pub items: Vec<ItemProsesKlinik>,
    #[validate(required, max_length(255))]
    pub kode_request: String,
    #[validate(max_length(255))]
    pub tanggal_request: Option<String>,
    #[validate(max_length(255))]
    pub nama_klinik: Option<String>,
}

/// Stok gabungan satu barang di gudang utama (rute lama `/api/gudang-utama/stok/{kode}`).
pub async fn stok(kode: &str) -> laravel::Result<serde_json::Value> {
    let baris: Vec<StokBarang> = StokBarang::query()
        .filter(StokBarang::kode_obat_alkes.eq(kode))
        .get()
        .await?;
    if baris.is_empty() {
        return Ok(json!({ "success": false, "error": "Data stok tidak ditemukan", "sumber": "lokal" }));
    }

    let nearest_expired = baris.iter().map(|b| b.expired.as_str()).filter(|e| !e.is_empty()).min();
    let pertama = &baris[0];

    Ok(json!({
        "success": true,
        "data": {
            "kode_obat": pertama.kode_obat_alkes,
            "nama_obat": pertama.nama_obat_alkes,
            "stok": baris.iter().map(|b| b.qty).sum::<i64>(),
            "expired": nearest_expired,
            "satuan": serde_json::Value::Null,
            "sumber": "lokal",
        }
    }))
}

/// Info lengkap satu barang (rute lama `/api/gudang-utama/info-barang/{kode}`).
pub async fn info_barang(kode: &str) -> laravel::Result<serde_json::Value> {
    let Some(barang) = DaftarBarang::query()
        .filter(DaftarBarang::kode.eq(kode))
        .first()
        .await?
    else {
        return Ok(json!({ "success": false, "error": "Data barang tidak ditemukan", "sumber": "lokal" }));
    };
    let stok: Option<StokBarang> = StokBarang::query()
        .filter(StokBarang::kode_obat_alkes.eq(kode))
        .first()
        .await?;

    Ok(json!({
        "success": true,
        "data": {
            "kode_obat": barang.kode,
            "nama_obat": barang.nama,
            "harga_dasar": 0,
            "harga_jual": 0,
            "satuan": barang.satuan,
            "jenis": barang.jenis_barang,
            "stok": stok.as_ref().map(|s| s.qty).unwrap_or(0),
            "expired": stok.as_ref().map(|s| s.expired.clone()),
            "sumber": "lokal",
        }
    }))
}

/// Harga jual gudang utama (rute lama `/api/gudang-utama/harga-jual`).
pub async fn harga_jual() -> laravel::Result<serde_json::Value> {
    let Some(pengaturan) = SettingHargaJualUtama::query().first().await? else {
        return Ok(json!({ "success": false, "message": "Tidak ada harga di gudang utama" }));
    };

    Ok(json!({
        "success": true,
        "message": "Data harga jual berhasil diambil dari Gudang Utama",
        "data": serde_json::to_value(&pengaturan).expect("pengaturan terserialisasi"),
    }))
}

/// Daftar barang lengkap beserta stoknya (rute lama `/api/gudang-utama/daftar-barang`).
pub async fn daftar_barang() -> laravel::Result<serde_json::Value> {
    if !gudang_utama_aktif().await? {
        return Ok(json!({ "success": false, "message": "Gudang utama tidak aktif", "data": [], "total": 0 }));
    }

    let barang: Vec<DaftarBarang> = DaftarBarang::query().order_by(DaftarBarang::nama).get().await?;
    let stok: Vec<StokBarang> = StokBarang::query().get().await?;
    let mut total_stok: std::collections::BTreeMap<String, i64> = Default::default();
    for baris in &stok {
        *total_stok.entry(baris.kode_obat_alkes.clone()).or_default() += baris.qty;
    }

    let data: Vec<serde_json::Value> = barang
        .into_iter()
        .map(|b| {
            let mut nilai = serde_json::to_value(&b).expect("barang terserialisasi");
            nilai["stok"] = json!(total_stok.get(b.kode.as_deref().unwrap_or("")).copied().unwrap_or(0));
            nilai
        })
        .collect();
    let total = data.len();

    Ok(
        json!({ "success": true, "message": "Data daftar barang berhasil diambil", "data": data, "total": total, "sumber": "lokal" }),
    )
}

/// Sinkron stok massal: tiap kode yang dikenal ditetapkan qty-nya.
pub async fn sinkron_stok(masukan: MasukanSinkron) -> laravel::Result<serde_json::Value> {
    if !gudang_utama_aktif().await? {
        return Ok(json!({ "success": false, "error": "Sync hanya bisa dilakukan dari gudang utama" }));
    }

    let mut synced = Vec::new();
    let mut errors = Vec::new();
    for item in &masukan.items {
        match StokBarang::query()
            .filter(StokBarang::kode_obat_alkes.eq(&item.kode_obat))
            .first()
            .await?
        {
            Some(mut stok) => {
                stok.update_values(values! { qty: item.qty as i64 }).await?;
                synced.push(item.kode_obat.clone());
            }
            None => errors.push(json!({ "kode_obat": item.kode_obat, "error": "Barang tidak ditemukan" })),
        }
    }

    Ok(json!({
        "success": true,
        "data": {
            "synced": synced,
            "errors": errors,
            "total_synced": synced.len(),
            "total_errors": errors.len(),
        }
    }))
}

/// Perbarui stok satu barang: tambah, kurangi, atau tetapkan.
pub async fn perbarui_stok(masukan: MasukanUpdateStok) -> laravel::Result<serde_json::Value> {
    if !gudang_utama_aktif().await? {
        return Ok(json!({ "success": false, "error": "Update stok hanya bisa dilakukan di gudang utama" }));
    }

    let Some(mut stok) = StokBarang::query()
        .filter(StokBarang::kode_obat_alkes.eq(&masukan.kode_obat))
        .first()
        .await?
    else {
        return Ok(json!({ "success": false, "error": "Barang tidak ditemukan" }));
    };

    let lama = stok.qty;
    let baru = match masukan.tipe.as_str() {
        "add" => lama + masukan.qty as i64,
        "subtract" => {
            let baru = lama - masukan.qty as i64;
            if baru < 0 {
                return Ok(json!({ "success": false, "error": "Stok tidak mencukupi" }));
            }
            baru
        }
        _ => masukan.qty as i64,
    };
    stok.update_values(values! { qty: baru }).await?;

    Ok(json!({
        "success": true,
        "data": { "kode_obat": masukan.kode_obat, "old_qty": lama, "new_qty": baru, "type": masukan.tipe },
    }))
}

/// Permintaan barang baru dari klinik lewat API gudang utama.
pub async fn buat_permintaan(pengguna_id: i64, masukan: MasukanPermintaanApi) -> laravel::Result<serde_json::Value> {
    if PermintaanBarang::query()
        .filter(PermintaanBarang::kode_request.eq(&masukan.kode_request))
        .exists()
        .await?
    {
        return Ok(json!({ "success": false, "message": "The kode request has already been taken." }));
    }

    create!(PermintaanBarang {
        user_input: Some(nama_pengguna(pengguna_id).await),
        kode_request: masukan.kode_request.clone(),
        kode_klinik: masukan.kode_klinik.clone(),
        nama_klinik: masukan.nama_klinik.clone(),
        status: masukan.status.clone(),
        tanggal_input: hari_ini().to_string(),
    })
    .await?;

    for item in &masukan.items {
        create!(PermintaanBarangDetail {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_request: masukan.kode_request.clone(),
            kode_obat_alkes: item.kode_barang.clone(),
            nama_obat_alkes: item.nama_barang.clone(),
            qty: item.jumlah,
            jenis_barang: Some(item.jenis_barang.clone()),
        })
        .await?;
    }

    super::realtime::kabarkan(&masukan.kode_request, "kirim");

    Ok(json!({
        "success": true,
        "message": "Permintaan barang berhasil dibuat",
        "data": {
            "kode_request": masukan.kode_request,
            "kode_klinik": masukan.kode_klinik,
            "nama_klinik": masukan.nama_klinik,
            "status": masukan.status,
            "tanggal_input": hari_ini().to_string(),
            "items": masukan.items,
        }
    }))
}

/// Perbarui status permintaan dari gudang utama: 3 diterima, 4 ditolak dengan
/// pengembalian stok.
pub async fn perbarui_status_permintaan(
    pengguna_id: i64,
    masukan: MasukanStatusPermintaan,
) -> laravel::Result<serde_json::Value> {
    let Some(mut permintaan) = PermintaanBarang::query()
        .filter(PermintaanBarang::kode_request.eq(&masukan.kode_request))
        .first()
        .await?
    else {
        return Ok(json!({ "success": false, "message": "Permintaan tidak ditemukan di gudang utama" }));
    };

    if masukan.status == "3" {
        permintaan.update_values(values! { status: "3" }).await?;

        super::realtime::kabarkan(&masukan.kode_request, "terima");

        return Ok(json!({
            "success": true,
            "message": "Status permintaan diperbarui menjadi diterima",
            "data": { "kode_request": permintaan.kode_request, "status": permintaan.status },
        }));
    }

    if masukan.status == "4" {
        kembalikan_stok_ditolak(pengguna_id, &masukan).await?;

        permintaan.update_values(values! { status: "4" }).await?;

        super::realtime::kabarkan(&masukan.kode_request, "tolak");

        return Ok(json!({
            "success": true,
            "message": "Stok berhasil dikembalikan dan status permintaan diperbarui menjadi ditolak",
            "data": { "kode_request": permintaan.kode_request, "status": permintaan.status },
        }));
    }

    Ok(json!({ "success": false, "message": "Status tidak valid" }))
}

/// Kembalikan stok tiap item permintaan yang ditolak ke stok lokalnya.
async fn kembalikan_stok_ditolak(pengguna_id: i64, masukan: &MasukanStatusPermintaan) -> laravel::Result<()> {
    for item in masukan.items.iter().flatten() {
        let kode = item.kode_obat_alkes.clone().or(item.kode_obat.clone());
        let Some(kode) = kode else { continue };
        let Some(qty) = item.qty.filter(|qty| *qty > 0) else {
            continue;
        };
        let jenis = item.jenis_barang.clone().unwrap_or_else(|| "obat".to_owned());

        if jenis == "inventaris" {
            kembalikan_ke_stok_inventaris(pengguna_id, &masukan.kode_request, item, kode, qty).await?;
        } else {
            kembalikan_ke_stok_barang(pengguna_id, item, kode, qty).await?;
        }
    }

    Ok(())
}

/// Kembalikan satu item inventaris yang ditolak sebagai baris `StokInventaris`.
async fn kembalikan_ke_stok_inventaris(
    pengguna_id: i64,
    kode_request: &str,
    item: &ItemStatusPermintaan,
    kode: String,
    qty: i64,
) -> laravel::Result<()> {
    create!(StokInventaris {
        user_input: Some(nama_pengguna(pengguna_id).await),
        kode_pembelian: kode_request.to_owned(),
        kode_barang: kode,
        nama_barang: item.nama_obat_alkes.clone().unwrap_or_default(),
        kategori_barang: "inventaris".to_owned(),
        jenis_barang: "inventaris".to_owned(),
        qty_barang: qty,
        harga_barang: item.harga_dasar.unwrap_or(0).to_string(),
        masa_akhir_penggunaan: item.expired.clone().unwrap_or_default(),
        tanggal_pembelian: item.tanggal_terima_obat.clone().unwrap_or_default(),
        detail_barang: String::new(),
        lokasi: None,
        penanggung_jawab: None,
        kondisi: None,
        no_seri: None,
    })
    .await?;

    Ok(())
}

/// Kembalikan satu item obat yang ditolak sebagai baris `StokBarang`.
async fn kembalikan_ke_stok_barang(
    pengguna_id: i64,
    item: &ItemStatusPermintaan,
    kode: String,
    qty: i64,
) -> laravel::Result<()> {
    create!(StokBarang {
        user_input: Some(nama_pengguna(pengguna_id).await),
        kode_obat_alkes: kode,
        nama_obat_alkes: item.nama_obat_alkes.clone().unwrap_or_default(),
        qty,
        tanggal_terima_obat: item
            .tanggal_terima_obat
            .clone()
            .unwrap_or_else(|| hari_ini().to_string()),
        expired: item.expired.clone().unwrap_or_default(),
        nomor_seri: None,
    })
    .await?;

    Ok(())
}

/// Konfirmasi permintaan di sisi klinik (dikirim gudang utama): status menjadi 1,
/// atau dibuat bila belum ada.
pub async fn konfirmasi_permintaan(masukan: MasukanKonfirmasiKlinik) -> laravel::Result<serde_json::Value> {
    let tanggal = masukan.tanggal_input.clone().or(masukan.detail_tanggal.clone());

    let permintaan = match PermintaanBarang::query()
        .filter(PermintaanBarang::kode_request.eq(&masukan.kode_request))
        .first()
        .await?
    {
        Some(mut permintaan) => {
            permintaan.update_values(values! { status: "1" }).await?;
            permintaan
        }
        None => {
            create!(PermintaanBarang {
                user_input: None,
                kode_request: masukan.kode_request.clone(),
                kode_klinik: masukan.kode_klinik.clone().unwrap_or_default(),
                nama_klinik: masukan.nama_klinik.clone().unwrap_or_default(),
                status: "1".to_owned(),
                tanggal_input: tanggal.clone().unwrap_or_else(|| hari_ini().to_string()),
            })
            .await?
        }
    };

    Ok(json!({
        "success": true,
        "message": "Status permintaan di klinik dikonfirmasi",
        "data": {
            "kode_request": permintaan.kode_request,
            "kode_klinik": permintaan.kode_klinik,
            "status": permintaan.status,
            "tanggal_input": permintaan.tanggal_input,
        },
    }))
}

/// Proses permintaan di sisi klinik: status menjadi 2 dan konfirmasi penerimaannya
/// dibuat dari data gudang utama.
pub async fn proses_permintaan_klinik(masukan: MasukanProsesKlinik) -> laravel::Result<serde_json::Value> {
    let Some(mut permintaan) = PermintaanBarang::query()
        .filter(PermintaanBarang::kode_request.eq(&masukan.kode_request))
        .first()
        .await?
    else {
        return Ok(json!({ "success": false, "message": "Data tidak valid atau tidak ditemukan!" }));
    };
    permintaan.update_values(values! { status: "2" }).await?;

    let tanggal = masukan
        .tanggal_request
        .clone()
        .unwrap_or_else(|| hari_ini().to_string());
    let klinik = masukan
        .nama_klinik
        .clone()
        .unwrap_or_else(|| permintaan.nama_klinik.clone());
    for item in &masukan.items {
        if item.jumlah <= 0 {
            continue;
        }
        buat_konfirmasi_proses_klinik(&masukan.kode_request, &klinik, &tanggal, item).await?;
    }

    Ok(json!({ "success": true, "message": "Permintaan berhasil diproses oleh klinik!", "data": masukan.kode_request }))
}

/// Buat satu baris konfirmasi penerimaan klinik dari satu item proses.
async fn buat_konfirmasi_proses_klinik(
    kode_request: &str,
    klinik: &str,
    tanggal: &str,
    item: &ItemProsesKlinik,
) -> laravel::Result<()> {
    create!(PermintaanBarangKonfirmasi {
        user_input: None,
        kode_request: kode_request.to_owned(),
        nama_klinik: klinik.to_owned(),
        tanggal_request: tanggal.to_owned(),
        kode_obat_alkes: item.kode_obat.clone(),
        nama_obat_alkes: item
            .nama_obat_alkes
            .clone()
            .or(item.nama_obat.clone())
            .unwrap_or_default(),
        harga_dasar: item
            .harga_dasar
            .clone()
            .map(|t| super::domain::angka_dari(&t) as i64)
            .unwrap_or(0)
            .to_string(),
        qty: item.jumlah,
        jenis_barang: Some(item.jenis_barang.clone().unwrap_or_else(|| "obat".to_owned())),
        tanggal_terima_obat: item
            .tanggal_terima_obat
            .clone()
            .unwrap_or_else(|| hari_ini().to_string()),
        expired: item
            .expired
            .clone()
            .and_then(|teks| teks.parse::<jiff::Timestamp>().ok()),
    })
    .await?;

    Ok(())
}
