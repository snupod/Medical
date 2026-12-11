//! Penunjang medis: laboratorium, radiologi, dan gizi.
//!
//! Order laboratorium menyimpan hasil per parameter dengan bendera yang dihitung server terhadap
//! rentang rujukan terverifikasi; radiologi menyimpan bacaan radiolog; gizi mencatat pesanan
//! makan pasien dan penimbangan balita posyandu.

pub mod domain;
mod gizi;
mod handlers;
mod lab;
mod models;
mod parameter;
mod radiologi;

pub use domain::{
    BenderaNilai, HARIS, KandidatRentang, KategoriGizi, PrioritasRadiologi, Rentang, StatusHasilLab, StatusOrderLab,
    StatusOrderRadiologi, kategori_gizi, nama_hari, pilih_rentang, prioritas_dari, usia_bulan,
};
pub use handlers::routes;
pub use lab::ke_angka;
pub use models::{
    GiziAcuan, GiziPenimbangan, LabHasil, LabOrder, LabOrderCounter, LabOrderItem, LabParameter, LabRentangRujukan,
    MenuMakan, PesanMakan, RadiologiHasil, RadiologiOrder, RadiologiOrderItem,
};
