//! Master: data induk aplikasi — data umum, data medis, dan tarifikasinya.
//!
//! Tabel milik modul ini hanya diubah lewat API publiknya; modul lain membaca lewat sini.

mod asuransi;
mod data_umum;
mod domain;
pub mod medis;
mod medis_crud;
mod medis_kasir;
mod models;
mod poli;
pub mod wilayah;

use laravel::routing::Router;

/// Seluruh rute modul ini.
pub fn routes(route: &mut Router) {
    data_umum::routes(route);
    asuransi::routes(route);
    poli::routes(route);
    medis_crud::routes(route);
}

pub use medis_kasir::{daftar_group_lab, daftar_kategori_tindakan, daftar_tindakan, tindakan_tambahan};
pub use models::{
    Agama, Asuransi, Bahasa, Bangsa, Bank, Desa, Goldar, GroupLab, GroupLabItem, Icd10, Kabupaten, KategoriTindakan,
    Kecamatan, Kelamin, Pekerjaan, Pendidikan, Penjamin, Pernikahan, Poli, Provinsi, Spesialis, Subspesialis, Suku,
    Tindakan,
};
