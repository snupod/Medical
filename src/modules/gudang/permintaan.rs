//! Aksi permintaan barang lintas klinik (`Permintaan_Barang_Controller`,
//! `Daftar_Permintaan_Barang_Controller`, dan `Data_Barang_Keluar_Controller`
//! aplikasi lama). Pemberitahuan realtime WebSocket lama digantikan SSE
//! ([`super::realtime`]); integrasi HTTP antar instalasi digantikan penyimpanan
//! lokal di satu basis data.

use laravel::db::{self, values};
use laravel::inertia::{self, Page};
use laravel::model::create;
use serde_json::json;

use super::pengaturan_gudang::{gudang_utama_aktif, kode_klinik, nama_klinik, nama_pengguna};
use super::{
    models::{
        DaftarBarang, DaftarHargaJualKlinik, DataBarangKeluar, PermintaanBarang, PermintaanBarangDetail,
        PermintaanBarangKonfirmasi, SettingHargaJual, StokBarang, StokInventaris, StokInventarisKlinik, StokObatKlinik,
    },
    pengaturan_gudang::hari_ini,
};

/// Satu item permintaan pada form klinik.
#[laravel::input]
#[validate(anyone)]
pub struct ItemPermintaan {
    #[validate(required, max_length(255))]
    pub kode_barang: String,
    #[validate(required, max_length(255))]
    pub nama_barang: String,
    #[validate(min_value(1))]
    pub jumlah: i64,
    #[validate(required)]
    pub jenis_barang: String,
}

/// Masukan buat permintaan barang.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPermintaan {
    #[validate(required, max_length(255))]
    pub kode_request: String,
    #[validate(required, max_length(255))]
    pub kode_klinik: String,
    #[validate(required, max_length(255))]
    pub nama_klinik: String,
    #[validate(required)]
    pub status: String,
    #[validate(required, max_items(200))]
    pub items: Vec<ItemPermintaan>,
}

/// Satu item konfirmasi yang diterima klinik dari gudang; `id` memilih baris
/// konfirmasi bila ada.
#[laravel::input]
#[validate(anyone)]
pub struct ItemKonfirmasi {
    pub id: Option<i64>,
    #[validate(max_length(255))]
    pub kode_obat_alkes: Option<String>,
    #[validate(max_length(255))]
    pub nama_obat_alkes: Option<String>,
    #[validate(max_length(255))]
    pub kode_obat: Option<String>,
    #[validate(max_length(255))]
    pub nama_barang: Option<String>,
    pub qty: Option<i64>,
    /// Jumlah diminta pada proses permintaan gudang utama (nama kunci lama).
    pub jumlah: Option<i64>,
    pub jenis_barang: Option<String>,
    pub expired: Option<String>,
    pub harga_dasar: Option<String>,
}

impl ItemKonfirmasi {
    /// Id baris konfirmasi yang dipilih.
    fn id_konfirmasi(&self) -> Option<i64> {
        self.id
    }

    /// Jumlah diminta: kunci lama `jumlah` pada proses permintaan, selain itu `qty`.
    fn jumlah_item(&self) -> i64 {
        self.jumlah.or(self.qty).unwrap_or(0)
    }
}

/// Halaman permintaan barang klinik atau gudang utama.
pub async fn halaman() -> laravel::Result<Page> {
    let master = gudang_utama_aktif().await?;
    let kode = kode_klinik().await?;
    let dabar: Vec<DaftarBarang> = DaftarBarang::query().get().await?;
    let daftar: Vec<PermintaanBarang> = PermintaanBarang::query()
        .filter(PermintaanBarang::kode_request.like(format!("{kode}%")))
        .order_by(PermintaanBarang::tanggal_input.desc())
        .get()
        .await?;
    let kirim: Vec<PermintaanBarangKonfirmasi> = PermintaanBarangKonfirmasi::query()
        .filter(PermintaanBarangKonfirmasi::kode_request.like(format!("{kode}%")))
        .order_by(PermintaanBarangKonfirmasi::tanggal_request.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "module/gudang/permintaan-barang/index",
        json!({
            "title": judul(master),
            "dabar": serde_json::to_value(&dabar).expect("daftar terserialisasi"),
            "request": serde_json::to_value(ringkas(&daftar)).expect("daftar terserialisasi"),
            "data_kirim": serde_json::to_value(ringkas_kirim(&kirim)).expect("daftar terserialisasi"),
            "webSetting": serde_json::to_value(super::pengaturan_gudang::pengaturan_web().await?).expect("pengaturan terserialisasi"),
            "isMaster": master,
        }),
    ))
}

/// Halaman daftar permintaan (khusus gudang utama); halaman galat akses bila bukan master.
pub async fn halaman_daftar() -> laravel::Result<Page> {
    if !gudang_utama_aktif().await? {
        return Ok(inertia::render(
            "errors/unauthorized",
            json!({ "title": "Akses Ditolak", "message": "Hanya Master Gudang yang dapat mengakses halaman ini!" }),
        ));
    }

    let dabar: Vec<DaftarBarang> = DaftarBarang::query().get().await?;
    let permintaan: Vec<PermintaanBarang> = PermintaanBarang::query()
        .order_by(PermintaanBarang::tanggal_input.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "module/gudang/daftar-permintaan-barang/index",
        json!({
            "title": "Master Gudang - Daftar Permintaan Barang",
            "permintaan": serde_json::to_value(ringkas(&permintaan)).expect("daftar terserialisasi"),
            "dabar": serde_json::to_value(&dabar).expect("daftar terserialisasi"),
            "isMaster": true,
            "webSetting": serde_json::to_value(super::pengaturan_gudang::pengaturan_web().await?).expect("pengaturan terserialisasi"),
        }),
    ))
}

/// Halaman buku data barang keluar, dikelompokkan per kode request dan berpaginasi
/// seperti lama.
pub async fn halaman_data_keluar(cari: Option<String>, halaman: u64, per_halaman: u64) -> laravel::Result<Page> {
    let mut daftar = DataBarangKeluar::query();
    if let Some(teks) = cari.as_deref().filter(|teks| !teks.is_empty()) {
        daftar = daftar.filter(
            DataBarangKeluar::kode_request.like(format!("%{teks}%"))
                | DataBarangKeluar::nama_klinik.like(format!("%{teks}%")),
        );
    }
    let semua: Vec<DataBarangKeluar> = daftar.order_by(DataBarangKeluar::tanggal_request.desc()).get().await?;

    let kelompok = kelompokkan(&semua);
    let per_halaman = per_halaman.max(1);
    let total = kelompok.len() as u64;
    let halaman_terakhir = total.div_ceil(per_halaman).max(1);
    let kini = halaman.min(halaman_terakhir).max(1);
    let awal = (kini - 1) * per_halaman;
    let isi: Vec<&DataBarangKeluar> = kelompok
        .iter()
        .copied()
        .skip(awal as usize)
        .take(per_halaman as usize)
        .collect();

    Ok(inertia::render(
        "module/gudang/data-barang-keluar/index",
        json!({
            "title": "Data Barang Keluar",
            "dataBarangKeluar": serde_json::to_value(&isi).expect("daftar terserialisasi"),
            "pagination": {
                "current_page": kini,
                "last_page": halaman_terakhir,
                "per_page": per_halaman,
                "total": total,
                "from": (total > 0).then(|| awal + 1),
                "to": (total > 0).then(|| (awal + per_halaman).min(total)),
            },
            "filters": { "search": cari.clone().unwrap_or_default(), "per_page": per_halaman },
        }),
    ))
}

/// Kelompokkan baris buku keluar menurut kode request, mempertahankan urutan kelompok
/// pertama kali muncul.
fn kelompokkan(semua: &[DataBarangKeluar]) -> Vec<&DataBarangKeluar> {
    let mut urutan: Vec<String> = Vec::new();
    let mut peta: std::collections::HashMap<String, Vec<&DataBarangKeluar>> = Default::default();
    for baris in semua {
        let kelompok = peta.entry(baris.kode_request.clone()).or_insert_with(|| {
            urutan.push(baris.kode_request.clone());
            Vec::new()
        });
        kelompok.push(baris);
    }

    urutan
        .into_iter()
        .flat_map(|kode| peta.remove(&kode).unwrap_or_default())
        .collect()
}

/// Judul halaman permintaan menurut peran instalasi.
fn judul(master: bool) -> &'static str {
    if master {
        "Master Gudang - Request Stok Obat Alkes"
    } else {
        "Client - Request Stok Obat Alkes"
    }
}

/// Daftar permintaan yang diringkas ke kolom yang dibaca halaman lama.
fn ringkas(daftar: &[PermintaanBarang]) -> Vec<serde_json::Value> {
    daftar
        .iter()
        .map(|p| {
            json!({
                "kode_request": p.kode_request,
                "tanggal_input": p.tanggal_input,
                "nama_klinik": p.nama_klinik,
                "kode_klinik": p.kode_klinik,
                "status": p.status,
            })
        })
        .collect()
}

/// Daftar pengiriman yang diringkas ke kolom yang dibaca halaman lama.
fn ringkas_kirim(kirim: &[PermintaanBarangKonfirmasi]) -> Vec<serde_json::Value> {
    kirim
        .iter()
        .map(|k| {
            json!({
                "kode_request": k.kode_request,
                "tanggal_request": k.tanggal_request,
                "nama_klinik": k.nama_klinik,
            })
        })
        .collect()
}

/// Buat permintaan barang: header dan rinciannya; kode request wajib baru.
pub async fn buat(pengguna_id: i64, masukan: MasukanPermintaan) -> laravel::Result<()> {
    if PermintaanBarang::query()
        .filter(PermintaanBarang::kode_request.eq(&masukan.kode_request))
        .exists()
        .await?
    {
        return Err(super::pengaturan_gudang::ke_galat_aturan(
            "Permintaan barang gagal dibuat!",
        ));
    }

    let kode_request = masukan.kode_request.clone();
    db::transaction(async move |_| {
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

        Ok(())
    })
    .await?;

    super::realtime::kabarkan(&kode_request, "kirim");

    Ok(())
}

/// Kode request berikutnya untuk klinik ini: `KODE-tanggal-nomor` seperti lama.
pub async fn kode_request_berikutnya() -> laravel::Result<serde_json::Value> {
    let kode = kode_klinik().await?;
    if kode.is_empty() {
        return Ok(json!({
            "success": false,
            "message": "Kode klinik belum diatur. Silakan atur kode klinik terlebih dahulu di pengaturan web.",
        }));
    }

    let awalan = format!("{kode}-{}-", hari_ini().strftime("%Y%m%d"));
    let terakhir: Option<String> = PermintaanBarang::query()
        .filter(PermintaanBarang::kode_klinik.eq(&kode))
        .filter(PermintaanBarang::kode_request.like(format!("{awalan}%")))
        .order_by(PermintaanBarang::kode_request.desc())
        .first()
        .await?
        .map(|p| p.kode_request);

    Ok(json!({ "success": true, "kode_request": super::domain::nomor_berikut_tanggal(&awalan, terakhir.as_deref()) }))
}

/// Rincian permintaan menurut kode, dengan ketersediaan stok di gudang utama
/// (rute lama `/api/daftar-permintaan-barang/get-detail/{kode}`).
pub async fn rincian_untuk_master(kode_request: &str) -> laravel::Result<serde_json::Value> {
    if !gudang_utama_aktif().await? {
        return Ok(json!({ "success": false, "message": "Hanya Master Gudang yang dapat melihat detail permintaan!" }));
    }

    let permintaan = PermintaanBarang::query()
        .filter(PermintaanBarang::kode_request.eq(kode_request))
        .first()
        .await?;
    let details = match permintaan.filter(|p| p.status == "2") {
        Some(_) => rincian_sudah_diproses(kode_request).await?,
        None => rincian_dengan_stok(kode_request).await?,
    };

    Ok(json!({ "success": true, "details": details, "isMaster": true }))
}

/// Rincian permintaan klinik menurut kode (rute lama `/api/permintaan-barang/{kode}`).
pub async fn rincian_untuk_klinik(kode_request: &str) -> laravel::Result<serde_json::Value> {
    let details: Vec<PermintaanBarangDetail> = PermintaanBarangDetail::query()
        .filter(PermintaanBarangDetail::kode_request.eq(kode_request))
        .get()
        .await?;
    let details: Vec<serde_json::Value> = details
        .into_iter()
        .map(|d| {
            json!({
                "kode_barang": d.kode_obat_alkes,
                "nama_barang": d.nama_obat_alkes,
                "jumlah": d.qty,
                "jenis_barang": d.jenis_barang,
            })
        })
        .collect();

    Ok(
        json!({ "success": true, "kode_request": kode_request, "details": details, "isMaster": gudang_utama_aktif().await? }),
    )
}

/// Rincian konfirmasi menurut kode (rute lama `/api/permintaan-barang/get-detail/{kode}`).
pub async fn rincian_konfirmasi(kode_request: &str) -> laravel::Result<serde_json::Value> {
    let master = gudang_utama_aktif().await?;
    let mut cari =
        PermintaanBarangKonfirmasi::query().filter(PermintaanBarangKonfirmasi::kode_request.eq(kode_request));
    if !master {
        cari = cari.filter(PermintaanBarangKonfirmasi::nama_klinik.eq(nama_klinik().await?));
    }
    let details: Vec<PermintaanBarangKonfirmasi> = cari.get().await?;

    Ok(
        json!({ "success": true, "details": serde_json::to_value(&details).expect("rincian terserialisasi"), "isMaster": master }),
    )
}

/// Data cetak faktur pengiriman menurut kode request, seperti `generatePdf` lama:
/// baris konfirmasi pengiriman beserta header klinik dan pengaturannya.
/// Kode request tanpa konfirmasi pengiriman menjawab 404.
pub async fn data_cetak(kode_request: &str) -> laravel::Result<serde_json::Value> {
    let baris: Vec<PermintaanBarangKonfirmasi> = PermintaanBarangKonfirmasi::query()
        .filter(PermintaanBarangKonfirmasi::kode_request.eq(kode_request))
        .order_by(PermintaanBarangKonfirmasi::id)
        .get()
        .await?;
    let pertama = baris.first().ok_or_else(|| laravel::abort(404))?;
    let pengaturan = super::pengaturan_gudang::pengaturan_web().await?;

    Ok(json!({
        "kode_request": kode_request,
        "nama_klinik": pertama.nama_klinik,
        "tanggal_request": pertama.tanggal_request,
        "items": baris.iter().map(|d| json!({
            "kode_obat_alkes": d.kode_obat_alkes,
            "nama_obat_alkes": d.nama_obat_alkes,
            "harga_dasar": super::domain::angka_dari(&d.harga_dasar),
            "qty": d.qty,
            "expired": d.expired.map(|e| e.to_string()),
        })).collect::<Vec<_>>(),
        "total_invoice": baris.len(),
        "web_setting": {
            "nama": pengaturan.as_ref().and_then(|p| p.nama.clone()),
            "alamat": pengaturan.as_ref().and_then(|p| p.alamat.clone()),
            "no_telp": pengaturan.as_ref().and_then(|p| p.no_telp.clone()),
        },
    }))
}

/// Stok satu barang pada gudang utama (rute lama `/api/daftar-permintaan-barang/get-stok/{kode}`).
pub async fn stok_barang(kode: &str) -> laravel::Result<serde_json::Value> {
    let Some(stok) = StokBarang::query()
        .filter(StokBarang::kode_obat_alkes.eq(kode))
        .first()
        .await?
    else {
        return Ok(json!({ "success": false, "error": "Data stok tidak ditemukan", "sumber": "lokal" }));
    };

    Ok(json!({
        "success": true,
        "data": {
            "kode_obat": stok.kode_obat_alkes,
            "nama_obat": stok.nama_obat_alkes,
            "stok": stok.qty,
            "expired": stok.expired,
            "satuan": serde_json::Value::Null,
            "sumber": "lokal",
        }
    }))
}

/// Konfirmasi permintaan oleh gudang utama: status menjadi 1.
pub async fn konfirmasi(detail_kode_request: &str, _detail_tanggal: &str) -> laravel::Result<serde_json::Value> {
    if !gudang_utama_aktif().await? {
        return Ok(json!({ "success": false, "message": "Hanya Master Gudang yang dapat mengkonfirmasi permintaan!" }));
    }

    let Some(mut permintaan) = PermintaanBarang::query()
        .filter(PermintaanBarang::kode_request.eq(detail_kode_request))
        .first()
        .await?
    else {
        return Ok(json!({ "success": false, "message": "Data tidak valid atau tidak ditemukan!" }));
    };
    permintaan.update_values(values! { status: "1" }).await?;

    super::realtime::kabarkan(detail_kode_request, "konfirmasi");

    Ok(json!({
        "success": true,
        "message": "Permintaan berhasil dikonfirmasi",
        "data": {
            "kode_request": permintaan.kode_request,
            "kode_klinik": permintaan.kode_klinik,
            "nama_klinik": permintaan.nama_klinik,
            "status": permintaan.status,
            "tanggal_input": permintaan.tanggal_input,
        },
        "notify_klinik": { "skipped": true, "reason": "Kode klinik sama dengan web_setting, tidak perlu notifikasi eksternal" },
    }))
}

/// Proses permintaan oleh gudang utama: periksa ketersediaan, kurangi stok, catat buku
/// barang keluar dan konfirmasi penerimaan; status menjadi 2.
pub async fn proses(
    items: Vec<ItemKonfirmasi>,
    kode_request: &str,
    tanggal_request: &str,
    klinik: &str,
) -> laravel::Result<serde_json::Value> {
    if !gudang_utama_aktif().await? {
        return Ok(json!({ "success": false, "message": "Hanya Master Gudang yang dapat memproses permintaan!" }));
    }

    let Some(mut permintaan) = PermintaanBarang::query()
        .filter(PermintaanBarang::kode_request.eq(kode_request))
        .first()
        .await?
    else {
        return Ok(json!({ "success": false, "message": "Data tidak valid atau tidak ditemukan!" }));
    };

    db::transaction(async move |_| {
        for item in &items {
            let jumlah = item.jumlah_item();
            if jumlah <= 0 {
                continue;
            }
            let kode = item.kode_obat.as_deref().or(item.kode_obat_alkes.as_deref()).unwrap_or_default().to_owned();
            let jenis = item.jenis_barang.clone().unwrap_or_else(|| "obat".to_owned());

            let (tersedia, minimal) = stok_tersedia(&kode, &jenis).await?;
            let cukup = tersedia.saturating_sub(minimal);
            if cukup < jumlah {
                let label = if jenis == "inventaris" { "inventaris" } else { "obat/alkes" };
                return Err(super::pengaturan_gudang::ke_galat_aturan(format!(
                    "Stok tidak cukup untuk {label} dengan kode {kode}. Dibutuhkan: {jumlah}, tersedia (dikurangi stok minimal): {cukup}"
                )));
            }
        }

        permintaan.update_values(values! { status: "2" }).await?;

        for item in &items {
            let jumlah = item.jumlah_item();
            if jumlah > 0 {
                keluarkan_stok(kode_request, tanggal_request, klinik, item, jumlah).await?;
            }
        }

        Ok(())
    })
    .await?;

    super::realtime::kabarkan(kode_request, "proses");

    Ok(
        json!({ "success": true, "message": "Permintaan berhasil diproses dan client telah diberitahu!", "data": kode_request }),
    )
}

/// Terima sebagian atau seluruh item konfirmasi oleh klinik: stok klinik bertambah,
/// harga jual klinik dibuat, konfirmasi yang diterima dihapus; tanpa sisa, status
/// permintaan menjadi 3.
pub async fn terima_data(
    pengguna_id: i64,
    kode_request: &str,
    items: &[ItemKonfirmasi],
) -> laravel::Result<serde_json::Value> {
    let Some(mut permintaan) = PermintaanBarang::query()
        .filter(PermintaanBarang::kode_request.eq(kode_request))
        .first()
        .await?
    else {
        return Ok(json!({ "success": false, "message": "Data permintaan tidak ditemukan!" }));
    };

    db::transaction(async move |_| {
        for item in items {
            terima_satu(
                pengguna_id,
                kode_request,
                &permintaan.kode_klinik,
                &permintaan.nama_klinik,
                item,
            )
            .await?;
        }
        let sisa: u64 = PermintaanBarangKonfirmasi::query()
            .filter(PermintaanBarangKonfirmasi::kode_request.eq(kode_request))
            .count()
            .await?;
        if sisa == 0 {
            permintaan.update_values(values! { status: "3" }).await?;
        }

        Ok(())
    })
    .await?;

    super::realtime::kabarkan(kode_request, "terima");

    Ok(json!({ "success": true, "message": "Data berhasil diterima dan disimpan!" }))
}

/// Terima satu item konfirmasi (rute lama `/api/permintaan-barang/terima-item`).
pub async fn terima_item(
    pengguna_id: i64,
    kode_request: &str,
    item: &ItemKonfirmasi,
) -> laravel::Result<serde_json::Value> {
    let Some(permintaan) = PermintaanBarang::query()
        .filter(PermintaanBarang::kode_request.eq(kode_request))
        .first()
        .await?
    else {
        return Ok(json!({ "success": false, "message": "Data permintaan tidak ditemukan!" }));
    };

    let berhasil = terima_satu(
        pengguna_id,
        kode_request,
        &permintaan.kode_klinik,
        &permintaan.nama_klinik,
        item,
    )
    .await?;
    if !berhasil {
        return Ok(json!({ "success": false, "message": "Data item tidak valid" }));
    }

    let sisa: u64 = PermintaanBarangKonfirmasi::query()
        .filter(PermintaanBarangKonfirmasi::kode_request.eq(kode_request))
        .count()
        .await?;
    if sisa == 0 {
        let mut salinan = permintaan.clone();
        salinan.update_values(values! { status: "3" }).await?;
    }

    super::realtime::kabarkan(kode_request, "terima");

    Ok(json!({ "success": true, "message": "Item berhasil diterima" }))
}

/// Simpan satu penerimaan item: stok klinik, harga jual klinik (obat saja), dan hapus
/// konfirmasinya; `false` bila datanya tidak cukup.
async fn terima_satu(
    pengguna_id: i64,
    kode_request: &str,
    _kode_klinik_permintaan: &str,
    _nama_klinik_permintaan: &str,
    item: &ItemKonfirmasi,
) -> laravel::Result<bool> {
    let mut cari =
        PermintaanBarangKonfirmasi::query().filter(PermintaanBarangKonfirmasi::kode_request.eq(kode_request));
    if let Some(id) = item.id_konfirmasi() {
        cari = cari.filter(PermintaanBarangKonfirmasi::id.eq(id));
    }
    let baris = cari.first().await?;

    let Some(data) = gabung_data_terima(&baris, item) else {
        return Ok(false);
    };

    simpan_stok_diterima(pengguna_id, kode_request, &data).await?;

    if let Some(baris) = baris {
        baris.delete().await?;
    }

    Ok(true)
}

/// Data satu item penerimaan yang sudah digabung dan lolos syarat terima.
struct DataTerima {
    jenis: String,
    kode: String,
    nama: String,
    qty: i64,
    expired: Option<String>,
    harga_dasar: String,
}

/// Gabung kolom baris konfirmasi dan item kiriman; `None` bila kode, nama,
/// atau jumlahnya tidak cukup untuk diterima.
fn gabung_data_terima(baris: &Option<PermintaanBarangKonfirmasi>, item: &ItemKonfirmasi) -> Option<DataTerima> {
    let jenis = baris
        .as_ref()
        .and_then(|b| b.jenis_barang.clone())
        .or_else(|| item.jenis_barang.clone())
        .unwrap_or_else(|| "obat".to_owned());
    let kode = baris
        .as_ref()
        .map(|b| b.kode_obat_alkes.clone())
        .or_else(|| item.kode_obat_alkes.clone().or(item.kode_obat.clone()));
    let nama = baris
        .as_ref()
        .map(|b| b.nama_obat_alkes.clone())
        .or_else(|| item.nama_obat_alkes.clone().or(item.nama_barang.clone()));
    let qty = baris.as_ref().map(|b| b.qty).or(item.qty).unwrap_or(0);
    let expired = baris
        .as_ref()
        .and_then(|b| b.expired.map(|e| e.to_string()))
        .or_else(|| item.expired.clone());
    let harga_dasar = item.harga_dasar.clone().unwrap_or_else(|| {
        baris
            .as_ref()
            .map(|b| b.harga_dasar.clone())
            .unwrap_or_else(|| "0".to_owned())
    });

    let (Some(kode), Some(nama), true) = (kode, nama, qty > 0) else {
        return None;
    };

    Some(DataTerima {
        jenis,
        kode,
        nama,
        qty,
        expired,
        harga_dasar,
    })
}

/// Simpan stok klinik satu item yang diterima; obat juga dicatatkan harga jualnya.
async fn simpan_stok_diterima(pengguna_id: i64, kode_request: &str, data: &DataTerima) -> laravel::Result<()> {
    if data.jenis == "inventaris" {
        create!(StokInventarisKlinik {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_pembelian: kode_request.to_owned(),
            kode_barang: data.kode.clone(),
            nama_barang: data.nama.clone(),
            kategori_barang: "inventaris".to_owned(),
            jenis_barang: "inventaris".to_owned(),
            qty_barang: data.qty,
            harga_barang: "0".to_owned(),
            masa_akhir_penggunaan: None,
            tanggal_pembelian: hari_ini().to_string(),
            detail_barang: "Pembelian inventaris".to_owned(),
            lokasi: None,
            penanggung_jawab: None,
            kondisi: None,
            no_seri: None,
        })
        .await?;
    } else {
        create!(StokObatKlinik {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_obat_alkes: data.kode.clone(),
            nama_obat_alkes: data.nama.clone(),
            nomor_seri: None,
            qty: data.qty.to_string(),
            tanggal_terima_obat: hari_ini().to_string(),
            expired: data.expired.clone(),
        })
        .await?;

        catat_harga_klinik(pengguna_id, &data.kode, &data.nama, &data.harga_dasar).await?;
    }

    Ok(())
}

/// Harga jual klinik dari persentase pengaturan; satu baris baru per penerimaan.
async fn catat_harga_klinik(pengguna_id: i64, kode: &str, nama: &str, harga_dasar: &str) -> laravel::Result<()> {
    let dasar = super::domain::angka_dari(harga_dasar);
    let (persen_1, persen_2, persen_3) = match SettingHargaJual::query().first().await? {
        Some(pengaturan) => (
            super::domain::angka_dari(&pengaturan.harga_jual_1),
            super::domain::angka_dari(&pengaturan.harga_jual_2),
            super::domain::angka_dari(&pengaturan.harga_jual_3),
        ),
        None => (0.0, 0.0, 0.0),
    };

    create!(DaftarHargaJualKlinik {
        user_input: Some(nama_pengguna(pengguna_id).await),
        kode_obat_alkes: kode.to_owned(),
        nama_obat_alkes: nama.to_owned(),
        harga_dasar: harga_dasar.to_owned(),
        harga_jual_1: Some(super::domain::harga_jual(dasar, persen_1).to_string()),
        harga_jual_2: Some(super::domain::harga_jual(dasar, persen_2).to_string()),
        harga_jual_3: Some(super::domain::harga_jual(dasar, persen_3).to_string()),
        diskon: "0".to_owned(),
        ppn: "0".to_owned(),
        tanggal_obat_masuk: hari_ini().to_string(),
        jenis: "klinik".to_owned(),
    })
    .await?;

    Ok(())
}

/// Tolak item atau seluruh data konfirmasi: gudang utama mengembalikan stoknya ke
/// gudang lokal; status permintaan menjadi 4.
pub async fn tolak_data(
    pengguna_id: i64,
    kode_request: Option<&str>,
    id: Option<i64>,
) -> laravel::Result<serde_json::Value> {
    let master = gudang_utama_aktif().await?;

    let (kode, ids) = if let Some(id) = id {
        let Some(baris) = PermintaanBarangKonfirmasi::find(id).await? else {
            return Ok(json!({ "success": false, "message": "Data tidak ditemukan." }));
        };
        (Some(baris.kode_request.clone()), vec![id])
    } else {
        (kode_request.map(str::to_owned), Vec::new())
    };

    let Some(kode) = kode else {
        return Ok(json!({ "success": false, "message": "Kode request tidak ditemukan." }));
    };

    let mut cari = PermintaanBarangKonfirmasi::query().filter(PermintaanBarangKonfirmasi::kode_request.eq(&kode));
    if !ids.is_empty() {
        cari = cari.filter(PermintaanBarangKonfirmasi::id.is_in(ids));
    }
    let datas: Vec<PermintaanBarangKonfirmasi> = cari.get().await?;
    if datas.is_empty() {
        return Ok(json!({ "success": false, "message": "Data tidak ditemukan." }));
    }

    if master {
        for data in datas {
            kembalikan_stok(pengguna_id, &data).await?;
            data.delete().await?;
        }
        ubah_status(&kode, "4").await?;
    } else {
        for data in datas {
            data.delete().await?;
        }
        ubah_status(&kode, "4").await?;
    }

    super::realtime::kabarkan(&kode, "tolak");

    Ok(json!({
        "success": true,
        "message": if master { "Stok berhasil dikembalikan ke gudang lokal." } else { "Stok berhasil dikembalikan ke gudang utama." },
    }))
}

/// Kembalikan barang ditolak ke stok gudang utama sesuai jenisnya.
async fn kembalikan_stok(pengguna_id: i64, data: &PermintaanBarangKonfirmasi) -> laravel::Result<()> {
    if data.jenis_barang.as_deref() == Some("inventaris") {
        let masa_akhir = data
            .expired
            .map(|e| {
                crate::kernel::waktu::tanggal(e)
                    .map(|tanggal| tanggal.to_string())
                    .unwrap_or_else(|_| e.to_string())
            })
            .unwrap_or_else(|| (hari_ini() + jiff::Span::new().years(1)).to_string());
        create!(StokInventaris {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_pembelian: data.kode_request.clone(),
            kode_barang: data.kode_obat_alkes.clone(),
            nama_barang: data.nama_obat_alkes.clone(),
            kategori_barang: "inventaris".to_owned(),
            jenis_barang: "inventaris".to_owned(),
            qty_barang: data.qty,
            harga_barang: data.harga_dasar.clone(),
            masa_akhir_penggunaan: masa_akhir,
            tanggal_pembelian: hari_ini().to_string(),
            detail_barang: format!("Barang ditolak dari permintaan {}", data.kode_request),
            lokasi: None,
            penanggung_jawab: None,
            kondisi: None,
            no_seri: None,
        })
        .await?;
    } else {
        create!(StokBarang {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_obat_alkes: data.kode_obat_alkes.clone(),
            nama_obat_alkes: data.nama_obat_alkes.clone(),
            qty: data.qty,
            tanggal_terima_obat: data.tanggal_terima_obat.clone(),
            expired: data.expired.map(|e| e.to_string()).unwrap_or_default(),
            nomor_seri: None,
        })
        .await?;
    }

    Ok(())
}

/// Ubah status permintaan menurut kode requestnya.
async fn ubah_status(kode_request: &str, status: &str) -> laravel::Result<()> {
    if let Some(mut permintaan) = PermintaanBarang::query()
        .filter(PermintaanBarang::kode_request.eq(kode_request))
        .first()
        .await?
    {
        permintaan.update_values(values! { status: status.to_owned() }).await?;
    }

    Ok(())
}

/// Total stok dan stok minimal satu barang pada gudang utama.
async fn stok_tersedia(kode: &str, jenis: &str) -> laravel::Result<(i64, i64)> {
    let minimal = DaftarBarang::query()
        .filter(DaftarBarang::kode.eq(kode))
        .first()
        .await?
        .and_then(|b| b.stok_minimal)
        .unwrap_or(0);

    let tersedia = if jenis == "inventaris" {
        StokInventaris::query()
            .filter(StokInventaris::kode_barang.eq(kode))
            .filter(StokInventaris::qty_barang.gt(0))
            .get()
            .await?
            .iter()
            .map(|b| b.qty_barang)
            .sum()
    } else {
        StokBarang::query()
            .filter(StokBarang::kode_obat_alkes.eq(kode))
            .filter(StokBarang::qty.gt(0))
            .get()
            .await?
            .iter()
            .map(|b| b.qty)
            .sum()
    };

    Ok((tersedia, minimal))
}

/// Keluarkan stok satu item: kurangi baris stok berurut lalu catat buku keluar dan
/// konfirmasi penerimaan.
async fn keluarkan_stok(
    kode_request: &str,
    tanggal_request: &str,
    klinik: &str,
    item: &ItemKonfirmasi,
    jumlah: i64,
) -> laravel::Result<()> {
    let kode = item
        .kode_obat
        .as_deref()
        .or(item.kode_obat_alkes.as_deref())
        .unwrap_or_default()
        .to_owned();
    let jenis = item.jenis_barang.clone().unwrap_or_else(|| "obat".to_owned());
    let harga_dasar = item
        .harga_dasar
        .clone()
        .map(|teks| super::domain::angka_dari(&teks) as i64)
        .unwrap_or(0);
    if jenis == "inventaris" {
        keluarkan_stok_inventaris(kode_request, tanggal_request, klinik, &kode, harga_dasar, jumlah).await?;
    } else {
        keluarkan_stok_obat(kode_request, tanggal_request, klinik, &kode, harga_dasar, jumlah).await?;
    }

    Ok(())
}

/// Keluarkan stok inventaris satu item lalu catat tiap pengambilannya.
async fn keluarkan_stok_inventaris(
    kode_request: &str,
    tanggal_request: &str,
    klinik: &str,
    kode: &str,
    harga_dasar: i64,
    jumlah: i64,
) -> laravel::Result<()> {
    let mut sisa = jumlah;
    let baris: Vec<StokInventaris> = StokInventaris::query()
        .filter(StokInventaris::kode_barang.eq(kode))
        .filter(StokInventaris::qty_barang.gt(0))
        .get()
        .await?;
    for stok in baris {
        if sisa <= 0 {
            break;
        }
        let ambil = stok.qty_barang.min(sisa);
        let mut salinan = stok.clone();
        salinan
            .update_values(values! { qty_barang: stok.qty_barang - ambil })
            .await?;
        sisa -= ambil;
        catat_keluar(
            kode_request,
            tanggal_request,
            klinik,
            kode,
            &stok.nama_barang,
            harga_dasar,
            ambil,
            &stok.tanggal_pembelian,
            None,
            "inventaris",
        )
        .await?;
    }

    Ok(())
}

/// Keluarkan stok obat satu item terurut tanggal masuk lalu catat tiap pengambilannya.
async fn keluarkan_stok_obat(
    kode_request: &str,
    tanggal_request: &str,
    klinik: &str,
    kode: &str,
    harga_dasar: i64,
    jumlah: i64,
) -> laravel::Result<()> {
    let mut sisa = jumlah;
    let baris: Vec<StokBarang> = StokBarang::query()
        .filter(StokBarang::kode_obat_alkes.eq(kode))
        .filter(StokBarang::qty.gt(0))
        .order_by(StokBarang::tanggal_terima_obat)
        .get()
        .await?;
    for stok in baris {
        if sisa <= 0 {
            break;
        }
        let ambil = stok.qty.min(sisa);
        let mut salinan = stok.clone();
        salinan.update_values(values! { qty: stok.qty - ambil }).await?;
        sisa -= ambil;
        let expired = stok.expired.parse::<jiff::Timestamp>().ok();
        catat_keluar(
            kode_request,
            tanggal_request,
            klinik,
            kode,
            &stok.nama_obat_alkes,
            harga_dasar,
            ambil,
            &stok.tanggal_terima_obat,
            expired,
            "obat",
        )
        .await?;
    }

    Ok(())
}

/// Catat satu baris buku barang keluar dan satu baris konfirmasi penerimaan.
/// Kolomnya mengikuti dua tabel sekaligus; dipecah berarti dua kali kirim data yang sama.
#[allow(clippy::too_many_arguments)]
async fn catat_keluar(
    kode_request: &str,
    tanggal_request: &str,
    klinik: &str,
    kode: &str,
    nama: &str,
    harga_dasar: i64,
    qty: i64,
    kedatangan: &str,
    expired: Option<jiff::Timestamp>,
    jenis: &str,
) -> laravel::Result<()> {
    create!(DataBarangKeluar {
        kode_request: kode_request.to_owned(),
        nama_klinik: klinik.to_owned(),
        tanggal_request: tanggal_request.to_owned(),
        kode_obat_alkes: kode.to_owned(),
        nama_obat_alkes: nama.to_owned(),
        harga_dasar: harga_dasar.to_string(),
        qty,
        tanggal_terima_obat: kedatangan.to_owned(),
        expired,
    })
    .await?;

    create!(PermintaanBarangKonfirmasi {
        kode_request: kode_request.to_owned(),
        nama_klinik: klinik.to_owned(),
        tanggal_request: tanggal_request.to_owned(),
        kode_obat_alkes: kode.to_owned(),
        nama_obat_alkes: nama.to_owned(),
        harga_dasar: harga_dasar.to_string(),
        qty,
        jenis_barang: Some(jenis.to_owned()),
        tanggal_terima_obat: kedatangan.to_owned(),
        expired,
    })
    .await?;

    Ok(())
}

/// Rincian permintaan yang sudah diproses: baca buku barang keluarnya.
async fn rincian_sudah_diproses(kode_request: &str) -> laravel::Result<Vec<serde_json::Value>> {
    let keluar: Vec<DataBarangKeluar> = DataBarangKeluar::query()
        .filter(DataBarangKeluar::kode_request.eq(kode_request))
        .get()
        .await?;

    let mut hasil = Vec::new();
    for d in keluar {
        let jenis = jenis_barang(&d.kode_obat_alkes).await;
        hasil.push(json!({
            "kode_barang": d.kode_obat_alkes,
            "nama_barang": d.nama_obat_alkes,
            "jumlah": d.qty,
            "jenis_barang": jenis,
            "stock_tersedia": serde_json::Value::Null,
            "stok_minimal": serde_json::Value::Null,
            "stok_tersedia_dikurangi_minimal": serde_json::Value::Null,
            "cukup_stok": true,
        }));
    }

    Ok(hasil)
}

/// Rincian permintaan menunggu proses: ketersediaan stok dikurangi stok minimal.
async fn rincian_dengan_stok(kode_request: &str) -> laravel::Result<Vec<serde_json::Value>> {
    let details: Vec<PermintaanBarangDetail> = PermintaanBarangDetail::query()
        .filter(PermintaanBarangDetail::kode_request.eq(kode_request))
        .get()
        .await?;
    let mut hasil = Vec::new();
    for d in details {
        let (tersedia, minimal) =
            stok_tersedia(&d.kode_obat_alkes, d.jenis_barang.as_deref().unwrap_or("obat")).await?;
        let cukup = tersedia.saturating_sub(minimal);
        hasil.push(json!({
            "kode_barang": d.kode_obat_alkes,
            "nama_barang": d.nama_obat_alkes,
            "jumlah": d.qty,
            "jenis_barang": d.jenis_barang,
            "stock_tersedia": tersedia,
            "stok_minimal": minimal,
            "stok_tersedia_dikurangi_minimal": cukup,
            "cukup_stok": cukup >= d.qty,
        }));
    }

    Ok(hasil)
}

/// Jenis barang menurut master daftar barangnya, seperti lama.
async fn jenis_barang(kode: &str) -> String {
    super::models::DaftarBarang::query()
        .filter(super::models::DaftarBarang::kode.eq(kode))
        .first()
        .await
        .ok()
        .flatten()
        .and_then(|b| b.jenis_barang)
        .unwrap_or_else(|| "obat".to_owned())
}
