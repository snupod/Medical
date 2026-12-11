mod external_database;
mod fasilitas;
mod modul;
mod nomor_dokumen;
mod set_bpjs;
mod set_sehat;
mod web_setting;

pub use external_database::ExternalDatabase;
pub use fasilitas::{JenisFasilitas, SettingFasilitas};
pub use modul::{Modul, ModulKlinik};
pub use nomor_dokumen::NomorDokumen;
pub use set_bpjs::SetBpjs;
pub use set_sehat::SetSehat;
pub use web_setting::WebSetting;
