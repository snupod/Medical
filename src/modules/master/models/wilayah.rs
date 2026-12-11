//! Empat tabel wilayah Indonesia (`indonesia_*`), dibawa dari paket Laravolt aplikasi lama.

use laravel::model::model;
use laravel::time::Timestamp;

/// Provinsi.
#[model(table = "indonesia_provinces")]
pub struct Provinsi {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub meta: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Kabupaten/kota.
#[model(table = "indonesia_cities")]
pub struct Kabupaten {
    pub id: i64,
    pub code: String,
    pub province_code: String,
    pub name: String,
    pub meta: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Kecamatan; induknya disebut `city_code` seperti pada tabel aslinya.
#[model(table = "indonesia_districts")]
pub struct Kecamatan {
    pub id: i64,
    pub code: String,
    pub city_code: String,
    pub name: String,
    pub meta: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Desa/kelurahan.
#[model(table = "indonesia_villages")]
pub struct Desa {
    pub id: i64,
    pub code: String,
    pub district_code: String,
    pub name: String,
    pub meta: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
