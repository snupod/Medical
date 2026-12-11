//! Pelayanan: tata pelayanan kunjungan — dasbor, SO perawat, SOAP dokter dan bidan, rujukan,
//! permintaan penunjang/surat, konfirmasi berkas, odontogram, visite, dan audit bundle
//! keselamatan pasien.
//!
//! Mesin status kunjungan ([`status`]) adalah API publik modul ini: pendaftaran dan modul lain
//! menaikkan tahap kunjungan lewat sini, bukan dengan menulis tabelnya langsung. Titik kait
//! ([`kait`]) menampung integrasi bridging BPJS dan data pendaftaran yang menyusul.

pub mod audit;
pub mod bedah;
pub mod cppt;
pub mod domain;
mod events;
mod handlers;
mod handlers_domain;
mod kait;
mod konfirmasi;
mod kunjungan;
mod lintas;
mod models;
pub mod obstetri;
mod pendengar;
pub mod penilaian;
mod penyedia;
mod permintaan;
pub mod rekonsiliasi;
mod riwayat;
mod rujukan;
mod so_perawat;
mod soap;
mod soap_bidan;
mod soap_dokter;
mod status;
pub mod surat;
pub mod triase;
mod visite;

pub use bedah::rl4_operasi;
pub use events::{AntrianPelayananDiperbarui, RujukanPelayananDikirim};
pub use handlers::routes;
pub use lintas::tandai_rincian_terbayar;
pub use models::{
    AuditBundle, AuditBundleHasil, AuditBundleItem, Cppt, Kelahiran, ObstetriPemeriksaan, Odontogram, Operasi,
    Pelayanan, Penilaian, Permintaan, PermintaanCetak, Persalinan, RekonsiliasiObat, Rujukan, RujukanDetail, SoPerawat,
    SoapBidan, SoapBidanDiet, SoapBidanIcd, SoapBidanObat, SoapBidanTindakan, SoapDokter, SoapDokterDiet,
    SoapDokterIcd, SoapDokterObat, SoapDokterTindakan, SoapKonfirmasi, SoapKonfirmasiFile, StatusKunjungan, Surat,
    Triase, Visite,
};
pub use obstetri::rl4_kelahiran;
pub use penyedia::{PenyediaTahap, PerekamTitik};
pub use status::ambil as status_kunjungan;
pub use status::*;
