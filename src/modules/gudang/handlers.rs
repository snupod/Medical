//! Handler modul `gudang`: menerjemahkan HTTP menjadi panggilan aksi. Path, prop, dan
//! balasannya sama dengan aplikasi lama (grup `gudang`, `pembelian`, `datamaster/gudang`,
//! `aset` di `routes/web.php` dan grup sesi `api` milik gudang); endpoint gudang utama
//! dan gudang klinik dijaga kunci API, bukan sesi.

use laravel::auth::Authenticate;
use laravel::http::Json;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::modules::akses::{User, can, kunci_api_gudang, pastikan_modul};

use super::barang as daftar_barang_aksi;
use super::{api_gudang, aset, gudang_stok, harga, master, pembelian, pengeluaran, permintaan, realtime, stok};

/// Saringan halaman daftar barang gudang.
#[laravel::query]
pub struct SaringanBarang {
    pub cari: Option<String>,
}

/// Saringan halaman opname.
#[laravel::query]
pub struct SaringanOpname {
    pub ruang: Option<String>,
}

/// Saringan halaman data barang keluar.
#[laravel::query]
pub struct SaringanKeluar {
    #[default = 1]
    pub page: u64,
    #[default = 10]
    pub per_page: u64,
    pub search: Option<String>,
}

// ---- Halaman stok dan penyesuaiannya ----

pub async fn halaman_stok_barang() -> laravel::Result<Page> {
    stok::halaman_barang().await
}

pub async fn penyesuaian_stok_barang(
    pengguna: Authenticated<User>,
    Valid(input): Valid<stok::MasukanPenyesuaianBarang>,
) -> laravel::Result<Response> {
    let balasan = stok::penyesuaian_barang(pengguna.id, input).await?;

    Ok(Json(balasan).with_status(201).into_response())
}

pub async fn halaman_stok_inventaris() -> laravel::Result<Page> {
    stok::halaman_inventaris().await
}

pub async fn penyesuaian_stok_inventaris(
    pengguna: Authenticated<User>,
    Valid(input): Valid<stok::MasukanPenyesuaianInventaris>,
) -> laravel::Result<Response> {
    let balasan = stok::penyesuaian_inventaris(pengguna.id, input).await?;

    Ok(Json(balasan).with_status(201).into_response())
}

pub async fn halaman_stok_obat_klinik() -> laravel::Result<Page> {
    stok::halaman_obat_klinik().await
}

pub async fn penyesuaian_stok_obat_klinik(
    pengguna: Authenticated<User>,
    Valid(input): Valid<stok::MasukanPenyesuaianBarang>,
) -> laravel::Result<Response> {
    let balasan = stok::penyesuaian_obat_klinik(pengguna.id, input).await?;

    Ok(Json(balasan).with_status(201).into_response())
}

pub async fn halaman_stok_inventaris_klinik() -> laravel::Result<Page> {
    stok::halaman_inventaris_klinik().await
}

pub async fn penyesuaian_stok_inventaris_klinik(
    pengguna: Authenticated<User>,
    Valid(input): Valid<stok::MasukanPenyesuaianInventaris>,
) -> laravel::Result<Response> {
    let balasan = stok::penyesuaian_inventaris_klinik(pengguna.id, input).await?;

    Ok(Json(balasan).with_status(201).into_response())
}

// ---- Permintaan barang ----

pub async fn halaman_permintaan() -> laravel::Result<Page> {
    permintaan::halaman().await
}

/// Halaman cetak faktur pengiriman satu permintaan; peramban mencetaknya sendiri.
pub async fn cetak_faktur_pengiriman(Params(kode_request): Params<String>) -> laravel::Result<Page> {
    let cetak = permintaan::data_cetak(&kode_request).await?;

    Ok(inertia::render(
        "module/gudang/permintaan-barang/cetak",
        json!({ "cetak": cetak }),
    ))
}

pub async fn simpan_permintaan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<permintaan::MasukanPermintaan>,
) -> laravel::Result<Redirect> {
    permintaan::buat(pengguna.id, input).await?;
    let master = super::pengaturan_gudang::gudang_utama_aktif().await?;
    let pesan = if master {
        "Permintaan barang berhasil dibuat dan dikirim ke Master Gudang!"
    } else {
        "Permintaan barang berhasil dikirim ke gudang utama!"
    };

    Ok(Redirect::back().with("success", pesan))
}

pub async fn halaman_daftar_permintaan() -> laravel::Result<Page> {
    permintaan::halaman_daftar().await
}

pub async fn konfirmasi_permintaan(Valid(input): Valid<MasukanKodeTanggal>) -> laravel::Result<Json<Value>> {
    Ok(Json(
        permintaan::konfirmasi(&input.detail_kode_request, &input.detail_tanggal).await?,
    ))
}

/// Masukan konfirmasi permintaan; `detail_tanggal` disertakan seperti form lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanKodeTanggal {
    #[validate(required, max_length(255))]
    pub detail_kode_request: String,
    #[validate(required, max_length(255))]
    pub detail_tanggal: String,
}

pub async fn halaman_data_keluar(request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<SaringanKeluar>().await?;

    permintaan::halaman_data_keluar(saringan.search, saringan.page, saringan.per_page).await
}

// ---- Pengeluaran barang ----

pub async fn halaman_pengeluaran() -> laravel::Result<Page> {
    pengeluaran::halaman().await
}

pub async fn simpan_pengeluaran(
    pengguna: Authenticated<User>,
    Valid(input): Valid<pengeluaran::MasukanPengeluaran>,
) -> laravel::Result<Redirect> {
    pengeluaran::simpan(pengguna.id, input).await?;

    Ok(Redirect::back().with("success", "Pengeluaran barang berhasil disimpan"))
}

pub async fn kode_pengeluaran(Valid(input): Valid<MasukanJenisPengeluaran>) -> laravel::Result<Json<Value>> {
    let kode = pengeluaran::kode_berikutnya(&input.jenis_pengeluaran).await?;

    Ok(Json(
        json!({ "success": true, "kode": kode, "jenis_pengeluaran": input.jenis_pengeluaran }),
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanJenisPengeluaran {
    #[validate(required, max_length(50))]
    pub jenis_pengeluaran: String,
}

pub async fn daftar_pembelian_json() -> laravel::Result<Json<Value>> {
    Ok(Json(pengeluaran::daftar_pembelian().await?))
}

pub async fn daftar_rincian_pembelian_json() -> laravel::Result<Json<Value>> {
    Ok(Json(pengeluaran::daftar_rincian_pembelian().await?))
}

// ---- Pembelian ----

pub async fn halaman_pembelian() -> laravel::Result<Page> {
    pembelian::halaman().await
}

/// Halaman cetak faktur pembelian; peramban mencetaknya sendiri.
pub async fn cetak_pembelian(Params(nomor_faktur): Params<String>) -> laravel::Result<Page> {
    let cetak = pembelian::data_cetak(&nomor_faktur).await?;

    Ok(inertia::render("module/pembelian/cetak", json!({ "cetak": cetak })))
}

pub async fn simpan_pembelian(
    pengguna: Authenticated<User>,
    Valid(input): Valid<pembelian::MasukanPembelian>,
) -> laravel::Result<Json<Value>> {
    Ok(Json(pembelian::simpan(pengguna.id, input).await?))
}

pub async fn nomor_faktur(Valid(input): Valid<MasukanJenisPembelian>) -> laravel::Result<Json<Value>> {
    let nomor = pembelian::nomor_faktur(&input.jenis_pembelian).await?;

    Ok(Json(
        json!({ "success": true, "nomor_faktur": nomor, "jenis_pembelian": input.jenis_pembelian }),
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanJenisPembelian {
    #[validate(required, max_length(50))]
    pub jenis_pembelian: String,
}

pub async fn nomor_inventaris() -> laravel::Result<Json<Value>> {
    let nomor = pembelian::nomor_faktur("inventaris").await?;

    Ok(Json(
        json!({ "success": true, "nomor_faktur": nomor, "message": "Nomor inventaris berhasil di-generate" }),
    ))
}

// ---- Domain gudang: barang, mutasi, BHP, opname ----

pub async fn halaman_barang_gudang(request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<SaringanBarang>().await?;

    gudang_stok::halaman_barang(saringan.cari).await
}

pub async fn simpan_barang_gudang(Valid(input): Valid<gudang_stok::MasukanGudangBarang>) -> laravel::Result<Redirect> {
    gudang_stok::tambah_barang(input).await?;

    Ok(Redirect::back().with("success", "Barang gudang berhasil disimpan."))
}

pub async fn ubah_barang_gudang(
    Params(id): Params<i64>,
    Valid(input): Valid<gudang_stok::MasukanGudangBarang>,
) -> laravel::Result<Redirect> {
    gudang_stok::perbarui_barang(id, input).await?;

    Ok(Redirect::back().with("success", "Barang gudang diperbarui."))
}

pub async fn halaman_mutasi_barang(Params(id): Params<i64>) -> laravel::Result<Page> {
    gudang_stok::halaman_mutasi(id).await
}

pub async fn keluarkan_barang(
    pengguna: Authenticated<User>,
    Valid(input): Valid<gudang_stok::MasukanBhp>,
) -> laravel::Result<Redirect> {
    match gudang_stok::keluarkan_bhp(pengguna.id, input).await {
        Ok(jumlah) => Ok(Redirect::back().with("success", format!("Barang keluar: {jumlah} mutasi ledger."))),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn halaman_opname(request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<SaringanOpname>().await?;

    gudang_stok::halaman_opname(saringan.ruang).await
}

pub async fn buat_opname(
    pengguna: Authenticated<User>,
    Valid(input): Valid<gudang_stok::MasukanOpname>,
) -> laravel::Result<Redirect> {
    let opname = gudang_stok::buat_opname(pengguna.id, input).await?;

    Ok(Redirect::to(format!("/gudang/opname/{id}", id = opname.id))
        .with("success", format!("Opname {} dibuat.", opname.id)))
}

pub async fn detail_opname(Params(id): Params<i64>) -> laravel::Result<Page> {
    gudang_stok::detail_opname(id).await
}

pub async fn finalkan_opname(
    pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<gudang_stok::MasukanFinalOpname>,
) -> laravel::Result<Redirect> {
    match gudang_stok::finalkan_opname(id, pengguna.id, &input.hasil).await {
        Ok(()) => Ok(Redirect::back().with("success", "Opname difinalkan; selisih menjadi mutasi penyesuaian stok.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn batalkan_opname(
    Params(id): Params<i64>,
    Valid(input): Valid<gudang_stok::MasukanBatalOpname>,
) -> laravel::Result<Redirect> {
    match gudang_stok::batalkan_opname(id, input).await {
        Ok(()) => Ok(Redirect::back().with("success", "Opname dibatalkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

// ---- Aset ----

pub async fn halaman_aset() -> laravel::Result<Page> {
    aset::halaman().await
}

pub async fn simpan_aset(Valid(input): Valid<aset::MasukanAset>) -> laravel::Result<Redirect> {
    aset::tambah(input).await?;

    Ok(Redirect::back())
}

pub async fn pindah_aset(
    Params(id): Params<i64>,
    Valid(input): Valid<aset::MasukanPindah>,
) -> laravel::Result<Redirect> {
    aset::pindahkan(id, input).await?;

    Ok(Redirect::back())
}

pub async fn opname_aset(
    Params(id): Params<i64>,
    Valid(input): Valid<aset::MasukanOpnameAset>,
) -> laravel::Result<Redirect> {
    match aset::opname(id, input).await {
        Ok(()) => Ok(Redirect::back()),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

// ---- Datamaster gudang ----

pub async fn halaman_satuan() -> laravel::Result<Page> {
    master::halaman_satuan().await
}

pub async fn simpan_satuan(Valid(input): Valid<master::MasukanNama>) -> laravel::Result<Redirect> {
    master::tambah_satuan(input).await?;

    Ok(Redirect::back().with("success", "Data Satuan Barang berhasil ditambahkan"))
}

pub async fn ubah_satuan(
    Params(id): Params<i64>,
    Valid(input): Valid<master::MasukanNama>,
) -> laravel::Result<Redirect> {
    master::ubah_satuan(id, &input.nama).await?;

    Ok(Redirect::back().with("success", "Data Satuan Barang berhasil diupdate"))
}

pub async fn hapus_satuan(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    master::hapus_satuan(id).await?;

    Ok(Redirect::back().with("success", "Data Satuan Barang berhasil dihapus"))
}

pub async fn halaman_kategori() -> laravel::Result<Page> {
    master::halaman_kategori().await
}

pub async fn simpan_kategori(Valid(input): Valid<master::MasukanNama>) -> laravel::Result<Redirect> {
    master::tambah_kategori(input).await?;

    Ok(Redirect::back().with("success", "Data Kategori Barang berhasil ditambahkan"))
}

pub async fn ubah_kategori(
    Params(id): Params<i64>,
    Valid(input): Valid<master::MasukanNama>,
) -> laravel::Result<Redirect> {
    master::ubah_kategori(id, &input.nama).await?;

    Ok(Redirect::back().with("success", "Data Kategori Barang berhasil diupdate"))
}

pub async fn hapus_kategori(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    master::hapus_kategori(id).await?;

    Ok(Redirect::back().with("success", "Data Kategori Barang berhasil dihapus"))
}

pub async fn halaman_supplier() -> laravel::Result<Page> {
    master::halaman_supplier().await
}

pub async fn simpan_supplier(Valid(input): Valid<master::MasukanSupplier>) -> laravel::Result<Redirect> {
    master::tambah_supplier(input).await?;

    Ok(Redirect::back().with("success", "Data Supplier berhasil ditambahkan"))
}

pub async fn ubah_supplier(
    Params(id): Params<i64>,
    Valid(input): Valid<master::MasukanSupplier>,
) -> laravel::Result<Redirect> {
    master::ubah_supplier(id, input).await?;

    Ok(Redirect::back().with("success", "Data Supplier berhasil diupdate"))
}

pub async fn hapus_supplier(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    master::hapus_supplier(id).await?;

    Ok(Redirect::back().with("success", "Data Supplier berhasil dihapus"))
}

pub async fn halaman_harga_jual() -> laravel::Result<Page> {
    harga::halaman_utama().await
}

pub async fn simpan_harga_jual(Valid(input): Valid<harga::MasukanRiwayatHarga>) -> laravel::Result<Redirect> {
    harga::tambah_harga_jual(input).await?;

    Ok(Redirect::back().with("success", "Data Daftar Harga Jual berhasil ditambahkan"))
}

pub async fn ubah_harga_jual(
    Params(id): Params<i64>,
    Valid(input): Valid<harga::MasukanRiwayatHarga>,
) -> laravel::Result<Redirect> {
    harga::ubah_harga_jual(id, input).await?;

    Ok(Redirect::back().with("success", "Data Daftar Harga Jual berhasil diupdate"))
}

pub async fn hapus_harga_jual(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    harga::hapus_harga_jual(id).await?;

    Ok(Redirect::back().with("success", "Data Daftar Harga Jual berhasil dihapus"))
}

pub async fn halaman_harga_jual_klinik() -> laravel::Result<Page> {
    harga::halaman_klinik().await
}

pub async fn simpan_harga_jual_klinik(Valid(input): Valid<harga::MasukanRiwayatHarga>) -> laravel::Result<Redirect> {
    harga::tambah_harga_jual_klinik(input).await?;

    Ok(Redirect::back().with("success", "Data Daftar Harga Jual Klinik berhasil ditambahkan"))
}

pub async fn ubah_harga_jual_klinik(
    Params(id): Params<i64>,
    Valid(input): Valid<harga::MasukanRiwayatHarga>,
) -> laravel::Result<Redirect> {
    harga::ubah_harga_jual_klinik(id, input).await?;

    Ok(Redirect::back().with("success", "Data Daftar Harga Jual Klinik berhasil diupdate"))
}

pub async fn hapus_harga_jual_klinik(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    harga::hapus_harga_jual_klinik(id).await?;

    Ok(Redirect::back().with("success", "Data Daftar Harga Jual Klinik berhasil dihapus"))
}

pub async fn ubah_harga_utama(
    Params(_id): Params<i64>,
    Valid(input): Valid<harga::MasukanHargaUtama>,
) -> laravel::Result<Redirect> {
    harga::ubah_harga_utama(input).await?;

    Ok(Redirect::back().with("success", "Setting Harga Jual Utama berhasil diupdate"))
}

pub async fn hapus_harga_utama(Params(_id): Params<i64>) -> laravel::Result<Redirect> {
    harga::hapus_harga_utama().await?;

    Ok(Redirect::back().with("success", "Setting Harga Jual Utama berhasil dihapus"))
}

pub async fn halaman_daftar_barang() -> laravel::Result<Page> {
    daftar_barang_aksi::halaman().await
}

pub async fn simpan_daftar_barang(
    pengguna: Authenticated<User>,
    Valid(input): Valid<daftar_barang_aksi::MasukanDaftarBarang>,
) -> laravel::Result<Redirect> {
    daftar_barang_aksi::tambah(pengguna.id, input).await?;

    Ok(Redirect::back().with("success", "Data berhasil ditambahkan"))
}

pub async fn ubah_daftar_barang(
    pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<daftar_barang_aksi::MasukanDaftarBarang>,
) -> laravel::Result<Redirect> {
    daftar_barang_aksi::perbarui(pengguna.id, id, input).await?;

    Ok(Redirect::back().with("success", "Data berhasil diperbarui"))
}

pub async fn hapus_daftar_barang(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    daftar_barang_aksi::hapus(id).await?;

    Ok(Redirect::back().with("success", "Barang berhasil dihapus"))
}

// ---- JSON API sesi milik gudang ----

pub async fn json_daftar_barang() -> laravel::Result<Json<Value>> {
    let data = daftar_barang_aksi::daftar_pilihan().await?;

    Ok(Json(
        json!({ "success": true, "data": serde_json::to_value(&data).expect("daftar terserialisasi") }),
    ))
}

pub async fn json_pengaturan_harga() -> laravel::Result<Json<Value>> {
    Ok(Json(harga::pengaturan().await?))
}

pub async fn json_simpan_harga_klinik(
    pengguna: Authenticated<User>,
    Valid(input): Valid<harga::MasukanHargaKlinik>,
) -> laravel::Result<Json<Value>> {
    harga::simpan_harga_klinik(pengguna.id, input).await?;
    let data = harga::pengaturan().await?;

    Ok(Json(json!({
        "success": true,
        "message": "Setting harga jual berhasil ditambahkan!",
        "data": data["settingHargaJual"],
    })))
}

pub async fn json_simpan_harga_utama(
    pengguna: Authenticated<User>,
    Valid(input): Valid<harga::MasukanHargaUtama>,
) -> laravel::Result<Json<Value>> {
    harga::simpan_harga_utama(pengguna.id, input).await?;

    Ok(Json(
        json!({ "success": true, "message": "Setting Harga Jual Utama berhasil disimpan" }),
    ))
}

pub async fn json_sinkron_harga() -> laravel::Result<Json<Value>> {
    Ok(Json(harga::sinkron_dari_utama().await?))
}

pub async fn json_kode_request() -> laravel::Result<Json<Value>> {
    Ok(Json(permintaan::kode_request_berikutnya().await?))
}

pub async fn json_rincian_permintaan(Params(kode): Params<String>) -> laravel::Result<Json<Value>> {
    Ok(Json(permintaan::rincian_untuk_klinik(&kode).await?))
}

pub async fn json_rincian_konfirmasi(Params(kode): Params<String>) -> laravel::Result<Json<Value>> {
    Ok(Json(permintaan::rincian_konfirmasi(&kode).await?))
}

pub async fn json_terima_item(
    pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanTerimaItem>,
) -> laravel::Result<Json<Value>> {
    let Some(kode_request) = input.kode_request.clone() else {
        return Ok(Json(json!({ "success": false, "message": "Data tidak valid!" })));
    };
    let Some(item) = input.item else {
        return Ok(Json(json!({ "success": false, "message": "Data tidak valid!" })));
    };

    Ok(Json(permintaan::terima_item(pengguna.id, &kode_request, &item).await?))
}

/// Masukan terima satu item: kode request dan isinya.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanTerimaItem {
    pub kode_request: Option<String>,
    pub item: Option<permintaan::ItemKonfirmasi>,
}

pub async fn json_terima_data(
    pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanTerimaData>,
) -> laravel::Result<Json<Value>> {
    let Some(kode_request) = input.kode_request.clone() else {
        return Ok(Json(json!({ "success": false, "message": "Data tidak valid!" })));
    };
    if input.items.is_none() {
        return Ok(Json(json!({ "success": false, "message": "Data tidak valid!" })));
    }

    Ok(Json(
        permintaan::terima_data(pengguna.id, &kode_request, &input.items.unwrap_or_default()).await?,
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanTerimaData {
    pub kode_request: Option<String>,
    pub items: Option<Vec<permintaan::ItemKonfirmasi>>,
}

pub async fn json_tolak_item(
    pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanTolakItem>,
) -> laravel::Result<Json<Value>> {
    let Some(id) = input.item.and_then(|item| item.id) else {
        return Ok(Json(json!({ "success": false, "message": "ID item tidak ditemukan." })));
    };

    Ok(Json(permintaan::tolak_data(pengguna.id, None, Some(id)).await?))
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanTolakItem {
    pub item: Option<permintaan::ItemKonfirmasi>,
}

pub async fn json_tolak_data(pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    Ok(Json(permintaan::tolak_data(pengguna.id, None, Some(id)).await?))
}

pub async fn json_tolak_data_tanpa_id(
    pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanTolakData>,
) -> laravel::Result<Json<Value>> {
    Ok(Json(
        permintaan::tolak_data(pengguna.id, input.kode_request.as_deref(), None).await?,
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanTolakData {
    pub kode_request: Option<String>,
    pub items: Option<Vec<permintaan::ItemKonfirmasi>>,
}

pub async fn json_rincian_daftar_permintaan(Params(kode): Params<String>) -> laravel::Result<Json<Value>> {
    Ok(Json(permintaan::rincian_untuk_master(&kode).await?))
}

pub async fn json_proses_permintaan(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanProsesPermintaan>,
) -> laravel::Result<Response> {
    let Some(kode_request) = input.kode_request.clone() else {
        return Ok(Json(json!({ "success": false, "message": "Data item tidak valid atau kosong!" })).into_response());
    };
    if input.items.is_none() {
        return Ok(Json(json!({ "success": false, "message": "Data item tidak valid atau kosong!" })).into_response());
    }

    match permintaan::proses(
        input.items.unwrap_or_default(),
        &kode_request,
        &input.tanggal_request.unwrap_or_default(),
        &input.nama_klinik.unwrap_or_default(),
    )
    .await
    {
        Ok(hasil) => Ok(Json(hasil).into_response()),
        // Galat aturan (stok kurang) menjawab bentuk lama: success false + pesan, 422.
        Err(galat) if galat.status().as_u16() == 422 => Ok(Json(json!({
            "success": false,
            "message": galat.to_string(),
        }))
        .with_status(422)
        .into_response()),
        Err(galat) => Err(galat),
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanProsesPermintaan {
    pub kode_request: Option<String>,
    pub tanggal_request: Option<String>,
    pub nama_klinik: Option<String>,
    pub items: Option<Vec<permintaan::ItemKonfirmasi>>,
}

pub async fn json_harga_dasar(Params(kode): Params<String>) -> laravel::Result<Json<Value>> {
    Ok(Json(harga::harga_dasar_tertinggi(&kode).await?))
}

pub async fn json_stok_permintaan(Params(kode): Params<String>) -> laravel::Result<Json<Value>> {
    Ok(Json(permintaan::stok_barang(&kode).await?))
}

pub async fn json_nomor_faktur(Valid(input): Valid<MasukanJenisPembelian>) -> laravel::Result<Json<Value>> {
    nomor_faktur(Valid(input)).await
}

// ---- Endpoint gudang utama dan gudang klinik (kunci API) ----

pub async fn api_stok(Params(kode): Params<String>) -> laravel::Result<Json<Value>> {
    Ok(Json(api_gudang::stok(&kode).await?))
}

pub async fn api_info_barang(Params(kode): Params<String>) -> laravel::Result<Json<Value>> {
    Ok(Json(api_gudang::info_barang(&kode).await?))
}

pub async fn api_harga_jual() -> laravel::Result<Json<Value>> {
    Ok(Json(api_gudang::harga_jual().await?))
}

pub async fn api_daftar_barang() -> laravel::Result<Json<Value>> {
    Ok(Json(api_gudang::daftar_barang().await?))
}

pub async fn api_sinkron_stok(Valid(input): Valid<api_gudang::MasukanSinkron>) -> laravel::Result<Json<Value>> {
    Ok(Json(api_gudang::sinkron_stok(input).await?))
}

pub async fn api_perbarui_stok(Valid(input): Valid<api_gudang::MasukanUpdateStok>) -> laravel::Result<Json<Value>> {
    Ok(Json(api_gudang::perbarui_stok(input).await?))
}

pub async fn api_permintaan_barang(Valid(input): Valid<api_gudang::MasukanPermintaanApi>) -> laravel::Result<Response> {
    let balasan = api_gudang::buat_permintaan(0, input).await?;

    Ok(Json(balasan).with_status(201).into_response())
}

pub async fn api_perbarui_status_permintaan(
    Valid(input): Valid<api_gudang::MasukanStatusPermintaan>,
) -> laravel::Result<Response> {
    Ok(Json(api_gudang::perbarui_status_permintaan(0, input).await?).into_response())
}

pub async fn api_konfirmasi_klinik(
    Valid(input): Valid<api_gudang::MasukanKonfirmasiKlinik>,
) -> laravel::Result<Json<Value>> {
    Ok(Json(api_gudang::konfirmasi_permintaan(input).await?))
}

pub async fn api_proses_klinik(Valid(input): Valid<api_gudang::MasukanProsesKlinik>) -> laravel::Result<Response> {
    let balasan = api_gudang::proses_permintaan_klinik(input).await?;

    Ok(Json(balasan).with_status(201).into_response())
}

/// Rute modul ini, dipecah menurut kelompok aplikasi lama.
pub fn routes(route: &mut Router) {
    routes_halaman_gudang(route);
    routes_tulis_gudang(route);
    routes_barang_gudang(route);
    routes_pembelian(route);
    routes_datamaster(route);
    routes_aset(route);
    routes_api_gudang(route);
    routes_kunci_api(route);
}

/// Halaman-halaman gudang yang cukup izin lihat (dijaga modul gudang aktif).
fn routes_halaman_gudang(route: &mut Router) {
    route
        .prefix("/gudang")
        .middleware(Authenticate)
        .middleware(pastikan_modul("gudang".to_owned()))
        .group(|route| {
            route.get("/stok-barang", halaman_stok_barang);
            route.get("/stok-inventaris", halaman_stok_inventaris);
            route.get("/stok-obat-klinik", halaman_stok_obat_klinik);
            route.get("/stok-inventaris-klinik", halaman_stok_inventaris_klinik);
            route.get("/permintaan-barang", halaman_permintaan);
            route.get("/permintaan-barang/{kode_request}/cetak", cetak_faktur_pengiriman);
            route.get("/daftar-permintaan-barang", halaman_daftar_permintaan);
            route.get("/data-barang-keluar", halaman_data_keluar);
            route.get("/pengeluaran-barang", halaman_pengeluaran);
            route.get("/barang", halaman_barang_gudang);
            route.get("/barang/{id}/mutasi", halaman_mutasi_barang);
            route.get("/opname", halaman_opname);
            route.get("/opname/{id}", detail_opname);
        });
}

/// Aksi gudang yang mengubah keadaan; tiap kelompok memakai izinnya seperti lama.
fn routes_tulis_gudang(route: &mut Router) {
    route
        .prefix("/gudang")
        .middleware(Authenticate)
        .middleware(pastikan_modul("gudang".to_owned()))
        .middleware(can("gudang.opname".to_owned()))
        .group(|route| {
            route.post("/stok-barang/penyesuaian", penyesuaian_stok_barang);
            route.post("/stok-inventaris/penyesuaian", penyesuaian_stok_inventaris);
            route.post("/stok-obat-klinik/penyesuaian", penyesuaian_stok_obat_klinik);
            route.post(
                "/stok-inventaris-klinik/penyesuaian",
                penyesuaian_stok_inventaris_klinik,
            );
        });
    route
        .prefix("/gudang")
        .middleware(Authenticate)
        .middleware(pastikan_modul("gudang".to_owned()))
        .middleware(can("gudang.permintaan".to_owned()))
        .group(|route| {
            route.post("/permintaan-barang", simpan_permintaan);
            route.post("/daftar-permintaan-barang/konfirmasi", konfirmasi_permintaan);
        });
    route
        .prefix("/gudang")
        .middleware(Authenticate)
        .middleware(pastikan_modul("gudang".to_owned()))
        .middleware(can("gudang.pengiriman".to_owned()))
        .group(|route| {
            route.post("/pengeluaran-barang", simpan_pengeluaran);
            route.post("/barang/keluarkan", keluarkan_barang);
        });
    route
        .prefix("/gudang")
        .middleware(Authenticate)
        .middleware(pastikan_modul("gudang".to_owned()))
        .middleware(can("gudang.opname_final".to_owned()))
        .group(|route| {
            route.post("/opname", buat_opname);
            route.post("/opname/{id}/final", finalkan_opname);
            route.post("/opname/{id}/batal", batalkan_opname);
        });
}

/// Master dan mutasi barang gudang (izin `gudang.barang` untuk mengubahnya).
fn routes_barang_gudang(route: &mut Router) {
    route
        .prefix("/gudang")
        .middleware(Authenticate)
        .middleware(pastikan_modul("gudang".to_owned()))
        .middleware(can("gudang.barang".to_owned()))
        .group(|route| {
            route.post("/barang", simpan_barang_gudang);
            route.put("/barang/{id}", ubah_barang_gudang);
        });
}

/// Halaman dan aksi pembelian (izin `gudang.penerimaan` untuk menyimpannya).
fn routes_pembelian(route: &mut Router) {
    route
        .prefix("/pembelian")
        .middleware(Authenticate)
        .middleware(pastikan_modul("gudang".to_owned()))
        .group(|route| {
            route.get("/", halaman_pembelian);
            route.get("/{nomor_faktur}/cetak", cetak_pembelian);
        });
    route
        .prefix("/pembelian")
        .middleware(Authenticate)
        .middleware(pastikan_modul("gudang".to_owned()))
        .middleware(can("gudang.penerimaan".to_owned()))
        .group(|route| {
            route.post("/add", simpan_pembelian);
        });
}

/// Datamaster gudang: satuan, kategori, supplier, harga jual, dan daftar barang.
fn routes_datamaster(route: &mut Router) {
    route
        .prefix("/datamaster/gudang")
        .middleware(Authenticate)
        .middleware(can("master_data.view".to_owned()))
        .group(|route| {
            route.get("/satuan-barang", halaman_satuan);
            route.post("/satuan-barang", simpan_satuan);
            route.put("/satuan-barang/{id}", ubah_satuan);
            route.delete("/satuan-barang/{id}", hapus_satuan);

            route.get("/kategori-barang", halaman_kategori);
            route.post("/kategori-barang", simpan_kategori);
            route.put("/kategori-barang/{id}", ubah_kategori);
            route.delete("/kategori-barang/{id}", hapus_kategori);

            route.get("/supplier", halaman_supplier);
            route.post("/supplier", simpan_supplier);
            route.put("/supplier/{id}", ubah_supplier);
            route.delete("/supplier/{id}", hapus_supplier);

            route.get("/daftar-harga-jual", halaman_harga_jual);
            route.post("/daftar-harga-jual", simpan_harga_jual);
            route.put("/daftar-harga-jual/{id}", ubah_harga_jual);
            route.delete("/daftar-harga-jual/{id}", hapus_harga_jual);

            route.get("/daftar-harga-jual-klinik", halaman_harga_jual_klinik);
            route.post("/daftar-harga-jual-klinik", simpan_harga_jual_klinik);
            route.put("/daftar-harga-jual-klinik/{id}", ubah_harga_jual_klinik);
            route.delete("/daftar-harga-jual-klinik/{id}", hapus_harga_jual_klinik);

            route.put("/setting-harga-jual-utama/{id}", ubah_harga_utama);
            route.delete("/setting-harga-jual-utama/{id}", hapus_harga_utama);

            route.get("/daftar-barang", halaman_daftar_barang);
            route.post("/daftar-barang", simpan_daftar_barang);
            route.put("/daftar-barang/{id}", ubah_daftar_barang);
            route.delete("/daftar-barang/{id}", hapus_daftar_barang);
        });
}

/// Halaman dan aksi aset; izinnya lewat middleware `can` seperti Gate di controller lama.
fn routes_aset(route: &mut Router) {
    route
        .middleware(Authenticate)
        .middleware(can("inventory.view".to_owned()))
        .group(|route| {
            route.get("/aset", halaman_aset);
        });
    route
        .middleware(Authenticate)
        .middleware(can("inventory.penerimaan".to_owned()))
        .group(|route| {
            route.post("/aset", simpan_aset);
        });
    route
        .middleware(Authenticate)
        .middleware(can("inventory.opname".to_owned()))
        .group(|route| {
            route.post("/aset/{id}/pindah", pindah_aset);
            route.post("/aset/{id}/opname", opname_aset);
        });
}

/// JSON API gudang yang diautentikasi sesi, seperti `statefulApi` aplikasi lama.
fn routes_api_gudang(route: &mut Router) {
    routes_api_gudang_daftar(route);
    routes_api_gudang_setting_harga(route);
    routes_api_gudang_generate(route);
    routes_api_gudang_permintaan(route);
}

/// Daftar JSON API gudang untuk sesi terautentikasi.
fn routes_api_gudang_daftar(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/api/gudang/aliran", realtime::aliran_permintaan);
        route.get("/api/barang/list", json_daftar_barang);
        route.get("/api/setting-harga-jual/get-settings", json_pengaturan_harga);
        route.get("/api/permintaan-barang/get-last-kode", json_kode_request);
        route.get("/api/permintaan-barang/get-detail/{kode}", json_rincian_konfirmasi);
        route.get("/api/permintaan-barang/{kode}", json_rincian_permintaan);
        route.get(
            "/api/daftar-permintaan-barang/get-detail/{kode}",
            json_rincian_daftar_permintaan,
        );
        route.get("/api/daftar-permintaan-barang/get-harga-dasar/{kode}", json_harga_dasar);
        route.get("/api/daftar-permintaan-barang/get-stok/{kode}", json_stok_permintaan);
        route.get("/api/pembelians", daftar_pembelian_json);
        route.get("/api/pembelian-details", daftar_rincian_pembelian_json);
    });
}

/// Rute simpan setting harga jual lewat JSON API.
fn routes_api_gudang_setting_harga(route: &mut Router) {
    route
        .middleware(Authenticate)
        .middleware(can("master_data.barang".to_owned()))
        .group(|route| {
            route.post("/api/setting-harga-jual", json_simpan_harga_klinik);
            route.post("/api/setting-harga-jual-utama", json_simpan_harga_utama);
            route.post("/api/setting-harga-jual/sync-from-utama", json_sinkron_harga);
        });
}

/// Rute generate nomor faktur, inventaris, dan kode pengeluaran.
fn routes_api_gudang_generate(route: &mut Router) {
    route
        .middleware(Authenticate)
        .middleware(can("gudang.penerimaan".to_owned()))
        .group(|route| {
            route.post("/api/pembelian/generate-faktur", json_nomor_faktur);
            route.post("/api/pembelian/generate-inventaris", nomor_inventaris);
        });
    route
        .middleware(Authenticate)
        .middleware(can("gudang.pengiriman".to_owned()))
        .group(|route| {
            route.post("/api/pengeluaran-barang/generate-kode", kode_pengeluaran);
        });
}

/// Rute tulis permintaan barang lewat JSON API.
fn routes_api_gudang_permintaan(route: &mut Router) {
    route
        .middleware(Authenticate)
        .middleware(can("gudang.permintaan".to_owned()))
        .group(|route| {
            route.post("/api/permintaan-barang/terima-item", json_terima_item);
            route.post("/api/permintaan-barang/tolak-item", json_tolak_item);
            route.post("/api/permintaan-barang/terima-data", json_terima_data);
            route.post("/api/permintaan-barang/tolak-data", json_tolak_data_tanpa_id);
            route.post("/api/permintaan-barang/tolak-data/{id}", json_tolak_data);
            route.post(
                "/api/daftar-permintaan-barang/proses-permintaan",
                json_proses_permintaan,
            );
            route.post("/api/daftar-permintaan-barang/konfirmasi", konfirmasi_permintaan);
        });
}

/// Endpoint server-ke-server yang dijaga kunci API gudang utama.
fn routes_kunci_api(route: &mut Router) {
    route
        .prefix("/api/gudang-utama")
        .middleware(kunci_api_gudang)
        .group(|route| {
            route.get("/stok/{kode}", api_stok);
            route.get("/info-barang/{kode}", api_info_barang);
            route.get("/harga-jual", api_harga_jual);
            route.get("/daftar-barang", api_daftar_barang);
            route.post("/sync-stok", api_sinkron_stok);
            route.post("/update-stok", api_perbarui_stok);
            route.post("/permintaan-barang", api_permintaan_barang);
            route.post("/update-status-permintaan", api_perbarui_status_permintaan);
        });
    route
        .prefix("/api/gudang-klinik")
        .middleware(kunci_api_gudang)
        .group(|route| {
            route.post("/konfirmasi-permintaan", api_konfirmasi_klinik);
            route.post("/proses-permintaan-klinik", api_proses_klinik);
        });
}
