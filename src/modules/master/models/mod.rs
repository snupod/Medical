//! Model modul `master`.

mod asuransi_poli;
mod data_umum;
mod kasir;
mod medis;
mod medis_kode;
mod wilayah;

pub use asuransi_poli::{Asuransi, Poli};
pub use data_umum::{Agama, Bahasa, Bangsa, Bank, Goldar, Kelamin, Pekerjaan, Pendidikan, Penjamin, Pernikahan, Suku};
pub use kasir::{GroupLab, GroupLabItem, KategoriTindakan, Tindakan};
pub use medis::{
    Alergi, GcsEye, GcsKesadaran, GcsMotorik, GcsVerbal, HttPemeriksaan, HttSubpemeriksaan, Icd9, Icd10, JenisDiet,
    Makanan, PenggunaanObat, RadiologiJenis, RadiologiPemeriksaan, Sarana,
};
pub use medis_kode::{Spesialis, Subspesialis};
pub use wilayah::{Desa, Kabupaten, Kecamatan, Provinsi};
