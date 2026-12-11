//! Aksi laboratorium: pembuatan dan perpindahan status order, penyimpanan dan finalisasi hasil,
//! serta halaman daftar dan detailnya. Mengikuti perilaku `LayananOrderLab`, `GeneratorNomorOrderLab`,
//! dan `PenyimpanHasilLab` aplikasi lama.

use std::collections::BTreeMap;

use jiff::civil::Date;
use laravel::db::{self, col, values};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::pagination::Paginator;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::Value;

use crate::adaptor::galat::{dari_galat_framework, ke_galat_framework};
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::waktu;
use crate::modules::pasien::Pasien;
use crate::modules::pendaftaran::Pendaftaran;

use super::domain::{self, BenderaNilai, Rentang, StatusHasilLab, StatusOrderLab};
use super::models::{LabHasil, LabOrder, LabOrderItem, LabParameter, LabRentangRujukan};

/// Banyaknya baris per halaman daftar order, seperti aplikasi lama.
pub const BARIS_PER_HALAMAN: u64 = 25;

/// Galat aturan yang dibalas dengan flash `error` seperti lama.
fn galat_aturan(pesan: impl Into<String>) -> Galat {
    Galat::baru(JenisGalat::AturanBisnis, pesan)
}

// ---------------------------------------------------------------------------
// Order dan status
// ---------------------------------------------------------------------------

/// Masukan form order laboratorium; bentuknya sama dengan halaman lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanOrder {
    #[validate(required, exists(Pendaftaran::id))]
    pub pendaftaran_id: i64,
    pub cito: Option<bool>,
    #[validate(max_length(20))]
    pub icd10: Option<String>,
    #[validate(max_length(2000))]
    pub catatan: Option<String>,
    #[validate(required, min_items(1))]
    pub items: Vec<ItemOrder>,
}

/// Satu pemeriksaan pada order baru.
#[laravel::input]
#[validate(anyone)]
pub struct ItemOrder {
    #[validate(required, max_length(150))]
    pub nama: String,
    #[validate(max_length(150))]
    pub bidang: Option<String>,
    #[validate(max_length(150))]
    pub sub_bidang: Option<String>,
    #[validate(min_value(0.0))]
    pub tarif: Option<f64>,
    pub parameter_ids: Option<Vec<i64>>,
}

/// Baris order pada halaman daftar (`orders.data[]`).
#[derive(Serialize)]
pub struct BarisOrder {
    pub id: i64,
    pub nomor: String,
    pub tanggal: String,
    pub status: String,
    pub cito: bool,
    pub icd10: Option<String>,
    pub catatan: Option<String>,
    pub pasien: Option<PasienRingkas>,
    pub pendaftaran: Option<PendaftaranRingkas>,
}

/// Ringkasan pasien pada prop halaman.
#[derive(Serialize, Clone)]
pub struct PasienRingkas {
    pub id: i64,
    pub nama: String,
    pub no_rm: String,
}

/// Ringkasan pendaftaran pada prop halaman.
#[derive(Serialize, Clone)]
pub struct PendaftaranRingkas {
    pub id: i64,
    pub nomor_register: String,
    pub tanggal_kujungan: String,
}

/// Saringan halaman daftar order: `?status=` dan `?cari=`.
#[laravel::query]
#[derive(Serialize)]
pub struct Saringan {
    pub status: Option<String>,
    pub cari: Option<String>,
}

/// Halaman daftar order laboratorium: berpaginasi, terbaru lebih dahulu, dengan pasien dan
/// pendaftarannya.
pub async fn halaman(saringan: &Saringan) -> laravel::Result<Paginator<BarisOrder>> {
    let mut daftar = LabOrder::query()
        .order_by(LabOrder::tanggal.desc())
        .order_by(LabOrder::id.desc());
    if let Some(status) = &saringan.status {
        daftar = daftar.filter(LabOrder::status.eq(status.as_str()));
    }
    if let Some(cari) = &saringan.cari {
        let pola = format!("%{cari}%");
        let id_pasien: Vec<i64> = Pasien::query()
            .filter(db::any([Pasien::nama.like(pola.clone()), Pasien::no_rm.like(pola)]))
            .pluck(Pasien::id)
            .await?;
        daftar = daftar.filter(LabOrder::pasien_id.is_in(&id_pasien));
    }

    let halaman = daftar.paginate(BARIS_PER_HALAMAN).await?;
    let pasien = pasien_ringkas(halaman.items()).await?;
    let pendaftaran = pendaftaran_ringkas(halaman.items()).await?;

    Ok(halaman.map(|o| BarisOrder {
        id: o.id,
        nomor: o.nomor.clone(),
        tanggal: o.tanggal.to_string(),
        status: o.status.clone(),
        cito: o.cito,
        icd10: o.icd10.clone(),
        catatan: o.catatan.clone(),
        pasien: pasien.get(&o.pasien_id).cloned(),
        pendaftaran: pendaftaran.get(&o.pendaftaran_id).cloned(),
    }))
}

/// Peta id pasien → ringkasannya, dalam satu kueri.
async fn pasien_ringkas(orders: &[LabOrder]) -> laravel::Result<BTreeMap<i64, PasienRingkas>> {
    let mut id_kumpulan: Vec<i64> = orders.iter().map(|o| o.pasien_id).collect();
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

/// Peta id pendaftaran → ringkasannya, dalam satu kueri.
async fn pendaftaran_ringkas(orders: &[LabOrder]) -> laravel::Result<BTreeMap<i64, PendaftaranRingkas>> {
    let mut id_kumpulan: Vec<i64> = orders.iter().map(|o| o.pendaftaran_id).collect();
    id_kumpulan.sort_unstable();
    id_kumpulan.dedup();
    if id_kumpulan.is_empty() {
        return Ok(Default::default());
    }

    Ok(Pendaftaran::query()
        .filter(Pendaftaran::id.is_in(&id_kumpulan))
        .get()
        .await?
        .into_iter()
        .map(|p| {
            (
                p.id,
                PendaftaranRingkas {
                    id: p.id,
                    nomor_register: p.nomor_register.clone(),
                    tanggal_kujungan: p.tanggal_kujungan.clone(),
                },
            )
        })
        .collect())
}

/// Data formulir order baru: pendaftaran terbaru dengan pasiennya dan parameter aktif.
pub async fn formulir() -> laravel::Result<(Vec<PendaftaranLengkap>, Vec<LabParameter>)> {
    let terakhir: Vec<Pendaftaran> = Pendaftaran::query()
        .order_by(Pendaftaran::tanggal_kujungan.desc())
        .limit(50)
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
    let pilihan_pendaftaran = terakhir
        .into_iter()
        .map(|p| PendaftaranLengkap {
            id: p.id,
            nomor_register: p.nomor_register.clone(),
            tanggal_kujungan: p.tanggal_kujungan.clone(),
            pasien: p.pasien_id.and_then(|id| pasien.get(&id).cloned()),
        })
        .collect();
    let parameters = LabParameter::query()
        .filter(LabParameter::aktif.eq(true))
        .order_by(LabParameter::urutan)
        .get()
        .await?;

    Ok((pilihan_pendaftaran, parameters))
}

/// Prop `group_lab` formulir order laboratorium: paket parameter dari master group lab milik
/// modul `master`, dirinci dengan parameter pada tabel milik modul ini, bentuknya sama dengan
/// yang dibaca `terapkanGroupLab` halaman create lama (`{id, nama, items: [{id, urutan,
/// parameter: {id, kode, nama, satuan}}]}`). Dua kueri di sini berapa pun groupnya, di samping
/// dua kueri master.
pub async fn group_lab() -> laravel::Result<serde_json::Value> {
    let groups: Vec<Value> = crate::modules::master::daftar_group_lab()
        .await?
        .as_array()
        .cloned()
        .unwrap_or_default();
    let parameters = parameter_terkait(&groups).await?;

    Ok(groups
        .into_iter()
        .map(|g| group_dengan_parameter(g, &parameters))
        .collect())
}

/// Id parameter unik yang dirujuk seluruh group; terurut untuk kueri `is_in`.
async fn parameter_terkait(groups: &[Value]) -> laravel::Result<BTreeMap<i64, ParameterRingkas>> {
    let mut parameter_ids: Vec<i64> = groups
        .iter()
        .filter_map(|g| g.get("items").and_then(|i| i.as_array()))
        .flatten()
        .filter_map(|i| i.get("parameter_id").and_then(|p| p.as_i64()))
        .collect();
    parameter_ids.sort_unstable();
    parameter_ids.dedup();

    if parameter_ids.is_empty() {
        return Ok(Default::default());
    }
    Ok(LabParameter::query()
        .filter(LabParameter::id.is_in(&parameter_ids))
        .get()
        .await?
        .into_iter()
        .map(|p| (p.id, ringkas(&p)))
        .collect())
}

/// Sisipkan detail parameter ke tiap butir group dan buang `parameter_id` mentahnya.
fn group_dengan_parameter(mut group: Value, parameters: &BTreeMap<i64, ParameterRingkas>) -> Value {
    let items: Vec<Value> = group
        .get("items")
        .and_then(|i| i.as_array())
        .map(|daftar| daftar.iter().map(|i| butir_dengan_parameter(i, parameters)).collect())
        .unwrap_or_default();
    if let Some(obj) = group.as_object_mut() {
        obj.insert("items".to_owned(), Value::Array(items));
    }
    group
}

/// Satu butir group yang parameternya sudah diuraikan.
fn butir_dengan_parameter(butir: &Value, parameters: &BTreeMap<i64, ParameterRingkas>) -> Value {
    let parameter = butir
        .get("parameter_id")
        .and_then(|p| p.as_i64())
        .and_then(|id| parameters.get(&id))
        .map(|p| serde_json::to_value(p).unwrap_or(Value::Null))
        .unwrap_or(Value::Null);
    let mut isi = butir.clone();
    if let Some(obj) = isi.as_object_mut() {
        obj.insert("parameter".to_owned(), parameter);
        obj.remove("parameter_id");
    }
    isi
}

/// Pilihan pendaftaran pada formulir order, bersama pasiennya.
#[derive(Serialize)]
pub struct PendaftaranLengkap {
    pub id: i64,
    pub nomor_register: String,
    pub tanggal_kujungan: String,
    pub pasien: Option<PasienRingkas>,
}

/// Buat order beserta item pemeriksaannya, termasuk nomor order yang unik.
pub async fn buat(input: MasukanOrder, oleh: i64) -> laravel::Result<LabOrder> {
    let pendaftaran = Pendaftaran::find(input.pendaftaran_id)
        .await?
        .ok_or_else(|| ke_galat_framework(galat_aturan("Pendaftaran tidak ditemukan.")))?;
    if pendaftaran.pasien_id.is_none() {
        return Err(ke_galat_framework(galat_aturan(
            "Pendaftaran belum terhubung dengan pasien.",
        )));
    }
    let pasien = pasien_pada(&pendaftaran).await?;
    validasi_parameter(&input.items).await?;
    let dokter_id = dokter_pengguna(oleh).await?;
    let nomor = nomor_unik().await?;

    db::transaction(async move |_| {
        let order = create!(LabOrder {
            nomor,
            pendaftaran_id: pendaftaran.id,
            pasien_id: pasien.id,
            dokter_id,
            tanggal: laravel::now().timestamp(),
            cito: input.cito.unwrap_or(false),
            icd10: input.icd10.clone(),
            catatan: input.catatan.clone(),
            status: StatusOrderLab::Draf.value().to_owned(),
            dibuat_oleh: Some(oleh),
        })
        .await?;
        simpan_items(order.id, &input.items).await?;

        Ok(order)
    })
    .await
}

/// Nomor order unik: coba maksimal 10 kali sampai nomornya bebas tabrakan.
async fn nomor_unik() -> laravel::Result<String> {
    let tanggal = laravel::now().timestamp();
    for _ in 0..10 {
        let nomor = nomor_baru(tanggal).await?;
        let tabrakan = LabOrder::query()
            .filter(LabOrder::nomor.eq(nomor.as_str()))
            .exists()
            .await?;
        if !tabrakan {
            return Ok(nomor);
        }
    }

    Err(ke_galat_framework(galat_aturan(
        "Gagal membuat nomor order laboratorium yang unik.",
    )))
}

/// Simpan item pemeriksaan milik satu order beserta parameter_ids-nya.
async fn simpan_items(order_id: i64, items: &[ItemOrder]) -> laravel::Result<()> {
    for item in items {
        let parameter_ids = item.parameter_ids.clone().map(laravel::db::Json);
        create!(LabOrderItem {
            lab_order_id: order_id,
            nama: item.nama.clone(),
            bidang: item.bidang.clone(),
            sub_bidang: item.sub_bidang.clone(),
            parameter_ids,
            tarif: desimal(item.tarif),
            status: "menunggu".to_owned(),
        })
        .await?;
    }

    Ok(())
}

/// Pasien pada pendaftaran; galat bila tidak ditemukan sama seperti lama.
async fn pasien_pada(pendaftaran: &Pendaftaran) -> laravel::Result<Pasien> {
    let id = pendaftaran
        .pasien_id
        .ok_or_else(|| ke_galat_framework(galat_aturan("Pasien pada pendaftaran tidak ditemukan.")))?;

    Pasien::find(id)
        .await?
        .ok_or_else(|| ke_galat_framework(galat_aturan("Pasien pada pendaftaran tidak ditemukan.")))
}

/// Dokter yang akun penggunanya adalah `id`, bila ada.
async fn dokter_pengguna(id: i64) -> laravel::Result<Option<i64>> {
    Ok(crate::modules::sdm_payroll::Dokter::query()
        .filter(crate::modules::sdm_payroll::Dokter::user_id.eq(id))
        .first()
        .await?
        .map(|dokter| dokter.id))
}

/// Pastikan parameter yang diminta benar-benar ada dan aktif.
async fn validasi_parameter(items: &[ItemOrder]) -> laravel::Result<()> {
    let diminta: Vec<i64> = items
        .iter()
        .filter_map(|item| item.parameter_ids.as_ref())
        .flatten()
        .copied()
        .collect();
    if diminta.is_empty() {
        return Ok(());
    }

    let unik: std::collections::BTreeSet<i64> = diminta.iter().copied().collect();
    let tersedia = LabParameter::query()
        .filter(LabParameter::id.is_in(&diminta))
        .filter(LabParameter::aktif.eq(true))
        .count()
        .await?;
    if tersedia as usize != unik.len() {
        return Err(ke_galat_framework(galat_aturan(
            "Sebagian parameter tidak ditemukan atau sedang tidak aktif.",
        )));
    }

    Ok(())
}

/// Nomor order baru: `12` + kode ruang + `yymmdd` + urutan 4 digit harian yang dikunci.
async fn nomor_baru(tanggal: Timestamp) -> laravel::Result<String> {
    let hari = waktu::tanggal(tanggal).map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    let ymd = format!("{:02}{:02}{:02}", hari.year() % 100, hari.month(), hari.day());
    let urutan = nomor_urut(hari).await?;

    Ok(format!("12{ymd}{urutan:04}"))
}

/// Nomor urut harian; baris penghitung dikunci dalam transaksi agar dua permintaan bersamaan
/// tidak memperoleh nomor sama.
async fn nomor_urut(hari: Date) -> laravel::Result<i64> {
    let lama: Option<i64> = db::table("lab_order_counters")
        .filter(col("tanggal").eq(hari))
        .lock_for_update()
        .value("last_number")
        .await?;
    let berikutnya = lama.map_or(1, |n| n + 1);
    if lama.is_none() {
        db::table("lab_order_counters")
            .insert(values! { tanggal: hari, last_number: 1 })
            .await?;
    } else {
        db::table("lab_order_counters")
            .filter(col("tanggal").eq(hari))
            .update(values! { last_number: berikutnya })
            .await?;
    }

    Ok(berikutnya)
}

/// Alih status order sesuai alurnya; galatnya menjawab 422 dengan pesan yang sama seperti lama.
pub async fn ubah_status(order: LabOrder, tujuan: StatusOrderLab) -> laravel::Result<LabOrder> {
    let Some(sekarang) = StatusOrderLab::dari(&order.status) else {
        return Err(laravel::Error::msg("Status tidak dikenal."));
    };
    if !sekarang.boleh_ke(tujuan) {
        return Err(ke_galat_framework(galat_aturan(format!(
            "Status order tidak dapat diubah dari '{}' ke '{}'.",
            sekarang.label(),
            tujuan.label()
        ))));
    }
    if tujuan == StatusOrderLab::Selesai && !item_selesai(&order).await? {
        return Err(ke_galat_framework(galat_aturan(
            "Order tidak dapat diselesaikan karena masih ada pemeriksaan yang berjalan.",
        )));
    }

    let mut order = order;
    update!(order {
        status: tujuan.value().to_owned()
    })
    .await?;

    Ok(order)
}

/// Apakah seluruh item pada order sudah selesai.
async fn item_selesai(order: &LabOrder) -> laravel::Result<bool> {
    let items: Vec<LabOrderItem> = LabOrderItem::query()
        .filter(LabOrderItem::lab_order_id.eq(order.id))
        .get()
        .await?;

    Ok(!items.is_empty() && items.iter().all(|item| item.status == "selesai"))
}

// ---------------------------------------------------------------------------
// Hasil
// ---------------------------------------------------------------------------

/// Masukan penyimpanan hasil satu parameter.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanHasil {
    #[validate(required, exists(LabParameter::id))]
    pub lab_parameter_id: i64,
    #[validate(max_length(250))]
    pub nilai: Option<String>,
    #[validate(max_length(2000))]
    pub catatan: Option<String>,
}

/// Detail order beserta hasil dan parameter yang diminta per item.
#[derive(Serialize)]
pub struct BarisOrderDetail {
    pub id: i64,
    pub nomor: String,
    pub tanggal: String,
    pub status: String,
    pub cito: bool,
    pub icd10: Option<String>,
    pub catatan: Option<String>,
    pub dokter_id: Option<i64>,
    pub pasien: Option<PasienLengkap>,
    pub pendaftaran: Option<PendaftaranRingkas>,
    pub items: Vec<BarisItem>,
    /// Peta id item → parameter yang diminta item itu.
    pub parameter_diminta: BTreeMap<String, Vec<ParameterRingkas>>,
}

/// Pasien dengan data yang dipakai memilih rentang rujukan.
#[derive(Serialize, Clone)]
pub struct PasienLengkap {
    pub id: i64,
    pub nama: String,
    pub no_rm: String,
    pub tanggal_lahir: Option<String>,
    pub jenis_kelamin: Option<String>,
}

/// Satu item pemeriksaan pada detail order.
#[derive(Serialize)]
pub struct BarisItem {
    pub id: i64,
    pub lab_order_id: i64,
    pub nama: String,
    pub bidang: Option<String>,
    pub sub_bidang: Option<String>,
    pub parameter_ids: Vec<i64>,
    pub tarif: Option<f64>,
    pub status: String,
    pub hasil: Vec<BarisHasil>,
}

/// Satu hasil parameter pada detail order.
#[derive(Serialize)]
pub struct BarisHasil {
    pub id: i64,
    pub lab_order_item_id: i64,
    pub lab_parameter_id: i64,
    pub parameter: Option<ParameterRingkas>,
    pub nilai: Option<String>,
    pub nilai_numerik: Option<f64>,
    pub satuan: Option<String>,
    pub bendera: String,
    pub catatan: Option<String>,
    pub tanggal_hasil: Option<String>,
    pub status: String,
}

/// Ringkasan parameter pada prop halaman.
#[derive(Serialize, Clone)]
pub struct ParameterRingkas {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub satuan: Option<String>,
    pub numerik: bool,
}

fn ringkas(parameter: &LabParameter) -> ParameterRingkas {
    ParameterRingkas {
        id: parameter.id,
        kode: parameter.kode.clone(),
        nama: parameter.nama.clone(),
        satuan: parameter.satuan.clone(),
        numerik: parameter.numerik,
    }
}

/// Halaman detail order: order, item, hasil, parameter diminta, pasien, dan pendaftarannya.
pub async fn detail(order: LabOrder) -> laravel::Result<BarisOrderDetail> {
    let pasien: Option<Pasien> = Pasien::find(order.pasien_id).await?;
    let pendaftaran = pendaftaran_tunggal(order.pendaftaran_id).await?;
    let (items, hasils) = item_dan_hasil(order.id).await?;
    let (parameter_diminta, ringkas) = parameter_diminta(&items, &hasils).await?;

    let baris_items = baris_item_detail(&items, &hasils, &ringkas);

    Ok(BarisOrderDetail {
        id: order.id,
        nomor: order.nomor.clone(),
        tanggal: order.tanggal.to_string(),
        status: order.status.clone(),
        cito: order.cito,
        icd10: order.icd10.clone(),
        catatan: order.catatan.clone(),
        dokter_id: order.dokter_id,
        pasien: pasien.map(|p| PasienLengkap {
            id: p.id,
            nama: p.nama.clone(),
            no_rm: p.no_rm.clone(),
            tanggal_lahir: p.tanggal_lahir.map(|tanggal| tanggal.to_string()),
            jenis_kelamin: p.jenis_kelamin.clone(),
        }),
        pendaftaran,
        items: baris_items,
        parameter_diminta,
    })
}

/// Baris item beserta hasil masing-masing pada detail order.
fn baris_item_detail(
    items: &[LabOrderItem],
    hasils: &[LabHasil],
    ringkas: &BTreeMap<i64, ParameterRingkas>,
) -> Vec<BarisItem> {
    items
        .iter()
        .map(|item| BarisItem {
            id: item.id,
            lab_order_id: item.lab_order_id,
            nama: item.nama.clone(),
            bidang: item.bidang.clone(),
            sub_bidang: item.sub_bidang.clone(),
            parameter_ids: item
                .parameter_ids
                .as_ref()
                .map(|ids| ids.iter().copied().collect())
                .unwrap_or_default(),
            tarif: angka(&item.tarif),
            status: item.status.clone(),
            hasil: hasils
                .iter()
                .filter(|h| h.lab_order_item_id == item.id)
                .map(|h| BarisHasil {
                    id: h.id,
                    lab_order_item_id: h.lab_order_item_id,
                    lab_parameter_id: h.lab_parameter_id,
                    parameter: ringkas.get(&h.lab_parameter_id).cloned(),
                    nilai: h.nilai.clone(),
                    nilai_numerik: angka(&h.nilai_numerik),
                    satuan: h.satuan.clone(),
                    bendera: h.bendera.clone(),
                    catatan: h.catatan.clone(),
                    tanggal_hasil: h.tanggal_hasil.map(|saat| saat.to_string()),
                    status: h.status.clone(),
                })
                .collect(),
        })
        .collect()
}

/// Pendaftaran ringkas dari id-nya; `None` bila tidak ada.
async fn pendaftaran_tunggal(id: i64) -> laravel::Result<Option<PendaftaranRingkas>> {
    Ok(Pendaftaran::find(id).await?.map(|p| PendaftaranRingkas {
        id: p.id,
        nomor_register: p.nomor_register.clone(),
        tanggal_kujungan: p.tanggal_kujungan.clone(),
    }))
}

/// Item dan hasil laboratorium satu order, urut id.
async fn item_dan_hasil(order_id: i64) -> laravel::Result<(Vec<LabOrderItem>, Vec<LabHasil>)> {
    let items = LabOrderItem::query()
        .filter(LabOrderItem::lab_order_id.eq(order_id))
        .order_by(LabOrderItem::id)
        .get()
        .await?;
    let hasils = LabHasil::query()
        .filter(LabHasil::lab_order_id.eq(order_id))
        .order_by(LabHasil::id)
        .get()
        .await?;

    Ok((items, hasils))
}

/// Parameter yang diminta tiap item dan peta parameter yang dipakai; dua kueri berapa pun itemnya.
async fn parameter_diminta(
    items: &[LabOrderItem],
    hasils: &[LabHasil],
) -> laravel::Result<(BTreeMap<String, Vec<ParameterRingkas>>, BTreeMap<i64, ParameterRingkas>)> {
    let mut diminta: Vec<i64> = items
        .iter()
        .filter_map(|item| item.parameter_ids.as_ref())
        .flat_map(|ids| ids.iter().copied())
        .collect();
    diminta.extend(hasils.iter().map(|h| h.lab_parameter_id));
    diminta.sort_unstable();
    diminta.dedup();
    let ringkas: BTreeMap<i64, ParameterRingkas> = if diminta.is_empty() {
        Default::default()
    } else {
        LabParameter::query()
            .filter(LabParameter::id.is_in(&diminta))
            .get()
            .await?
            .into_iter()
            .map(|p| (p.id, ringkas(&p)))
            .collect()
    };

    let peta = items
        .iter()
        .map(|item| {
            let ids: Vec<ParameterRingkas> = item
                .parameter_ids
                .as_ref()
                .map(|ids| ids.iter().filter_map(|id| ringkas.get(id).cloned()).collect())
                .unwrap_or_default();
            (item.id.to_string(), ids)
        })
        .collect();

    Ok((peta, ringkas))
}

/// Simpan hasil untuk satu parameter pada satu item order; bendera dihitung server.
pub async fn simpan_hasil(
    item: &LabOrderItem,
    parameter: &LabParameter,
    input: &MasukanHasil,
    oleh: i64,
) -> Result<LabHasil, Galat> {
    let pasien = pasien_order(item).await?;
    gerbang_hasil(item, &pasien).await?;

    let usia = usia_pasien(&pasien).await?;
    let angka = if parameter.numerik {
        input.nilai.as_deref().and_then(ke_angka)
    } else {
        None
    };
    let bendera = match angka {
        Some(nilai) => {
            let rentang = rentang_untuk(parameter, usia, pasien.jenis_kelamin.as_deref()).await?;
            rentang.nilai(nilai)
        }
        None => BenderaNilai::Normal,
    };

    tulis_hasil(item, parameter, input, oleh, angka, bendera).await
}

/// Pasien yang terhubung ke order pemilik item; galat bila kaitannya hilang.
async fn pasien_order(item: &LabOrderItem) -> Result<Pasien, Galat> {
    let Some(order) = LabOrder::find(item.lab_order_id).await.map_err(dari_galat_framework)? else {
        return Err(Galat::baru(JenisGalat::TidakAda, "Order tidak ditemukan."));
    };
    let Some(pasien) = Pasien::find(order.pasien_id).await.map_err(dari_galat_framework)? else {
        return Err(galat_aturan("Order laboratorium tidak terhubung ke pasien."));
    };

    Ok(pasien)
}

/// Gerbang sebelum hasil ditulis: order minimal berstatus dikirim (spesimen sudah diambil).
async fn gerbang_hasil(item: &LabOrderItem, pasien: &Pasien) -> Result<(), Galat> {
    let Some(order) = LabOrder::find(item.lab_order_id).await.map_err(dari_galat_framework)? else {
        return Err(Galat::baru(JenisGalat::TidakAda, "Order tidak ditemukan."));
    };
    let status = StatusOrderLab::dari(&order.status).unwrap_or(StatusOrderLab::Draf);
    if !matches!(status, StatusOrderLab::Dikirim | StatusOrderLab::SedangDiproses) {
        return Err(galat_aturan(format!(
            "Order laboratorium #{} belum dikirim ke unit lab. Kirim order terlebih dahulu sebelum mengisi hasil.",
            order.id
        )));
    }
    let _ = pasien;

    Ok(())
}

/// Tulis (atau perbarui) hasil satu parameter; final yang sudah ada ditolak. Selama ada hasil
/// disimpan, item tidak lagi menunggu.
#[allow(clippy::too_many_arguments)]
async fn tulis_hasil(
    item: &LabOrderItem,
    parameter: &LabParameter,
    input: &MasukanHasil,
    oleh: i64,
    angka: Option<f64>,
    bendera: BenderaNilai,
) -> Result<LabHasil, Galat> {
    let lama: Option<LabHasil> = LabHasil::query()
        .filter(LabHasil::lab_order_id.eq(item.lab_order_id))
        .filter(LabHasil::lab_parameter_id.eq(parameter.id))
        .first()
        .await
        .map_err(dari_galat_framework)?;
    if let Some(hasil) = &lama
        && StatusHasilLab::dari(&hasil.status).is_some_and(StatusHasilLab::final_)
    {
        return Err(galat_aturan(format!(
            "Hasil laboratorium #{} sudah difinalkan dan tidak dapat diubah. Gunakan alur koreksi hasil bila nilai perlu diperbaiki.",
            hasil.id
        )));
    }

    let mut hasil = match lama {
        Some(hasil) => hasil,
        None => create!(LabHasil {
            lab_order_item_id: item.id,
            lab_order_id: item.lab_order_id,
            lab_parameter_id: parameter.id,
        })
        .await
        .map_err(dari_galat_framework)?,
    };
    update!(hasil {
        nilai: input.nilai.clone(),
        nilai_numerik: desimal(angka),
        satuan: parameter.satuan.clone(),
        bendera: bendera.value().to_owned(),
        catatan: input.catatan.clone(),
        tanggal_hasil: Some(laravel::now()),
        dimasukan_oleh: Some(oleh),
        status: StatusHasilLab::BelumFinal.value().to_owned(),
    })
    .await
    .map_err(dari_galat_framework)?;

    if item.status == "menunggu" {
        let mut item = item.clone();
        update!(item {
            status: "diambil".to_owned()
        })
        .await
        .map_err(dari_galat_framework)?;
    }

    Ok(hasil)
}

/// Usia pasien dalam bulan pada hari ini; galat bila tanggal lahirnya tidak tersedia.
async fn usia_pasien(pasien: &Pasien) -> Result<i32, Galat> {
    let Some(lahir) = pasien.tanggal_lahir else {
        return Err(galat_aturan(
            "Tanggal lahir pasien tidak tersedia untuk memilih rujukan.",
        ));
    };
    let hari = waktu::tanggal(laravel::now().timestamp())
        .map_err(|galat| Galat::baru(JenisGalat::Sistem, galat.to_string()))?;

    Ok(domain::usia_bulan(lahir, hari))
}

/// Rentang rujukan yang berlaku untuk usia dan jenis kelamin tertentu; hanya yang aktif dan
/// terverifikasi yang dipakai menilai hasil.
async fn rentang_untuk(
    parameter: &LabParameter,
    usia_bulan: i32,
    jenis_kelamin: Option<&str>,
) -> Result<Rentang, Galat> {
    let daftar: Vec<LabRentangRujukan> = LabRentangRujukan::query()
        .filter(LabRentangRujukan::lab_parameter_id.eq(parameter.id))
        .filter(LabRentangRujukan::aktif.eq(true))
        .get()
        .await
        .map_err(dari_galat_framework)?;
    // Hanya rentang terverifikasi yang dipakai menilai hasil, seperti lama.
    let terverifikasi: Vec<&LabRentangRujukan> = daftar.iter().filter(|r| r.terverifikasi).collect();
    let kandidat: Vec<domain::KandidatRentang> = terverifikasi
        .iter()
        .map(|r| domain::KandidatRentang {
            jenis_kelamin: r.jenis_kelamin.clone(),
            usia_min_bulan: r.usia_min_bulan,
            usia_max_bulan: r.usia_max_bulan,
        })
        .collect();
    let Some(i) = domain::pilih_rentang(&kandidat, usia_bulan, jenis_kelamin) else {
        let belum_telaah = daftar.iter().any(|r| !r.terverifikasi);
        return Err(galat_aturan(if belum_telaah {
            format!(
                "Rentang rujukan '{}' untuk usia {} bulan belum diverifikasi kepala laboratorium.",
                parameter.nama, usia_bulan
            )
        } else {
            format!(
                "Rentang rujukan untuk parameter '{}' pada usia {} bulan belum diatur.",
                parameter.nama, usia_bulan
            )
        }));
    };
    let terpilih = terverifikasi[i];

    Ok(Rentang {
        nilai_min: angka(&terpilih.nilai_min),
        nilai_max: angka(&terpilih.nilai_max),
        nilai_min_kritis: angka(&terpilih.nilai_min_kritis),
        nilai_max_kritis: angka(&terpilih.nilai_max_kritis),
    })
}

/// Konversi nominal masukan (f64) ke desimal kolom.
fn desimal(angka: Option<f64>) -> Option<Decimal> {
    angka.map(|v| Decimal::try_from(v).unwrap_or_default())
}

/// Baca nominal desimal kolom sebagai f64 untuk DTO dan domain.
fn angka(nilai: &Option<Decimal>) -> Option<f64> {
    nilai.as_ref().and_then(|v| v.to_f64())
}

/// Ubah teks hasil menjadi angka bila memungkinkan; "Negatif" dan "<0,01" menghasilkan None.
pub fn ke_angka(nilai: &str) -> Option<f64> {
    let bersih = nilai.trim().replace(' ', "").replace(',', ".");
    if bersih.is_empty()
        || !bersih
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | '+' | '-' | 'e' | 'E'))
    {
        return None;
    }

    bersih.parse::<f64>().ok()
}

/// Finalkan hasil: tandai sudah final, catat pemeriksanya, lalu majukan status itemnya.
pub async fn finalkan(hasil: LabHasil, diverifikasi_oleh: i64) -> Result<LabHasil, Galat> {
    if StatusHasilLab::dari(&hasil.status).is_some_and(StatusHasilLab::final_) {
        return Ok(hasil);
    }
    if hasil.nilai.is_none() {
        return Err(galat_aturan("Hasil tanpa nilai tidak dapat difinalkan."));
    }

    let mut hasil = hasil;
    update!(hasil {
        status: StatusHasilLab::SudahFinal.value().to_owned(),
        diverifikasi_oleh: Some(diverifikasi_oleh),
        tanggal_verifikasi: Some(laravel::now()),
    })
    .await
    .map_err(dari_galat_framework)?;
    mutakhirkan_status_item(&hasil).await?;

    Ok(hasil)
}

/// Sinkronkan status satu item order dengan capaian hasilnya: selesai bila seluruh parameter
/// diminta sudah final, diambil bila masih berjalan.
async fn mutakhirkan_status_item(hasil: &LabHasil) -> Result<(), Galat> {
    let Some(item) = LabOrderItem::find(hasil.lab_order_item_id)
        .await
        .map_err(dari_galat_framework)?
    else {
        return Ok(());
    };
    let diminta: Vec<i64> = item
        .parameter_ids
        .as_ref()
        .map(|ids| {
            let mut unik: Vec<i64> = ids.iter().copied().collect();
            unik.sort_unstable();
            unik.dedup();
            unik
        })
        .unwrap_or_default();
    if diminta.is_empty() {
        return Ok(());
    }

    let sudah: Vec<i64> = LabHasil::query()
        .filter(LabHasil::lab_order_item_id.eq(item.id))
        .filter(LabHasil::lab_parameter_id.is_in(&diminta))
        .filter(LabHasil::status.eq(StatusHasilLab::SudahFinal.value()))
        .pluck(LabHasil::lab_parameter_id)
        .await
        .map_err(dari_galat_framework)?;
    let unik: std::collections::BTreeSet<i64> = sudah.into_iter().collect();
    let status = if unik.len() >= diminta.len() {
        "selesai"
    } else {
        "diambil"
    };

    if item.status != status {
        let mut item = item;
        update!(item {
            status: status.to_owned()
        })
        .await
        .map_err(dari_galat_framework)?;
    }

    Ok(())
}
