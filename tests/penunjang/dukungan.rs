//! Pembantu test modul `penunjang`: akun berperan, pasien, pendaftaran, parameter, dan order.

use app::modules::akses::User;
use app::modules::pasien::Pasien;
use app::modules::penunjang::{
    GiziAcuan, LabOrder, LabOrderItem, LabParameter, LabRentangRujukan, MenuMakan, RadiologiOrder, RadiologiOrderItem,
};
use jiff::civil::Date;
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;

/// Tanggal contoh untuk pendaftaran dan order.
pub const TANGGAL: &str = "2026-12-01";

/// Akun pegawai berperan tertentu; perannya harus sudah terpasang oleh seeder peran.
pub async fn pengguna_peran(nama_peran: &str, email: &str) -> laravel::Result<User> {
    let id = app::testing::pegawai_dengan_peran(nama_peran, email).await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Pasang seeder lalu buat akun dengan peran yang diminta: bentuk awal test penunjang.
pub async fn siapkan(peran: &str, email: &str) -> laravel::Result<User> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;
    pengguna_peran(peran, email).await
}

/// Pasien contoh: nama, nomor rekam medis, tanggal lahir, dan jenis kelaminnya (`L`/`P`).
pub async fn pasien(no_rm: &str, nama: &str, lahir: &str, jk: Option<&str>) -> laravel::Result<Pasien> {
    create!(Pasien {
        uuid: format!("pasien-{no_rm}"),
        no_rm: no_rm.to_owned(),
        nama: nama.to_owned(),
        jenis_kelamin: jk.map(str::to_owned),
        tanggal_lahir: lahir.parse::<Date>().ok(),
        kewarganegaraan: "WNI".to_owned(),
    })
    .await
}

/// Pendaftaran untuk pasien `no_rm`; barisnya mengikuti skema tabel milik modul pendaftaran.
pub async fn pendaftaran(no_rm: &str) -> laravel::Result<i64> {
    let pasien_id = match Pasien::query().filter(Pasien::no_rm.eq(no_rm)).first().await? {
        Some(pasien) => pasien.id,
        None => {
            create!(Pasien {
                uuid: format!("pendaftaran-{no_rm}"),
                no_rm: no_rm.to_owned(),
                nama: format!("Pasien {no_rm}"),
                kewarganegaraan: "WNI".to_owned(),
            })
            .await?
            .id
        }
    };
    let id: i64 = db::table("pendaftarans")
        .insert_get_id(
            values! {
                nomor_rm: no_rm,
                pasien_id: pasien_id,
                nomor_register: format!("REG-{no_rm}"),
                tanggal_kujungan: TANGGAL,
            },
            "id",
        )
        .await?;

    Ok(id)
}

/// Parameter laboratorium aktif.
pub async fn parameter(kode: &str, nama: &str, numerik: bool) -> laravel::Result<LabParameter> {
    create!(LabParameter {
        kode: kode.to_owned(),
        nama: nama.to_owned(),
        satuan: numerik.then(|| "mg/dL".to_owned()),
        numerik,
        aktif: true,
        urutan: 0,
    })
    .await
}

/// Rentang rujukan terverifikasi untuk `parameter`.
#[allow(clippy::too_many_arguments)]
pub async fn rentang(
    parameter: i64,
    jenis_kelamin: Option<&str>,
    usia_min: Option<i16>,
    usia_max: Option<i16>,
    min: Option<f64>,
    max: Option<f64>,
    min_kritis: Option<f64>,
    max_kritis: Option<f64>,
) -> laravel::Result<LabRentangRujukan> {
    create!(LabRentangRujukan {
        lab_parameter_id: parameter,
        jenis_kelamin: jenis_kelamin.map(str::to_owned),
        usia_min_bulan: usia_min,
        usia_max_bulan: usia_max,
        nilai_min: min.map(|v| laravel::numeric::Decimal::try_from(v).unwrap_or_default()),
        nilai_max: max.map(|v| laravel::numeric::Decimal::try_from(v).unwrap_or_default()),
        nilai_min_kritis: min_kritis.map(|v| laravel::numeric::Decimal::try_from(v).unwrap_or_default()),
        nilai_max_kritis: max_kritis.map(|v| laravel::numeric::Decimal::try_from(v).unwrap_or_default()),
        aktif: true,
        terverifikasi: true,
    })
    .await
}

/// Isi form order laboratorium untuk `pendaftaran_id` dengan satu item bernama `nama`.
pub fn form_lab_order(pendaftaran_id: i64, nama: &str, parameter_ids: &[i64]) -> serde_json::Value {
    serde_json::json!({
        "pendaftaran_id": pendaftaran_id.to_string(),
        "cito": "false",
        "items": [{
            "nama": nama,
            "bidang": "Kimia Klinik",
            "parameter_ids": parameter_ids,
        }],
    })
}

/// Item pertama order `id`.
pub async fn item_pertama(order: i64) -> laravel::Result<LabOrderItem> {
    LabOrderItem::query()
        .filter(LabOrderItem::lab_order_id.eq(order))
        .order_by(LabOrderItem::id)
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("item order tidak ada"))
}

/// Satu-satunya order laboratorium pada database test; dipakai setelah membuat order.
pub async fn order_lab_tunggal() -> laravel::Result<LabOrder> {
    LabOrder::query()
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("order laboratorium tidak ada"))
}

/// Isi form order radiologi untuk pasien dan pendaftaran; `hamil` wajib dipilih.
pub fn form_radiologi(pendaftaran_id: i64, pasien_id: i64, prioritas: &str, hamil: &str) -> serde_json::Value {
    serde_json::json!({
        "pendaftaran_id": pendaftaran_id.to_string(),
        "pasien_id": pasien_id.to_string(),
        "prioritas": prioritas,
        "tanggal": TANGGAL,
        "hamil": hamil,
        "items": [{ "nama_pemeriksaan": "Foto Thorax" }],
    })
}

/// Menu makan contoh untuk uji pesan gizi.
pub async fn menu(nama: &str, hari: &str) -> laravel::Result<i64> {
    Ok(create!(MenuMakan {
        nama: nama.to_owned(),
        hari: hari.to_owned(),
        jenis: "utama".to_owned(),
    })
    .await?
    .id)
}

/// Order radiologi draf dengan satu item pemeriksaan untuk `pasien`.
pub async fn order_radiologi(pasien_id: i64) -> laravel::Result<RadiologiOrder> {
    let order = create!(RadiologiOrder {
        episode_type: "pendaftaran".to_owned(),
        pasien_id: Some(pasien_id),
        prioritas: "darurat".to_owned(),
        tanggal: "2026-12-01T00:00:00Z".parse::<jiff::Timestamp>().expect("waktu"),
        status: "draf".to_owned(),
        hamil: Some(false),
    })
    .await?;

    create!(RadiologiOrderItem {
        radiologi_order_id: order.id,
        nama_pemeriksaan: "Foto Thorax".to_owned(),
    })
    .await?;

    Ok(order)
}

/// Acuan median gizi satu bulan; dipakai suite performa penunjang.
#[allow(dead_code)]
pub async fn acuan(bulan: i32, bb_l: f64, bb_p: f64, tb_l: f64, tb_p: f64) -> laravel::Result<GiziAcuan> {
    create!(GiziAcuan {
        bulan,
        bb_median_l: bb_l,
        bb_median_p: bb_p,
        tb_median_l: tb_l,
        tb_median_p: tb_p,
    })
    .await
}

/// Isi form penimbangan balita; dipakai suite performa penunjang.
#[allow(dead_code)]
pub fn form_timbang(pasien_id: i64, umur: &str, jk: &str, bb: &str) -> serde_json::Value {
    serde_json::json!({
        "pasien_id": pasien_id.to_string(),
        "tanggal": TANGGAL,
        "umur_bulan": umur,
        "jk": jk,
        "bb": bb,
    })
}

/// Order laboratorium berstatus dikirim beserta item pertamanya dan petugasnya; dipakai
/// suite performa penunjang.
#[allow(dead_code)]
pub async fn order_dikirim(_app: &Application, email: &str) -> laravel::Result<(LabOrder, LabOrderItem, User)> {
    let pengguna = siapkan("Perawat", email).await?;
    let no_rm = format!("RM-{}", pengguna.id);
    let pendaftaran_id = pendaftaran(&no_rm).await?;
    let pasien_id = Pasien::query()
        .filter(Pasien::no_rm.eq(&no_rm))
        .first()
        .await?
        .map(|pasien| pasien.id)
        .ok_or_else(|| laravel::Error::msg("pasien order_dikirim hilang"))?;
    let tanggal = "2026-12-01T00:00:00Z".parse::<jiff::Timestamp>().expect("waktu");
    let order = create!(LabOrder {
        nomor: format!("12{:012}", pengguna.id),
        pendaftaran_id,
        pasien_id,
        tanggal,
        status: "dikirim".to_owned(),
    })
    .await?;
    let item = create!(LabOrderItem {
        lab_order_id: order.id,
        nama: "Glukosa".to_owned(),
        status: "dikirim".to_owned(),
    })
    .await?;

    Ok((order, item, pengguna))
}
