//! Data master medis yang dibaca modul lain: prop dropdown SOAP (ICD-10, ICD-9-CM, GCS,
//! alergi), halaman rujukan (sarana), dan formulir permintaan/order radiologi. Tabel-tabel
//! ini milik modul `master`; modul lain membacanya hanya lewat fungsi publik di sini.
//!
//! Kontraknya terkunci tanpa argumen pencarian: seluruh isi dikembalikan diurutkan
//! deterministik dengan batas 5000 baris, seperti dropdown halaman lama yang memuat semua.

use serde_json::{Value, json};

use super::models::{
    Alergi, GcsEye, GcsKesadaran, GcsMotorik, GcsVerbal, HttPemeriksaan, HttSubpemeriksaan, Icd9, Icd10, JenisDiet,
    Makanan, PenggunaanObat, RadiologiJenis, RadiologiPemeriksaan, Sarana,
};

/// Batas baris dropdown master, sama seperti muat penuh halaman lama yang dijaga tetap wajar.
const BATAS_DROPDOWN: u64 = 5000;

/// Daftar ICD-10 untuk dropdown SOAP dokter: `[{kode, nama, perlu_rujuk}]`, diurut kode.
pub async fn daftar_icd10() -> laravel::Result<Value> {
    let baris: Vec<Icd10> = Icd10::query().order_by(Icd10::kode).limit(BATAS_DROPDOWN).get().await?;
    let isi: Vec<Value> = baris
        .iter()
        .map(|b| json!({ "kode": b.kode, "nama": b.nama, "perlu_rujuk": b.perlu_rujuk }))
        .collect();

    serde_json::to_value(isi).map_err(|e| laravel::Error::msg(e.to_string()))
}

/// Daftar ICD-9-CM untuk dropdown tindakan SOAP: `[{kode, nama}]`, diurut kode.
pub async fn daftar_icd9cm() -> laravel::Result<Value> {
    let baris: Vec<Icd9> = Icd9::query().order_by(Icd9::kode).limit(BATAS_DROPDOWN).get().await?;
    let isi: Vec<Value> = baris
        .iter()
        .map(|b| json!({ "kode": b.kode, "nama": b.nama }))
        .collect();

    serde_json::to_value(isi).map_err(|e| laravel::Error::msg(e.to_string()))
}

/// Empat komponen GCS sekaligus untuk dropdown SOAP dan triase, bentuk prop halaman lama:
/// `{"gcs_eye": [...], "gcs_verbal": [...], "gcs_motorik": [...], "gcs_kesadaran": [...]}`,
/// tiap komponen `[{nama, skor}]` (kesadaran plus `kode`), semua diurut id.
pub async fn daftar_gcs() -> laravel::Result<Value> {
    let eye: Vec<GcsEye> = GcsEye::query().order_by(GcsEye::id).limit(BATAS_DROPDOWN).get().await?;
    let verbal: Vec<GcsVerbal> = GcsVerbal::query()
        .order_by(GcsVerbal::id)
        .limit(BATAS_DROPDOWN)
        .get()
        .await?;
    let motorik: Vec<GcsMotorik> = GcsMotorik::query()
        .order_by(GcsMotorik::id)
        .limit(BATAS_DROPDOWN)
        .get()
        .await?;
    let kesadaran: Vec<GcsKesadaran> = GcsKesadaran::query()
        .order_by(GcsKesadaran::id)
        .limit(BATAS_DROPDOWN)
        .get()
        .await?;

    let eye_isi: Vec<Value> = eye.iter().map(|b| json!({ "nama": b.nama, "skor": b.skor })).collect();
    let verbal_isi: Vec<Value> = verbal
        .iter()
        .map(|b| json!({ "nama": b.nama, "skor": b.skor }))
        .collect();
    let motorik_isi: Vec<Value> = motorik
        .iter()
        .map(|b| json!({ "nama": b.nama, "skor": b.skor }))
        .collect();
    let kesadaran_isi: Vec<Value> = kesadaran
        .iter()
        .map(|b| json!({ "nama": b.nama, "skor": b.skor, "kode": b.kode }))
        .collect();

    Ok(json!({
        "gcs_eye": eye_isi,
        "gcs_verbal": verbal_isi,
        "gcs_motorik": motorik_isi,
        "gcs_kesadaran": kesadaran_isi,
    }))
}

/// Daftar alergi untuk dropdown SO perawat dan SOAP: `[{kode, jenis_alergi, nama}]`, diurut nama.
pub async fn daftar_alergi() -> laravel::Result<Value> {
    let baris: Vec<Alergi> = Alergi::query()
        .order_by(Alergi::nama)
        .limit(BATAS_DROPDOWN)
        .get()
        .await?;
    let isi: Vec<Value> = baris
        .iter()
        .map(|b| {
            json!({
                "kode": b.kode,
                "jenis_alergi": b.jenis_alergi,
                "nama": b.nama,
            })
        })
        .collect();

    serde_json::to_value(isi).map_err(|e| laravel::Error::msg(e.to_string()))
}

/// Daftar sarana rujukan untuk halaman rujukan: `[{kode, nama}]`, diurut nama.
pub async fn daftar_sarana() -> laravel::Result<Value> {
    let baris: Vec<Sarana> = Sarana::query()
        .order_by(Sarana::nama)
        .limit(BATAS_DROPDOWN)
        .get()
        .await?;
    let isi: Vec<Value> = baris
        .iter()
        .map(|b| json!({ "kode": b.kode, "nama": b.nama }))
        .collect();

    serde_json::to_value(isi).map_err(|e| laravel::Error::msg(e.to_string()))
}

/// Daftar jenis radiologi untuk dropdown order: `[{id, nama}]`, diurut nama.
pub async fn daftar_radiologi_jenis() -> laravel::Result<Value> {
    let baris: Vec<RadiologiJenis> = RadiologiJenis::query()
        .order_by(RadiologiJenis::nama)
        .limit(BATAS_DROPDOWN)
        .get()
        .await?;
    let isi: Vec<Value> = baris.iter().map(|b| json!({ "id": b.id, "nama": b.nama })).collect();

    serde_json::to_value(isi).map_err(|e| laravel::Error::msg(e.to_string()))
}

/// Daftar pemeriksaan radiologi untuk dropdown permintaan dan order:
/// `[{id, nama, id_jenis}]`, diurut nama.
pub async fn daftar_radiologi_pemeriksaan() -> laravel::Result<Value> {
    let baris: Vec<RadiologiPemeriksaan> = RadiologiPemeriksaan::query()
        .order_by(RadiologiPemeriksaan::nama)
        .limit(BATAS_DROPDOWN)
        .get()
        .await?;
    let isi: Vec<Value> = baris
        .iter()
        .map(|b| json!({ "id": b.id, "nama": b.nama, "id_jenis": b.id_jenis }))
        .collect();

    serde_json::to_value(isi).map_err(|e| laravel::Error::msg(e.to_string()))
}

/// Daftar jenis diet untuk dropdown diet SOAP: `[{id, nama}]`, diurut nama.
pub async fn daftar_jenis_diet() -> laravel::Result<Value> {
    let baris: Vec<JenisDiet> = JenisDiet::query()
        .order_by(JenisDiet::nama)
        .limit(BATAS_DROPDOWN)
        .get()
        .await?;
    let isi: Vec<Value> = baris.iter().map(|b| json!({ "id": b.id, "nama": b.nama })).collect();

    serde_json::to_value(isi).map_err(|e| laravel::Error::msg(e.to_string()))
}

/// Daftar makanan untuk dropdown anjuran dan pantangan diet: `[{id, nama}]`, diurut nama.
pub async fn daftar_makanan() -> laravel::Result<Value> {
    let baris: Vec<Makanan> = Makanan::query()
        .order_by(Makanan::nama)
        .limit(BATAS_DROPDOWN)
        .get()
        .await?;
    let isi: Vec<Value> = baris.iter().map(|b| json!({ "id": b.id, "nama": b.nama })).collect();

    serde_json::to_value(isi).map_err(|e| laravel::Error::msg(e.to_string()))
}

/// Daftar penggunaan obat untuk dropdown resep: `[{id, nama}]`, diurut nama.
pub async fn daftar_penggunaan_obat() -> laravel::Result<Value> {
    let baris: Vec<PenggunaanObat> = PenggunaanObat::query()
        .order_by(PenggunaanObat::nama)
        .limit(BATAS_DROPDOWN)
        .get()
        .await?;
    let isi: Vec<Value> = baris.iter().map(|b| json!({ "id": b.id, "nama": b.nama })).collect();

    serde_json::to_value(isi).map_err(|e| laravel::Error::msg(e.to_string()))
}

/// Daftar HTT pemeriksaan beserta subpemeriksaannya untuk dropdown pemeriksaan SOAP, bentuk
/// prop lama: `[{id, nama_pemeriksaan, htt_subpemeriksaans: [{id, nama}]}]`; induk diurut id,
/// anaknya diurut nama, dua kueri saja tanpa N+1.
pub async fn daftar_htt_pemeriksaan() -> laravel::Result<Value> {
    let pemeriksaans: Vec<HttPemeriksaan> = HttPemeriksaan::query()
        .order_by(HttPemeriksaan::id)
        .limit(BATAS_DROPDOWN)
        .get()
        .await?;
    let subs: Vec<HttSubpemeriksaan> = HttSubpemeriksaan::query()
        .order_by(HttSubpemeriksaan::nama)
        .limit(BATAS_DROPDOWN)
        .get()
        .await?;

    let mut per_induk: std::collections::BTreeMap<i64, Vec<Value>> = Default::default();
    for sub in &subs {
        per_induk
            .entry(sub.htt_pemeriksaan_id)
            .or_default()
            .push(json!({ "id": sub.id, "nama": sub.nama }));
    }

    let isi: Vec<Value> = pemeriksaans
        .iter()
        .map(|p| {
            json!({
                "id": p.id,
                "nama_pemeriksaan": p.nama_pemeriksaan,
                "htt_subpemeriksaans": per_induk.remove(&p.id).unwrap_or_default(),
            })
        })
        .collect();

    serde_json::to_value(isi).map_err(|e| laravel::Error::msg(e.to_string()))
}
