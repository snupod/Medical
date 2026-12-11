//! Pembantu test modul `gudang`: pengguna berizin, pengaturan web, dan bentuk form
//! yang dikirim halaman lama.

use app::modules::akses::User;
use app::modules::gudang::{
    DaftarBarang, GudangBarang, GudangStok, Pembelian, PembelianObatDetail, StokBarang, StokInventaris, StokObatKlinik,
};
use laravel::model::create;
use laravel::numeric::Decimal;

/// Akun dengan peran `Gudang` (izin `gudang.*`, `inventory.*`, `master_data.view` +
/// `master_data.barang`).
pub async fn pengguna_gudang(email: &str) -> laravel::Result<User> {
    siapkan_peran().await?;
    pengguna_peran("Gudang", email).await
}

/// Akun dengan peran `Administrasi_master_data` (izin datamaster lengkap).
pub async fn pengguna_master(email: &str) -> laravel::Result<User> {
    siapkan_peran().await?;
    pengguna_peran("Administrasi_master_data", email).await
}

/// Muat fasilitas dan seeder peran; aman dipanggil berulang.
pub async fn siapkan_peran() -> laravel::Result<()> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await
}

/// Pengguna berperan tertentu; perannya harus sudah terpasang oleh seeder peran.
pub async fn pengguna_peran(nama_peran: &str, email: &str) -> laravel::Result<User> {
    siapkan_peran().await?;
    let id = app::testing::pegawai_dengan_peran(nama_peran, email).await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Pengaturan web untuk klinik uji; `master` menentukan gudang utama aktif.
pub async fn pengaturan_web(master: bool) -> laravel::Result<()> {
    create!(app::modules::pengaturan::WebSetting {
        nama: Some("Klinik Uji".to_owned()),
        kode_klinik: Some("KKA".to_owned()),
        is_gudangutama_active: master,
    })
    .await?;

    Ok(())
}

/// Satu baris master daftar barang; kembali id barisnya.
pub async fn daftar_barang(nama: &str, kode: &str) -> laravel::Result<i64> {
    Ok(create!(DaftarBarang {
        nama: nama.to_owned(),
        kode: Some(kode.to_owned()),
        stok_minimal: Some(2),
    })
    .await?
    .id)
}

/// Stok barang gudang utama dua batch: kedaluwarsa terdekat dulu.
pub async fn stok_barang(kode: &str, nama: &str, qty: i64, expired: &str, kedatangan: &str) -> laravel::Result<i64> {
    Ok(create!(StokBarang {
        kode_obat_alkes: kode.to_owned(),
        nama_obat_alkes: nama.to_owned(),
        nomor_seri: Some("BATCH-UJI".to_owned()),
        qty,
        tanggal_terima_obat: kedatangan.to_owned(),
        expired: expired.to_owned(),
    })
    .await?
    .id)
}

/// Stok obat klinik satu baris.
pub async fn stok_obat_klinik(kode: &str, nama: &str, qty: i64) -> laravel::Result<i64> {
    Ok(create!(StokObatKlinik {
        kode_obat_alkes: kode.to_owned(),
        nama_obat_alkes: nama.to_owned(),
        qty: qty.to_string(),
        tanggal_terima_obat: "2026-01-01".to_owned(),
        expired: Some("2027-01-01".to_owned()),
    })
    .await?
    .id)
}

/// Stok inventaris satu baris.
pub async fn stok_inventaris(kode: &str, nama: &str, qty: i64) -> laravel::Result<i64> {
    Ok(create!(StokInventaris {
        kode_pembelian: "INV-UJI".to_owned(),
        kode_barang: kode.to_owned(),
        nama_barang: nama.to_owned(),
        kategori_barang: "inventaris".to_owned(),
        jenis_barang: "inventaris".to_owned(),
        qty_barang: qty,
        harga_barang: "1000".to_owned(),
        masa_akhir_penggunaan: "2030-01-01".to_owned(),
        tanggal_pembelian: "2026-01-01".to_owned(),
        detail_barang: "uji".to_owned(),
    })
    .await?
    .id)
}

/// Master barang gudang dengan dua stok batch; mengembalikan (barang, stok terdekat, stok kedua).
pub async fn barang_gudang(kode: &str, nama: &str) -> laravel::Result<(GudangBarang, GudangStok, GudangStok)> {
    let barang = create!(GudangBarang {
        kode: kode.to_owned(),
        nama: nama.to_owned(),
        kategori: Some("1".to_owned()),
        satuan: Some("box".to_owned()),
    })
    .await?;
    let terdekat = create!(GudangStok {
        gudang_barang_id: barang.id,
        ruang: Some("IGD".to_owned()),
        batch: Some("B1".to_owned()),
        masa_berlaku: Some(jiff::civil::date(2027, 1, 1)),
        stok: Decimal::from(5),
    })
    .await?;
    let kedua = create!(GudangStok {
        gudang_barang_id: barang.id,
        ruang: Some("IGD".to_owned()),
        batch: Some("B2".to_owned()),
        masa_berlaku: Some(jiff::civil::date(2028, 1, 1)),
        stok: Decimal::from(7),
    })
    .await?;

    Ok((barang, terdekat, kedua))
}

/// Faktur pembelian dengan satu rincian obat; mengembalikan (pembelian, rincian).
pub async fn pembelian_obat(kode: &str, nama: &str, qty: i64) -> laravel::Result<(Pembelian, PembelianObatDetail)> {
    let pembelian = create!(Pembelian {
        nomor_faktur: "INV-UJI-00001".to_owned(),
        supplier: Some("Supplier Uji".to_owned()),
        total: "5000".to_owned(),
        penerima_barang: "Petugas Uji".to_owned(),
        jenis_pembelian: Some("obat".to_owned()),
        tgl_pembelian: "2026-12-01".to_owned(),
    })
    .await?;
    let detail = create!(PembelianObatDetail {
        nomor_faktur: "INV-UJI-00001".to_owned(),
        nama_obat_alkes: nama.to_owned(),
        kode_obat_alkes: kode.to_owned(),
        qty: qty.to_string(),
        harga_satuan: "1000".to_owned(),
        diskon: "0".to_owned(),
        exp: "2027-06-01".to_owned(),
        batch: "BATCH-UJI".to_owned(),
        sub_total: "5000".to_owned(),
    })
    .await?;

    Ok((pembelian, detail))
}

/// Form penyesuaian stok opname.
pub fn form_opname_stok(kode: &str, nama: &str, qty: i64) -> serde_json::Value {
    serde_json::json!({
        "kode_obat": kode,
        "aktifitas_penyesuaian": "stok_opname",
        "obat_penyesuaian": nama,
        "qty_penyesuaian": qty,
        "alasan_penyesuaian": "Hasil hitung fisik",
    })
}

/// Form koreksi manual stok.
pub fn form_koreksi_stok(kode: &str, nama: &str, qty: i64, keterangan: &str) -> serde_json::Value {
    serde_json::json!({
        "kode_obat": kode,
        "aktifitas_penyesuaian": "koreksi_manual",
        "obat_penyesuaian": nama,
        "keterangan_qty_penyesuaian": keterangan,
        "qty_penyesuaian": qty,
        "alasan_penyesuaian": "Koreksi entri",
    })
}

/// Form penyesuaian inventaris (kolomnya `kode_barang` dan `nama_barang`).
pub fn form_penyesuaian_inventaris(
    kode: &str,
    nama: &str,
    qty: i64,
    kegiatan: &str,
    keterangan: Option<&str>,
) -> serde_json::Value {
    serde_json::json!({
        "kode_barang": kode,
        "aktifitas_penyesuaian": kegiatan,
        "nama_barang": nama,
        "keterangan_qty_penyesuaian": keterangan,
        "qty_penyesuaian": qty,
        "alasan_penyesuaian": "Hasil hitung fisik",
    })
}

/// Form pembelian satu item obat.
pub fn form_pembelian(jenis: &str, faktur: &str, kode: &str, nama: &str, qty: i64) -> serde_json::Value {
    serde_json::json!({
        "jenis_pembelian": jenis,
        "nomor_faktur": faktur,
        "supplier": "Supplier Uji",
        "pajak_ppn": "0",
        "total": (qty * 1000).to_string(),
        "penerima_barang": "Petugas Uji",
        "tgl_pembelian": "2026-12-01",
        "details": [{
            "nama_obat_alkes": nama,
            "kode_obat_alkes": kode,
            "qty": qty.to_string(),
            "harga_satuan": "1000",
            "sub_total": (qty * 1000).to_string(),
        }],
    })
}

/// Form permintaan barang satu item.
pub fn form_permintaan(kode_request: &str, kode: &str, nama: &str, jumlah: i64) -> serde_json::Value {
    serde_json::json!({
        "kode_request": kode_request,
        "kode_klinik": "KKA",
        "nama_klinik": "Klinik Uji",
        "status": "0",
        "items": [{
            "kode_barang": kode,
            "nama_barang": nama,
            "jumlah": jumlah,
            "jenis_barang": "obat",
        }],
    })
}

/// Form pengeluaran retur.
pub fn form_retur(
    kode_keluar: &str,
    jenis: &str,
    supplier: Option<&str>,
    kode: &str,
    nama: &str,
    qty: i64,
) -> serde_json::Value {
    serde_json::json!({
        "jenis_pengeluaran": jenis,
        "supplier_id": supplier,
        "tanggal_return": "2026-12-01",
        "kode_barang_keluar": kode_keluar,
        "nama_pemeriksa": "Pemeriksa Uji",
        "nama_approver": "Approver Uji",
        "retur_items": [{
            "kode": kode,
            "nama": nama,
            "batch": "BATCH-UJI",
            "qty": qty,
        }],
    })
}

/// Hitungan baris tabel.
pub async fn hitungan(tabel: &str) -> laravel::Result<i64> {
    laravel::db::table(tabel).count().await.map(|jumlah| jumlah as i64)
}
