//! Pendaftaran: kunjungan poliklinik, nomor antrian terkunci, monitor antrean, anjungan
//! mandiri, dan finalisasi kunjungan.
//!
//! Tahapan perawat, dokter, dan bidan atas satu kunjungan disediakan modul `pelayanan`
//! lewat kontrak [`PenyediaStatusKunjungan`]; perubahan kunjungan disampaikan lewat event
//! [`PendaftaranTercatat`] dan seterusnya, bukan menulis tabel tahapan secara langsung.

mod actions;
mod anjungan;
pub mod domain;
mod events;
mod finalisasi;
mod handlers;
pub mod kontrak;
mod models;
mod monitor;
mod online;
mod realtime;

pub use events::{PendaftaranDibatalkan, PendaftaranDipanggil, PendaftaranHadir, PendaftaranTercatat};
pub use handlers::routes;
pub use kontrak::{GerbangKunjungan, KonteksKunjungan, PenyediaStatusKunjungan, StatusKunjungan};
pub use models::{
    AnjunganAksi, AnjunganSettingan, AntrianPasien, Loket, LoketAssignment, MonitorLoket, MonitorLoketPoli,
    Pendaftaran, PendaftaranStatus,
};
