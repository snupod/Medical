//! Aksi radiologi: order draf, verifikasi dengan pengawasan status kehamilan, bacaan radiolog,
//! dan pembatalan. Mengikuti `LayananRadiologi` dan `OrderRadiologi_Controller` aplikasi lama.

use std::collections::BTreeMap;

use jiff::Span;
use jiff::civil::Date;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::pagination::Paginator;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::waktu::ZONA_WAKTU;
use crate::modules::pasien::Pasien;
use crate::modules::pendaftaran::Pendaftaran;
use crate::modules::sdm_payroll::Dokter;

use super::domain::{StatusOrderRadiologi, prioritas_dari};
use super::lab::{PasienRingkas, PendaftaranRingkas};
use super::models::{RadiologiHasil, RadiologiOrder, RadiologiOrderItem};

/// Banyaknya baris per halaman daftar order, seperti aplikasi lama.
pub const BARIS_PER_HALAMAN: u64 = 25;

/// Galat aturan radiologi; handler membalasnya dengan flash `error` seperti lama.
fn galat(pesan: impl Into<String>) -> Galat {
    Galat::baru(JenisGalat::AturanBisnis, pesan)
}

// ---------------------------------------------------------------------------
// Masukan
// ---------------------------------------------------------------------------

/// Masukan form order radiologi; status kehamilan wajib dipilih, bukan dibiarkan kosong.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanOrder {
    #[validate(required, exists(Pendaftaran::id))]
    pub pendaftaran_id: i64,
    #[validate(required, exists(Pasien::id))]
    pub pasien_id: i64,
    #[validate(exists(Dokter::id))]
    pub dokter_id: Option<i64>,
    #[validate(max_length(20))]
    pub modality: Option<String>,
    #[validate(required, one_of(["rutin", "segera", "darurat"]))]
    pub prioritas: String,
    #[validate(required)]
    pub tanggal: Date,
    #[validate(required)]
    pub hamil: bool,
    #[validate(min_value(1), max_value(400))]
    pub berat_badan_kg: Option<i32>,
    #[validate(max_length(2000))]
    pub catatan: Option<String>,
    #[validate(required, min_items(1), max_items(50))]
    pub items: Vec<ItemPemeriksaan>,
}

/// Satu pemeriksaan pada order radiologi.
#[laravel::input]
#[validate(anyone)]
pub struct ItemPemeriksaan {
    #[validate(required, max_length(191))]
    pub nama_pemeriksaan: String,
    pub pemeriksaan_id: Option<i64>,
    pub jenis_id: Option<i64>,
    #[validate(max_length(60))]
    pub ruang_id: Option<String>,
    #[validate(min_value(0.0))]
    pub tarif: Option<f64>,
}

/// Masukan bacaan radiolog.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanBaca {
    #[validate(required, max_length(5000))]
    pub temuan: String,
    #[validate(required, max_length(5000))]
    pub kesan: String,
    #[validate(required)]
    pub abnormal: bool,
    #[validate(max_length(100))]
    pub study_instance_uid: Option<String>,
}

/// Masukan pembatalan order.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanBatal {
    #[validate(required, max_length(1000))]
    pub catatan: String,
}

/// Saringan halaman daftar order radiologi.
#[laravel::query]
#[derive(Serialize)]
pub struct Saringan {
    pub status: Option<String>,
    pub prioritas: Option<String>,
    pub episode_id: Option<i64>,
}

// ---------------------------------------------------------------------------
// Halaman
// ---------------------------------------------------------------------------

/// Baris order radiologi pada halaman daftar (`orders.data[]`).
#[derive(Serialize)]
pub struct BarisOrder {
    pub id: i64,
    pub episode_type: String,
    pub episode_id: Option<i64>,
    pub pasien_id: Option<i64>,
    pub pendaftaran_id: Option<i64>,
    pub dokter_id: Option<i64>,
    pub modality: Option<String>,
    pub prioritas: String,
    pub tanggal: String,
    pub target_baca: Option<String>,
    pub status: String,
    pub hamil: Option<bool>,
    pub berat_badan_kg: Option<i32>,
    pub catatan: Option<String>,
    pub pasien: Option<PasienRingkas>,
    pub items: Vec<BarisItem>,
}

/// Satu item pemeriksaan pada prop halaman.
#[derive(Serialize, Clone)]
pub struct BarisItem {
    pub id: i64,
    pub radiologi_order_id: i64,
    pub nama_pemeriksaan: String,
    pub pemeriksaan_id: Option<i64>,
    pub jenis_id: Option<i64>,
    pub ruang_id: Option<String>,
    pub tarif: Option<f64>,
}

/// Satu bacaan radiologi pada prop halaman.
#[derive(Serialize)]
pub struct BarisHasil {
    pub id: i64,
    pub radiologi_order_id: i64,
    pub radiologi_order_item_id: Option<i64>,
    pub temuan: Option<String>,
    pub kesan: Option<String>,
    pub abnormal: bool,
    pub study_instance_uid: Option<String>,
    pub dibaca_oleh: Option<i64>,
    pub dibaca_pada: Option<String>,
}

/// Halaman daftar order radiologi: terbaru lebih dahulu, dengan pasien dan itemnya, plus
/// hitungan antrean yang terlampaui batas baca.
pub async fn halaman(saringan: &Saringan) -> laravel::Result<Paginator<BarisOrder>> {
    let mut daftar = RadiologiOrder::query().order_by(RadiologiOrder::id.desc());
    if let Some(status) = &saringan.status {
        daftar = daftar.filter(RadiologiOrder::status.eq(status.as_str()));
    }
    if let Some(prioritas) = &saringan.prioritas {
        daftar = daftar.filter(RadiologiOrder::prioritas.eq(prioritas.as_str()));
    }
    if let Some(episode) = saringan.episode_id
        && episode > 0
    {
        daftar = daftar
            .filter(RadiologiOrder::episode_type.eq("pendaftaran"))
            .filter(RadiologiOrder::episode_id.eq(episode));
    }

    let halaman = daftar.paginate(BARIS_PER_HALAMAN).await?;
    let pasien = pasien_ringkas(halaman.items()).await?;
    let items = item_ringkas(halaman.items()).await?;

    Ok(halaman.map(|o| BarisOrder {
        id: o.id,
        episode_type: o.episode_type.clone(),
        episode_id: o.episode_id,
        pasien_id: o.pasien_id,
        pendaftaran_id: o.pendaftaran_id,
        dokter_id: o.dokter_id,
        modality: o.modality.clone(),
        prioritas: o.prioritas.clone(),
        tanggal: o.tanggal.to_string(),
        target_baca: o.target_baca.map(|saat| saat.to_string()),
        status: o.status.clone(),
        hamil: o.hamil,
        berat_badan_kg: o.berat_badan_kg,
        catatan: o.catatan.clone(),
        pasien: o.pasien_id.and_then(|id| pasien.get(&id).cloned()),
        items: items.get(&o.id).cloned().unwrap_or_default(),
    }))
}

/// Jumlah order diverifikasi yang terlampaui batas baca menurut prioritasnya.
pub async fn antrean_terlambat() -> laravel::Result<i64> {
    RadiologiOrder::query()
        .filter(RadiologiOrder::status.eq(StatusOrderRadiologi::Diverifikasi.value()))
        .filter(RadiologiOrder::target_baca.is_not_null())
        .filter(RadiologiOrder::target_baca.lt(laravel::now().timestamp()))
        .count()
        .await
        .map(|jumlah| jumlah as i64)
}

/// Peta id pasien → ringkasannya, dalam satu kueri.
async fn pasien_ringkas(orders: &[RadiologiOrder]) -> laravel::Result<BTreeMap<i64, PasienRingkas>> {
    let mut id_kumpulan: Vec<i64> = orders.iter().filter_map(|o| o.pasien_id).collect();
    id_kumpulan.sort_unstable();
    id_kumpulan.dedup();
    if id_kumpulan.is_empty() {
        return Ok(Default::default());
    }

    Ok(Pasien::query()
        .filter(Pasien::id.is_in(&id_kumpulan))
        .get()
        .await?
        .into_iter()
        .map(|p| {
            (
                p.id,
                PasienRingkas {
                    id: p.id,
                    nama: p.nama.clone(),
                    no_rm: p.no_rm.clone(),
                },
            )
        })
        .collect())
}

/// Peta id order → itemnya, dalam satu kueri.
async fn item_ringkas(orders: &[RadiologiOrder]) -> laravel::Result<BTreeMap<i64, Vec<BarisItem>>> {
    let id_order: Vec<i64> = orders.iter().map(|o| o.id).collect();
    if id_order.is_empty() {
        return Ok(Default::default());
    }
    let items: Vec<RadiologiOrderItem> = RadiologiOrderItem::query()
        .filter(RadiologiOrderItem::radiologi_order_id.is_in(&id_order))
        .order_by(RadiologiOrderItem::id)
        .get()
        .await?;

    let mut peta: BTreeMap<i64, Vec<BarisItem>> = Default::default();
    for item in items {
        peta.entry(item.radiologi_order_id).or_default().push(BarisItem {
            id: item.id,
            radiologi_order_id: item.radiologi_order_id,
            nama_pemeriksaan: item.nama_pemeriksaan.clone(),
            pemeriksaan_id: item.pemeriksaan_id,
            jenis_id: item.jenis_id,
            ruang_id: item.ruang_id.clone(),
            tarif: item.tarif.as_ref().and_then(|v| v.to_f64()),
        });
    }

    Ok(peta)
}

/// Data formulir order baru: pendaftaran terbaru dengan pasiennya, daftar dokter, dan master
/// radiologi (jenis beserta pemeriksaannya) dari modul `master`.
pub async fn formulir() -> laravel::Result<(
    Vec<PendaftaranLengkap>,
    Vec<BarisDokter>,
    serde_json::Value,
    serde_json::Value,
)> {
    let pilihan_pendaftaran = pilihan_pendaftaran_terbaru().await?;
    let pilihan_dokter: Vec<BarisDokter> = Dokter::query()
        .order_by(Dokter::nama)
        .limit(200)
        .get()
        .await?
        .into_iter()
        .map(|d| BarisDokter { id: d.id, nama: d.nama })
        .collect();
    let daftar_jenis = crate::modules::master::medis::daftar_radiologi_jenis().await?;
    let radiologi_pemeriksaan = crate::modules::master::medis::daftar_radiologi_pemeriksaan().await?;

    Ok((pilihan_pendaftaran, pilihan_dokter, daftar_jenis, radiologi_pemeriksaan))
}

/// Pendaftaran terbaru beserta pasiennya untuk pemilih formulir.
async fn pilihan_pendaftaran_terbaru() -> laravel::Result<Vec<PendaftaranLengkap>> {
    let terakhir: Vec<Pendaftaran> = Pendaftaran::query()
        .order_by(Pendaftaran::id.desc())
        .limit(200)
        .get()
        .await?;
    let mut id_pasien: Vec<i64> = terakhir.iter().filter_map(|p| p.pasien_id).collect();
    id_pasien.sort_unstable();
    id_pasien.dedup();
    let pasien: BTreeMap<i64, PasienRingkas> = Pasien::query()
        .filter(Pasien::id.is_in(&id_pasien))
        .get()
        .await?
        .into_iter()
        .map(|p| {
            (
                p.id,
                PasienRingkas {
                    id: p.id,
                    nama: p.nama.clone(),
                    no_rm: p.no_rm.clone(),
                },
            )
        })
        .collect();

    Ok(terakhir
        .into_iter()
        .map(|p| PendaftaranLengkap {
            id: p.id,
            nomor_register: p.nomor_register.clone(),
            tanggal_kujungan: p.tanggal_kujungan.clone(),
            pasien: p.pasien_id.and_then(|id| pasien.get(&id).cloned()),
        })
        .collect())
}

/// Pilihan pendaftaran pada formulir order radiologi.
#[derive(Serialize)]
pub struct PendaftaranLengkap {
    pub id: i64,
    pub nomor_register: String,
    pub tanggal_kujungan: String,
    pub pasien: Option<PasienRingkas>,
}

/// Pilihan dokter pada formulir order radiologi.
#[derive(Serialize)]
pub struct BarisDokter {
    pub id: i64,
    pub nama: String,
}

/// Detail order beserta item dan hasil bacaannya.
#[derive(Serialize)]
pub struct BarisOrderDetail {
    pub id: i64,
    pub episode_type: String,
    pub episode_id: Option<i64>,
    pub pasien_id: Option<i64>,
    pub pendaftaran_id: Option<i64>,
    pub dokter_id: Option<i64>,
    pub modality: Option<String>,
    pub prioritas: String,
    pub tanggal: String,
    pub target_baca: Option<String>,
    pub status: String,
    pub hamil: Option<bool>,
    pub berat_badan_kg: Option<i32>,
    pub catatan: Option<String>,
    pub pasien: Option<PasienLengkap>,
    pub pendaftaran: Option<PendaftaranRingkas>,
    pub dokter: Option<BarisDokter>,
    pub items: Vec<BarisItem>,
    pub hasils: Vec<BarisHasil>,
}

/// Pasien dengan tanggal lahir dan jenis kelaminnya, seperti prop detail lama.
#[derive(Serialize, Clone)]
pub struct PasienLengkap {
    pub id: i64,
    pub nama: String,
    pub no_rm: String,
    pub tanggal_lahir: Option<String>,
    pub jenis_kelamin: Option<String>,
}

/// Halaman detail order radiologi.
pub async fn detail(order: RadiologiOrder) -> laravel::Result<BarisOrderDetail> {
    let (pasien, pendaftaran, dokter) = terkait_detail(&order).await?;
    let (items, hasils) = item_dan_hasil_detail(order.id).await?;

    Ok(BarisOrderDetail {
        id: order.id,
        episode_type: order.episode_type.clone(),
        episode_id: order.episode_id,
        pasien_id: order.pasien_id,
        pendaftaran_id: order.pendaftaran_id,
        dokter_id: order.dokter_id,
        modality: order.modality.clone(),
        prioritas: order.prioritas.clone(),
        tanggal: order.tanggal.to_string(),
        target_baca: order.target_baca.map(|saat| saat.to_string()),
        status: order.status.clone(),
        hamil: order.hamil,
        berat_badan_kg: order.berat_badan_kg,
        catatan: order.catatan.clone(),
        pasien,
        pendaftaran,
        dokter,
        items,
        hasils,
    })
}

/// Pasien, pendaftaran, dan dokter milik order untuk detail; ketiganya kueri terpisah berurutan.
async fn terkait_detail(
    order: &RadiologiOrder,
) -> laravel::Result<(Option<PasienLengkap>, Option<PendaftaranRingkas>, Option<BarisDokter>)> {
    let pasien: Option<PasienLengkap> = match order.pasien_id {
        Some(id) => Pasien::find(id).await?.map(|p| PasienLengkap {
            id: p.id,
            nama: p.nama.clone(),
            no_rm: p.no_rm.clone(),
            tanggal_lahir: p.tanggal_lahir.map(|tanggal| tanggal.to_string()),
            jenis_kelamin: p.jenis_kelamin.clone(),
        }),
        None => None,
    };
    let pendaftaran: Option<PendaftaranRingkas> = match order.pendaftaran_id {
        Some(id) => Pendaftaran::find(id).await?.map(|p| PendaftaranRingkas {
            id: p.id,
            nomor_register: p.nomor_register.clone(),
            tanggal_kujungan: p.tanggal_kujungan.clone(),
        }),
        None => None,
    };
    let dokter: Option<BarisDokter> = match order.dokter_id {
        Some(id) => Dokter::find(id).await?.map(|d| BarisDokter { id: d.id, nama: d.nama }),
        None => None,
    };

    Ok((pasien, pendaftaran, dokter))
}

/// Item dan hasil bacaan satu order untuk detail, urut id.
async fn item_dan_hasil_detail(order_id: i64) -> laravel::Result<(Vec<BarisItem>, Vec<BarisHasil>)> {
    let items: Vec<RadiologiOrderItem> = RadiologiOrderItem::query()
        .filter(RadiologiOrderItem::radiologi_order_id.eq(order_id))
        .order_by(RadiologiOrderItem::id)
        .get()
        .await?;
    let hasils: Vec<RadiologiHasil> = RadiologiHasil::query()
        .filter(RadiologiHasil::radiologi_order_id.eq(order_id))
        .order_by(RadiologiHasil::id)
        .get()
        .await?;

    Ok((
        items.iter().map(baris_item).collect(),
        hasils.iter().map(baris_hasil).collect(),
    ))
}

/// Satu baris item pemeriksaan pada detail order.
fn baris_item(item: &RadiologiOrderItem) -> BarisItem {
    BarisItem {
        id: item.id,
        radiologi_order_id: item.radiologi_order_id,
        nama_pemeriksaan: item.nama_pemeriksaan.clone(),
        pemeriksaan_id: item.pemeriksaan_id,
        jenis_id: item.jenis_id,
        ruang_id: item.ruang_id.clone(),
        tarif: item.tarif.as_ref().and_then(|v| v.to_f64()),
    }
}

/// Satu baris hasil bacaan pada detail order.
fn baris_hasil(h: &RadiologiHasil) -> BarisHasil {
    BarisHasil {
        id: h.id,
        radiologi_order_id: h.radiologi_order_id,
        radiologi_order_item_id: h.radiologi_order_item_id,
        temuan: h.temuan.clone(),
        kesan: h.kesan.clone(),
        abnormal: h.abnormal,
        study_instance_uid: h.study_instance_uid.clone(),
        dibaca_oleh: h.dibaca_oleh,
        dibaca_pada: h.dibaca_pada.map(|saat| saat.to_string()),
    }
}

// ---------------------------------------------------------------------------
// Alur order
// ---------------------------------------------------------------------------

/// Simpan order sebagai draf beserta item pemeriksaannya.
pub async fn buat(input: MasukanOrder, oleh: i64) -> laravel::Result<RadiologiOrder> {
    let tanggal = tengah_malam(input.tanggal)?;
    let order = create!(RadiologiOrder {
        episode_type: "pendaftaran".to_owned(),
        episode_id: Some(input.pendaftaran_id),
        pendaftaran_id: Some(input.pendaftaran_id),
        pasien_id: Some(input.pasien_id),
        dokter_id: input.dokter_id,
        modality: input.modality.clone(),
        prioritas: input.prioritas.clone(),
        tanggal,
        hamil: Some(input.hamil),
        berat_badan_kg: input.berat_badan_kg,
        catatan: input.catatan.clone(),
        status: StatusOrderRadiologi::Draf.value().to_owned(),
        dibuat_oleh: Some(oleh),
    })
    .await?;
    for item in &input.items {
        create!(RadiologiOrderItem {
            radiologi_order_id: order.id,
            pemeriksaan_id: item.pemeriksaan_id,
            jenis_id: item.jenis_id,
            nama_pemeriksaan: item.nama_pemeriksaan.clone(),
            ruang_id: item.ruang_id.clone(),
            tarif: item.tarif.map(|v| Decimal::try_from(v).unwrap_or_default()),
        })
        .await?;
    }

    Ok(order)
}

/// Verifikasi order: periksa status kehamilan dan tetapkan target baca menurut prioritas.
pub async fn verifikasi(order: RadiologiOrder) -> Result<RadiologiOrder, Galat> {
    let status = StatusOrderRadiologi::dari(&order.status).unwrap_or(StatusOrderRadiologi::Draf);
    if !status.boleh_ke(StatusOrderRadiologi::Diverifikasi) {
        return Err(galat(format!(
            "Order berstatus '{}' tidak dapat diproses lebih lanjut.",
            status.label()
        )));
    }
    if !RadiologiOrderItem::query()
        .filter(RadiologiOrderItem::radiologi_order_id.eq(order.id))
        .exists()
        .await
        .map_err(dari_galat_framework)?
    {
        return Err(galat("Order tanpa pemeriksaan tidak dapat diverifikasi."));
    }
    if order.hamil.is_none() {
        return Err(galat(
            "Status kehamilan pasien belum diketahui. Pemeriksaan radiologi tidak boleh \
             diverifikasi tanpa informasi ini karena menentukan pemaparan radiasi.",
        ));
    }

    let prioritas = prioritas_dari(&order.prioritas);
    let target = order
        .tanggal
        .checked_add(Span::new().hours(prioritas.batas_jam()))
        .map_err(|galat_jiff| Galat::baru(JenisGalat::Sistem, galat_jiff.to_string()))?;

    let mut order = order;
    update!(order {
        status: StatusOrderRadiologi::Diverifikasi.value().to_owned(),
        target_baca: Some(target),
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(order)
}

/// Simpan bacaan radiolog dan tutup order.
pub async fn baca(order: RadiologiOrder, input: MasukanBaca, oleh: i64) -> Result<RadiologiHasil, Galat> {
    let status = StatusOrderRadiologi::dari(&order.status).unwrap_or(StatusOrderRadiologi::Draf);
    if !status.boleh_ke(StatusOrderRadiologi::SelesaiDibaca) {
        return Err(galat(format!(
            "Order berstatus '{}' tidak dapat diproses lebih lanjut.",
            status.label()
        )));
    }
    if input.temuan.trim().is_empty() && input.kesan.trim().is_empty() {
        return Err(galat(
            "Bacaan radiolog belum diisi. Order tidak dapat ditutup tanpa temuan maupun kesan.",
        ));
    }

    let mut order = order;
    create!(RadiologiHasil {
        radiologi_order_id: order.id,
        temuan: Some(input.temuan.clone()),
        kesan: Some(input.kesan.clone()),
        abnormal: input.abnormal,
        study_instance_uid: input.study_instance_uid.clone(),
        dibaca_oleh: Some(oleh),
        dibaca_pada: Some(laravel::now().timestamp()),
    })
    .await
    .map_err(dari_galat_framework)?;
    update!(order {
        status: StatusOrderRadiologi::SelesaiDibaca.value().to_owned()
    })
    .await
    .map_err(dari_galat_framework)?;

    order_hasil_terakhir(order.id).await.map_err(dari_galat_framework)
}

/// Bacaan terakhir order; dipakai jawaban penyimpanan bacaan.
async fn order_hasil_terakhir(order: i64) -> laravel::Result<RadiologiHasil> {
    RadiologiHasil::query()
        .filter(RadiologiHasil::radiologi_order_id.eq(order))
        .order_by(RadiologiHasil::id.desc())
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("hasil hilang"))
}

/// Batalkan order yang belum selesai dibaca; pembatalannya wajib berserta keterangan.
pub async fn batalkan(order: RadiologiOrder, input: MasukanBatal) -> Result<RadiologiOrder, Galat> {
    let status = StatusOrderRadiologi::dari(&order.status).unwrap_or(StatusOrderRadiologi::Draf);
    if !status.boleh_ke(StatusOrderRadiologi::Dibatalkan) {
        return Err(galat(format!(
            "Order berstatus '{}' tidak dapat diproses lebih lanjut.",
            status.label()
        )));
    }
    if input.catatan.trim().is_empty() {
        return Err(galat("Pembatalan order wajib disertai keterangan."));
    }

    let mut order = order;
    update!(order {
        status: StatusOrderRadiologi::Dibatalkan.value().to_owned(),
        catatan: Some(input.catatan.clone()),
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(order)
}

/// Tengah malam `tanggal` di zona aplikasi, sebagai waktu UTC.
fn tengah_malam(tanggal: Date) -> laravel::Result<Timestamp> {
    tanggal
        .at(0, 0, 0, 0)
        .in_tz(ZONA_WAKTU)
        .map(|hari| hari.timestamp())
        .map_err(|galat| laravel::Error::msg(galat.to_string()))
}
