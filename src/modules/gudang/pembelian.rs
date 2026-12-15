//! Aksi pembelian (`Pembelian_Controller` aplikasi lama): halaman, simpan faktur beserta
//! rinciannya dan stok hasilnya, pembentukan nomor faktur, dan data cetak fakturnya
//! (halaman cetak peramban menggantikan PDF server).

use laravel::db;
use laravel::inertia::{self, Page};
use laravel::model::create;
use serde_json::json;

use super::pengaturan_gudang::{hari_ini, nama_pengguna};
use super::{
    domain,
    models::{
        DaftarHargaJual, DaftarHargaJualKlinik, Pembelian, PembelianInventarisDetail, PembelianObatDetail,
        SettingHargaJual, SettingHargaJualUtama, StokBarang, StokInventaris, StokInventarisKlinik, StokObatKlinik,
    },
};

/// Satu item rincian pembelian yang dikirim form halaman.
#[laravel::input]
#[validate(anyone)]
pub struct ItemPembelian {
    #[validate(required, max_length(255))]
    pub nama_obat_alkes: String,
    #[validate(required, max_length(255))]
    pub kode_obat_alkes: String,
    #[validate(required)]
    pub qty: String,
    #[validate(required)]
    pub harga_satuan: String,
    #[validate(max_length(255))]
    pub diskon: Option<String>,
    pub exp: Option<String>,
    pub batch: Option<String>,
    #[validate(required)]
    pub sub_total: String,
    pub lokasi: Option<String>,
    pub kondisi: Option<String>,
    pub tanggal_pembelian: Option<String>,
    pub penanggung_jawab: Option<String>,
    pub deskripsi_barang: Option<String>,
}

/// Masukan simpan pembelian.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPembelian {
    #[validate(required)]
    pub jenis_pembelian: String,
    pub kategori_pembelian: Option<String>,
    pub jenis_pembelian_tipe: Option<String>,
    #[validate(required)]
    pub nomor_faktur: String,
    pub supplier: Option<String>,
    pub no_po_sp: Option<String>,
    pub no_surat_jalan: Option<String>,
    pub no_faktur_supplier: Option<String>,
    pub tanggal_terima_barang: Option<String>,
    pub tanggal_faktur: Option<String>,
    pub tanggal_jatuh_tempo: Option<String>,
    pub pajak_ppn: Option<String>,
    pub metode_hna: Option<String>,
    pub diskon_header: Option<String>,
    pub sub_total: Option<String>,
    pub total_diskon: Option<String>,
    pub ppn_total: Option<String>,
    #[validate(required)]
    pub total: String,
    pub materai: Option<String>,
    pub koreksi: Option<String>,
    #[validate(required)]
    pub penerima_barang: String,
    pub tgl_pembelian: Option<String>,
    #[validate(required, max_items(500))]
    pub details: Vec<ItemPembelian>,
}

/// Halaman pembelian: judul dan daftar supplier.
pub async fn halaman() -> laravel::Result<Page> {
    let suppliers = super::master::daftar_supplier().await?;

    Ok(inertia::render(
        "module/pembelian/index",
        json!({
            "title": "Pembelian",
            "suppliers": serde_json::to_value(&suppliers).expect("supplier terserialisasi"),
        }),
    ))
}

/// Nomor faktur berikutnya menurut jenis pembelian, seperti `generateFakturPembelian`.
pub async fn nomor_faktur(jenis: &str) -> laravel::Result<String> {
    let awalan = match jenis {
        "inventaris" => "FIP-",
        "inventaris_klinik" => "FIPK-",
        "obat_klinik" => "INK-",
        _ => "INV-",
    };
    let awalan = format!("{awalan}{}-", super::pengaturan_gudang::tanggal_nomor());
    let terakhir: Option<String> = Pembelian::query()
        .filter(Pembelian::nomor_faktur.like(format!("{awalan}%")))
        .filter(Pembelian::jenis_pembelian.eq(jenis))
        .order_by(Pembelian::nomor_faktur.desc())
        .first()
        .await?
        .map(|p| p.nomor_faktur);

    Ok(domain::nomor_berikut_tanggal(&awalan, terakhir.as_deref()))
}

/// Data cetak faktur pembelian menurut nomornya, seperti `generatePdf` lama:
/// header faktur dan rincian obat atau inventaris menurut jenis pembeliannya.
/// Nomor faktur yang tidak dikenal menjawab 404.
pub async fn data_cetak(nomor_faktur: &str) -> laravel::Result<serde_json::Value> {
    let pembelian = Pembelian::query()
        .filter(Pembelian::nomor_faktur.eq(nomor_faktur))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let details = rincian_cetak(&pembelian).await?;
    let pengaturan = super::pengaturan_gudang::pengaturan_web().await?;

    Ok(json!({
        "pembelian": serde_json::to_value(&pembelian).expect("pembelian terserialisasi"),
        "details": details,
        "nama_klinik": pengaturan.as_ref().and_then(|p| p.nama.clone()),
        "alamat_klinik": pengaturan.as_ref().and_then(|p| p.alamat.clone()),
        "telepon_klinik": pengaturan.as_ref().and_then(|p| p.no_telp.clone()),
        "tanggal_jatuh_tempo": pembelian.tanggal_jatuh_tempo.clone().unwrap_or_else(|| "-".to_owned()),
        "ppn_display": ppn_display(pembelian.pajak_ppn.as_deref()),
    }))
}

/// Rincian cetak satu faktur: obat/alkes atau inventaris menurut jenis pembeliannya.
async fn rincian_cetak(pembelian: &Pembelian) -> laravel::Result<Vec<serde_json::Value>> {
    if matches!(pembelian.jenis_pembelian.as_deref(), Some("obat") | Some("obat_klinik")) {
        rincian_obat_cetak(&pembelian.nomor_faktur).await
    } else {
        rincian_inventaris_cetak(&pembelian.nomor_faktur).await
    }
}

/// Rincian cetak obat/alkes satu faktur.
async fn rincian_obat_cetak(nomor_faktur: &str) -> laravel::Result<Vec<serde_json::Value>> {
    let baris: Vec<PembelianObatDetail> = PembelianObatDetail::query()
        .filter(PembelianObatDetail::nomor_faktur.eq(nomor_faktur))
        .order_by(PembelianObatDetail::id)
        .get()
        .await?;

    Ok(baris
        .iter()
        .map(|d| {
            json!({
                "nama_barang": d.nama_obat_alkes,
                "qty": domain::angka_dari(&d.qty),
                "harga_satuan": domain::angka_dari(&d.harga_satuan),
                "expired": format_expired(&d.exp),
                "diskon": d.diskon,
                "batch": if d.batch.is_empty() { "-".to_owned() } else { d.batch.clone() },
                "subtotal": domain::angka_dari(&d.sub_total),
            })
        })
        .collect())
}

/// Rincian cetak inventaris satu faktur; subtotalnya qty kali harga barang.
async fn rincian_inventaris_cetak(kode: &str) -> laravel::Result<Vec<serde_json::Value>> {
    let baris: Vec<PembelianInventarisDetail> = PembelianInventarisDetail::query()
        .filter(PembelianInventarisDetail::kode.eq(kode))
        .order_by(PembelianInventarisDetail::id)
        .get()
        .await?;

    Ok(baris
        .iter()
        .map(|d| {
            json!({
                "nama_barang": d.nama_barang,
                "qty": domain::angka_dari(&d.qty_barang),
                "harga_satuan": domain::angka_dari(&d.harga_barang),
                "expired": format_expired(&d.masa_akhir_penggunaan),
                "diskon": "0%",
                "batch": d.batch.clone().unwrap_or_else(|| "-".to_owned()),
                "subtotal": domain::angka_dari(&d.qty_barang) * domain::angka_dari(&d.harga_barang),
            })
        })
        .collect())
}

/// Teks PPN cetak seperti lama: persen bila lebih dari nol, selain itu `0%`.
fn ppn_display(pajak_ppn: Option<&str>) -> String {
    let persen = domain::angka_dari(pajak_ppn.unwrap_or("0"));

    if persen > 0.0 {
        format!("{persen}%")
    } else {
        "0%".to_owned()
    }
}

/// Tanggal kedaluwarsa cetak `MM/YYYY` seperti lama; teks lain apa adanya, kosong menjadi `-`.
fn format_expired(expired: &str) -> String {
    if expired.is_empty() {
        return "-".to_owned();
    }
    if expired.len() == 7 && expired.as_bytes().get(4) == Some(&b'-') {
        return format!("{}/{}", &expired[5..], &expired[..4]);
    }

    expired.to_owned()
}

/// Simpan faktur pembelian: header, rincian, stok hasilnya, dan harga jualnya
/// dalam satu transaksi. Nomor faktur ganda ditolak dengan pesan lama.
pub async fn simpan(pengguna_id: i64, masukan: MasukanPembelian) -> laravel::Result<serde_json::Value> {
    if Pembelian::query()
        .filter(Pembelian::nomor_faktur.eq(&masukan.nomor_faktur))
        .exists()
        .await?
    {
        return Ok(json!({ "success": false, "message": "Nomor faktur sudah digunakan!" }));
    }

    let nomor = masukan.nomor_faktur.clone();
    let pencentang = PencentangHarga::muat().await?;

    db::transaction(async move |_| {
        create!(Pembelian {
            nomor_faktur: masukan.nomor_faktur.clone(),
            kategori_pembelian: masukan
                .kategori_pembelian
                .clone()
                .or(masukan.jenis_pembelian_tipe.clone()),
            supplier: masukan.supplier.clone(),
            no_po_sp: masukan.no_po_sp.clone(),
            no_faktur_supplier: masukan.no_faktur_supplier.clone(),
            no_surat_jalan: masukan.no_surat_jalan.clone(),
            tanggal_terima_barang: masukan.tanggal_terima_barang.clone(),
            tanggal_faktur: masukan.tanggal_faktur.clone(),
            tanggal_jatuh_tempo: masukan.tanggal_jatuh_tempo.clone(),
            pajak_ppn: Some(nol_saat_kosong(masukan.pajak_ppn.clone())),
            metode_hna: masukan.metode_hna.clone(),
            diskon_header: Some(nol_saat_kosong(masukan.diskon_header.clone())),
            sub_total: Some(nol_saat_kosong(masukan.sub_total.clone())),
            total_diskon: Some(nol_saat_kosong(masukan.total_diskon.clone())),
            ppn_total: Some(nol_saat_kosong(masukan.ppn_total.clone())),
            total: masukan.total.clone(),
            materai: Some(nol_saat_kosong(masukan.materai.clone())),
            koreksi: Some(nol_saat_kosong(masukan.koreksi.clone())),
            penerima_barang: masukan.penerima_barang.clone(),
            jenis_pembelian: Some(masukan.jenis_pembelian.clone()),
            tgl_pembelian: masukan.tgl_pembelian.clone().unwrap_or_else(|| hari_ini().to_string()),
        })
        .await?;

        for detail in &masukan.details {
            simpan_detail(pengguna_id, &masukan, detail, &pencentang).await?;
        }

        Ok(())
    })
    .await?;

    Ok(json!({ "success": true, "message": "Data pembelian berhasil disimpan!", "data": nomor }))
}

/// Persentase harga jual dari dua sumber pengaturan; setiap target memakai
/// pengaturannya sendiri dan hanya meminjam pasangannya bila kosong.
struct PencentangHarga {
    utama: [f64; 3],
    klinik: [f64; 3],
}

impl PencentangHarga {
    async fn muat() -> laravel::Result<Self> {
        let klinik = SettingHargaJual::query().first().await?;
        let utama = SettingHargaJualUtama::query().first().await?;
        let baca = |nilai: &Option<String>| nilai.as_deref().and_then(|t| t.parse::<f64>().ok());

        Ok(Self {
            utama: [
                baca(&utama.as_ref().map(|u| u.harga_jual_1.clone()))
                    .or(baca(&klinik.as_ref().map(|k| k.harga_jual_1.clone())))
                    .unwrap_or(0.0),
                baca(&utama.as_ref().map(|u| u.harga_jual_2.clone()))
                    .or(baca(&klinik.as_ref().map(|k| k.harga_jual_2.clone())))
                    .unwrap_or(0.0),
                baca(&utama.as_ref().map(|u| u.harga_jual_3.clone()))
                    .or(baca(&klinik.as_ref().map(|k| k.harga_jual_3.clone())))
                    .unwrap_or(0.0),
            ],
            klinik: [
                baca(&klinik.as_ref().map(|k| k.harga_jual_1.clone()))
                    .or(baca(&utama.as_ref().map(|u| u.harga_jual_1.clone())))
                    .unwrap_or(0.0),
                baca(&klinik.as_ref().map(|k| k.harga_jual_2.clone()))
                    .or(baca(&utama.as_ref().map(|u| u.harga_jual_2.clone())))
                    .unwrap_or(0.0),
                baca(&klinik.as_ref().map(|k| k.harga_jual_3.clone()))
                    .or(baca(&utama.as_ref().map(|u| u.harga_jual_3.clone())))
                    .unwrap_or(0.0),
            ],
        })
    }
}

/// Simpan satu item rincian: rinciannya, stok hasilnya, dan harga jualnya (obat saja).
async fn simpan_detail(
    pengguna_id: i64,
    masukan: &MasukanPembelian,
    detail: &ItemPembelian,
    pencentang: &PencentangHarga,
) -> laravel::Result<()> {
    let harga_satuan = domain::angka_dari(&detail.harga_satuan);

    if masukan.jenis_pembelian.starts_with("inventaris") {
        simpan_detail_inventaris(pengguna_id, &masukan.jenis_pembelian, masukan, detail, harga_satuan).await
    } else {
        simpan_detail_obat(
            pengguna_id,
            &masukan.jenis_pembelian,
            masukan,
            detail,
            harga_satuan,
            pencentang,
        )
        .await
    }
}

/// Rincian dan stok untuk pembelian inventaris.
async fn simpan_detail_inventaris(
    pengguna_id: i64,
    jenis: &str,
    masukan: &MasukanPembelian,
    detail: &ItemPembelian,
    harga_satuan: f64,
) -> laravel::Result<()> {
    catat_detail_inventaris(masukan, detail, harga_satuan).await?;
    let persiapan = persiapan_stok_inventaris(masukan, detail);

    if jenis == "inventaris" {
        simpan_stok_inventaris_utama(pengguna_id, masukan, detail, harga_satuan, persiapan).await?;
    } else {
        simpan_stok_inventaris_klinik(pengguna_id, masukan, detail, harga_satuan, persiapan).await?;
    }

    Ok(())
}

/// Catat rincian pembelian inventarisnya.
async fn catat_detail_inventaris(
    masukan: &MasukanPembelian,
    detail: &ItemPembelian,
    harga_satuan: f64,
) -> laravel::Result<()> {
    create!(PembelianInventarisDetail {
        kode: masukan.nomor_faktur.clone(),
        kode_barang: detail.kode_obat_alkes.clone(),
        nama_barang: detail.nama_obat_alkes.clone(),
        kategori_barang: "Inventaris".to_owned(),
        jenis_barang: "Medical Equipment".to_owned(),
        qty_barang: detail.qty.clone(),
        harga_barang: harga_satuan.to_string(),
        lokasi: detail.lokasi.clone().unwrap_or_else(|| "Gudang".to_owned()),
        kondisi: detail.kondisi.clone().unwrap_or_else(|| "Baik".to_owned()),
        batch: detail.batch.clone(),
        masa_akhir_penggunaan: detail.exp.clone().unwrap_or_default(),
        tanggal_pembelian: detail
            .tanggal_pembelian
            .clone()
            .unwrap_or_else(|| masukan.tgl_pembelian.clone().unwrap_or_default()),
        detail_barang: detail.deskripsi_barang.clone().unwrap_or_default(),
    })
    .await?;

    Ok(())
}

/// Nilai turunan satu item inventaris yang dipakai baris stoknya.
struct PersiapanStokInventaris {
    tanggal: String,
    deskripsi: String,
    lokasi: Option<String>,
    kondisi: Option<String>,
    penanggung_jawab: Option<String>,
}

/// Turunkan tanggal, deskripsi, dan identitas fisik stok inventaris satu item.
fn persiapan_stok_inventaris(masukan: &MasukanPembelian, detail: &ItemPembelian) -> PersiapanStokInventaris {
    PersiapanStokInventaris {
        tanggal: detail
            .tanggal_pembelian
            .clone()
            .unwrap_or_else(|| masukan.tgl_pembelian.clone().unwrap_or_default()),
        deskripsi: detail
            .deskripsi_barang
            .clone()
            .unwrap_or_else(|| format!("Batch: {}", detail.batch.as_deref().unwrap_or("-"))),
        lokasi: detail.lokasi.clone(),
        kondisi: detail.kondisi.clone(),
        penanggung_jawab: Some(detail.penanggung_jawab.clone().unwrap_or_else(|| "-".to_owned())),
    }
}

/// Simpan stok inventaris gudang utama dari satu item.
async fn simpan_stok_inventaris_utama(
    pengguna_id: i64,
    masukan: &MasukanPembelian,
    detail: &ItemPembelian,
    harga_satuan: f64,
    persiapan: PersiapanStokInventaris,
) -> laravel::Result<()> {
    create!(StokInventaris {
        user_input: Some(nama_pengguna(pengguna_id).await),
        kode_pembelian: masukan.nomor_faktur.clone(),
        kode_barang: detail.kode_obat_alkes.clone(),
        nama_barang: detail.nama_obat_alkes.clone(),
        kategori_barang: "Inventaris".to_owned(),
        jenis_barang: "Medical Equipment".to_owned(),
        qty_barang: detail.qty.parse::<i64>().unwrap_or(0),
        harga_barang: harga_satuan.to_string(),
        masa_akhir_penggunaan: detail.exp.clone().unwrap_or_default(),
        tanggal_pembelian: persiapan.tanggal,
        detail_barang: persiapan.deskripsi,
        lokasi: persiapan.lokasi,
        penanggung_jawab: persiapan.penanggung_jawab,
        kondisi: persiapan.kondisi,
        no_seri: detail.batch.clone(),
    })
    .await?;

    Ok(())
}

/// Simpan stok inventaris klinik dari satu item.
async fn simpan_stok_inventaris_klinik(
    pengguna_id: i64,
    masukan: &MasukanPembelian,
    detail: &ItemPembelian,
    harga_satuan: f64,
    persiapan: PersiapanStokInventaris,
) -> laravel::Result<()> {
    create!(StokInventarisKlinik {
        user_input: Some(nama_pengguna(pengguna_id).await),
        kode_pembelian: masukan.nomor_faktur.clone(),
        kode_barang: detail.kode_obat_alkes.clone(),
        nama_barang: detail.nama_obat_alkes.clone(),
        kategori_barang: "Inventaris".to_owned(),
        jenis_barang: "Medical Equipment".to_owned(),
        qty_barang: detail.qty.parse::<i64>().unwrap_or(0),
        harga_barang: harga_satuan.to_string(),
        masa_akhir_penggunaan: detail.exp.clone(),
        tanggal_pembelian: persiapan.tanggal,
        detail_barang: persiapan.deskripsi,
        lokasi: persiapan.lokasi,
        penanggung_jawab: persiapan.penanggung_jawab,
        kondisi: persiapan.kondisi,
        no_seri: detail.batch.clone(),
    })
    .await?;

    Ok(())
}

/// Rincian, stok, dan harga jual untuk pembelian obat/alkes.
async fn simpan_detail_obat(
    pengguna_id: i64,
    jenis: &str,
    masukan: &MasukanPembelian,
    detail: &ItemPembelian,
    harga_satuan: f64,
    pencentang: &PencentangHarga,
) -> laravel::Result<()> {
    catat_detail_obat(masukan, detail, harga_satuan).await?;

    let kedatangan = masukan
        .tanggal_terima_barang
        .clone()
        .unwrap_or_else(|| hari_ini().to_string());
    simpan_stok_obat(pengguna_id, jenis, detail, &kedatangan).await?;

    catat_harga_jual(
        pengguna_id,
        jenis,
        masukan,
        detail,
        harga_satuan,
        kedatangan,
        pencentang,
    )
    .await
}

/// Catat rincian pembelian obatnya.
async fn catat_detail_obat(
    masukan: &MasukanPembelian,
    detail: &ItemPembelian,
    harga_satuan: f64,
) -> laravel::Result<()> {
    create!(PembelianObatDetail {
        nomor_faktur: masukan.nomor_faktur.clone(),
        nama_obat_alkes: detail.nama_obat_alkes.clone(),
        kode_obat_alkes: detail.kode_obat_alkes.clone(),
        qty: detail.qty.clone(),
        harga_satuan: harga_satuan.to_string(),
        diskon: detail.diskon.clone().unwrap_or_else(|| "0".to_owned()),
        exp: detail.exp.clone().unwrap_or_default(),
        batch: detail.batch.clone().unwrap_or_default(),
        sub_total: detail.sub_total.clone(),
    })
    .await?;

    Ok(())
}

/// Simpan stok obat satu item pada stok utama atau klinik menurut jenisnya.
async fn simpan_stok_obat(
    pengguna_id: i64,
    jenis: &str,
    detail: &ItemPembelian,
    kedatangan: &str,
) -> laravel::Result<()> {
    if jenis == "obat" {
        create!(StokBarang {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_obat_alkes: detail.kode_obat_alkes.clone(),
            nama_obat_alkes: detail.nama_obat_alkes.clone(),
            qty: detail.qty.parse::<i64>().unwrap_or(0),
            tanggal_terima_obat: kedatangan.to_owned(),
            expired: detail.exp.clone().unwrap_or_default(),
            nomor_seri: detail.batch.clone(),
        })
        .await?;
    } else {
        create!(StokObatKlinik {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_obat_alkes: detail.kode_obat_alkes.clone(),
            nama_obat_alkes: detail.nama_obat_alkes.clone(),
            nomor_seri: detail.batch.clone(),
            qty: detail.qty.clone(),
            tanggal_terima_obat: kedatangan.to_owned(),
            expired: detail.exp.clone(),
        })
        .await?;
    }

    Ok(())
}

/// Hitung harga dasar dan tiga harga jual item obat lalu simpan pada riwayat harganya.
async fn catat_harga_jual(
    pengguna_id: i64,
    jenis: &str,
    masukan: &MasukanPembelian,
    detail: &ItemPembelian,
    harga_satuan: f64,
    kedatangan: String,
    pencentang: &PencentangHarga,
) -> laravel::Result<()> {
    let terhitung = hitung_harga_jual(jenis, masukan, detail, harga_satuan, pencentang);

    simpan_harga_jual(pengguna_id, jenis, detail, &terhitung, &kedatangan).await?;

    Ok(())
}

/// Simpan hitungan harga jual satu item pada riwayat harga klinik atau utama.
async fn simpan_harga_jual(
    pengguna_id: i64,
    jenis: &str,
    detail: &ItemPembelian,
    terhitung: &HargaJualTerhitung,
    kedatangan: &str,
) -> laravel::Result<()> {
    if jenis == "obat_klinik" {
        create!(DaftarHargaJualKlinik {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_obat_alkes: detail.kode_obat_alkes.clone(),
            nama_obat_alkes: detail.nama_obat_alkes.clone(),
            harga_dasar: terhitung.dasar.to_string(),
            harga_jual_1: Some(terhitung.jual_1.to_string()),
            harga_jual_2: Some(terhitung.jual_2.to_string()),
            harga_jual_3: Some(terhitung.jual_3.to_string()),
            diskon: terhitung.diskon.to_string(),
            ppn: terhitung.ppn.to_string(),
            tanggal_obat_masuk: kedatangan.to_owned(),
            jenis: "klinik".to_owned(),
        })
        .await?;
    } else {
        create!(DaftarHargaJual {
            user_input: Some(nama_pengguna(pengguna_id).await),
            kode_obat_alkes: detail.kode_obat_alkes.clone(),
            nama_obat_alkes: detail.nama_obat_alkes.clone(),
            harga_dasar: terhitung.dasar.to_string(),
            harga_jual_1: Some(terhitung.jual_1.to_string()),
            harga_jual_2: Some(terhitung.jual_2.to_string()),
            harga_jual_3: Some(terhitung.jual_3.to_string()),
            diskon: terhitung.diskon.to_string(),
            ppn: terhitung.ppn.to_string(),
            tanggal_obat_masuk: kedatangan.to_owned(),
            jenis: "utama".to_owned(),
        })
        .await?;
    }

    Ok(())
}

/// Hasil hitung harga dasar dan harga jual satu item obat.
struct HargaJualTerhitung {
    dasar: f64,
    diskon: f64,
    ppn: f64,
    jual_1: f64,
    jual_2: f64,
    jual_3: f64,
}

/// Hitung harga dasar (termasuk diskonnya) dan tiga harga jual satu item obat.
fn hitung_harga_jual(
    jenis: &str,
    masukan: &MasukanPembelian,
    detail: &ItemPembelian,
    harga_satuan: f64,
    pencentang: &PencentangHarga,
) -> HargaJualTerhitung {
    let metode = masukan
        .metode_hna
        .as_deref()
        .and_then(|m| m.parse::<u8>().ok())
        .unwrap_or(1);
    let (persen, berpersen) = domain::persen_dari(detail.diskon.as_deref().unwrap_or("0"));
    let ppn = domain::angka_dari(masukan.pajak_ppn.as_deref().unwrap_or("0"));
    let (dasar, diskon, ppn_nominal) = domain::harga_dasar(
        metode,
        harga_satuan,
        if berpersen { persen } else { 0.0 },
        if berpersen { 0.0 } else { persen },
        ppn,
    );
    let dasar = dasar.ceil();
    let persentase = if jenis == "obat_klinik" {
        pencentang.klinik
    } else {
        pencentang.utama
    };

    HargaJualTerhitung {
        dasar,
        diskon,
        ppn: ppn_nominal,
        jual_1: domain::harga_jual(dasar, persentase[0]),
        jual_2: domain::harga_jual(dasar, persentase[1]),
        jual_3: domain::harga_jual(dasar, persentase[2]),
    }
}

/// Nominal kosong menjadi `0` seperti lama (`?: '0'`).
fn nol_saat_kosong(nilai: Option<String>) -> String {
    nilai.filter(|teks| !teks.is_empty()).unwrap_or_else(|| "0".to_owned())
}
