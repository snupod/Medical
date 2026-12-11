//! Pembantu test modul `apotek`: seeder, akun, stok, dan resep contoh.

use app::modules::akses::User;
use app::modules::apotek::{DepoFarmasi, DepoStok, Resep, RestriksiHari, RestriksiVariabel, StokApotek};
use jiff::civil::Date;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

/// Akun pegawai berperan tertentu; perannya harus sudah terpasang oleh seeder peran.
pub async fn pengguna_peran(nama_peran: &str, email: &str) -> laravel::Result<User> {
    let id = app::testing::pegawai_dengan_peran(nama_peran, email).await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Bentuk awal setiap test proses apotek: seeder fasilitas dan peran, lalu akun admin.
pub async fn siapkan(email: &str) -> laravel::Result<User> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;
    pengguna_peran("Admin", email).await
}

/// Isi form resep satu item.
pub fn form_resep(pasien_id: i64, kode: &str, nama: &str, qty: f64) -> serde_json::Value {
    json!({
        "pasien_id": pasien_id.to_string(),
        "tanggal": "2026-12-09",
        "formularium": "3",
        "items[0][kode_barang]": kode,
        "items[0][nama_barang]": nama,
        "items[0][qty]": qty.to_string(),
        "items[0][asal_resep]": "P",
    })
}

/// Tulis satu resep draf lewat rute; kembalikan id-nya.
pub async fn buat_resep(app: &Application, pengguna: &User, pasien_id: i64) -> laravel::Result<i64> {
    app.post("/apotek/resep")
        .acting_as(pengguna)
        .form(form_resep(pasien_id, "OBT-01", "Obat Contoh", 2.0))
        .await
        .assert_redirect();
    Ok(Resep::query()
        .order_by(Resep::id.desc())
        .first()
        .await?
        .expect("resep ada")
        .id)
}

pub async fn buat_pasien(nama: &str, kelamin: &str, lahir: Date) -> laravel::Result<i64> {
    Ok(buat_pasien_dengan_no_rm(nama, kelamin, lahir).await?.0)
}

/// Satu batch stok apotek dengan tanggal kedaluwarsa terdekat lebih dulu.
pub async fn stok_batch(kode: &str, nama: &str, qty: f64, expired: Date) -> laravel::Result<i64> {
    Ok(create!(StokApotek {
        kode_obat: kode.to_owned(),
        nama_obat: nama.to_owned(),
        qty: laravel::numeric::Decimal::try_from(qty).unwrap_or_default(),
        satuan: "tablet".to_owned(),
        expired,
        user_input: "Pegawai Admin".to_owned(),
    })
    .await?
    .id)
}

/// Depo farmasi contoh beserta satu stoknya.
pub async fn depo(kode: &str) -> laravel::Result<i64> {
    let depo = create!(DepoFarmasi {
        ruang_id: None,
        kode: kode.to_owned(),
        nama: format!("Depo {kode}"),
        ruang: None,
        aktif: true,
    })
    .await?;
    create!(DepoStok {
        depo_id: depo.id,
        kode_barang: "BRG-01".to_owned(),
        nama_barang: "Barang Contoh".to_owned(),
        satuan: "pcs".to_owned(),
        qty: laravel::numeric::Decimal::from(10),
    })
    .await?;
    Ok(depo.id)
}

/// Satu pasien contoh beserta nomor rekam medisnya; idnya diambil dari database.
pub async fn buat_pasien_dengan_no_rm(nama: &str, kelamin: &str, lahir: Date) -> laravel::Result<(i64, String)> {
    let nomor: i64 = laravel::db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .unwrap_or(0);
    let no_rm = format!("{:06}", nomor + 1);
    let id = create!(app::modules::pasien::Pasien {
        uuid: format!("uuid-{nomor}-{nama}"),
        no_rm: no_rm.clone(),
        nama: nama.to_owned(),
        jenis_kelamin: Some(kelamin.to_owned()),
        tanggal_lahir: Some(lahir),
        kewarganegaraan: "wni".to_owned(),
    })
    .await?
    .id;
    Ok((id, no_rm))
}

/// Batas formularium minimum satu barang (obat murah wajib resep keras).
pub async fn restriksi_formularium(kode: &str, minimal: i32) -> laravel::Result<i64> {
    Ok(create!(RestriksiVariabel {
        kode_barang: kode.to_owned(),
        formularium: Some(minimal),
        diagnosis: None,
        dpjp: None,
        catatan: None,
    })
    .await?
    .id)
}

/// Hari pelayanan yang diizinkan satu barang.
pub async fn restriksi_hari(kode: &str, hari: i32) -> laravel::Result<i64> {
    Ok(create!(RestriksiHari {
        kode_barang: kode.to_owned(),
        hari,
        catatan: None,
    })
    .await?
    .id)
}

/// Satu batch stok klinik yang akan dipotong apotek; `expired` teks `YYYY-MM-DD`.
pub async fn stok_klinik(
    kode_obat_alkes: &str,
    expired: &str,
    qty: i64,
) -> laravel::Result<app::modules::gudang::StokObatKlinik> {
    create!(app::modules::gudang::StokObatKlinik {
        user_input: None,
        kode_obat_alkes: kode_obat_alkes.to_owned(),
        nama_obat_alkes: "Obat Klinik".to_owned(),
        nomor_seri: None,
        qty: qty.to_string(),
        tanggal_terima_obat: "2026-12-01".to_owned(),
        expired: Some(expired.to_owned()),
    })
    .await
}
