//! Layanan khusus: ruang khusus, CSSD, bank darah, jenazah, ambulance, laundry, ICU/HD,
//! radioterapi, visum forensik, dan transplantasi.

mod handlers;
mod icu_hd;
mod layanan;
mod models;
mod radio;
mod transplantasi;

pub use handlers::routes;
pub use models::{
    Ambulance, AntrianTransplantasi, BankDarah, CssdPaket, HdJadwal, IcuPenilaian, Jenazah, Laundry, LayananKhusus,
    RadioterapiJadwal, VisumForensik,
};

/// Ringkasan satu ruang layanan khusus untuk pilihan halaman ICU/HD.
pub(super) fn baris_ruang(r: &LayananKhusus) -> serde_json::Value {
    serde_json::json!({
        "id": r.id, "jenis": r.jenis, "nama_ruang": r.nama_ruang,
        "kapasitas": r.kapasitas, "terisi": r.terisi,
    })
}

/// Nama ruang layanan khusus per id; dipakai daftar ICU dan HD.
pub(super) async fn ruang_layanan(id: &[i64]) -> laravel::Result<std::collections::BTreeMap<i64, serde_json::Value>> {
    if id.is_empty() {
        return Ok(Default::default());
    }
    Ok(LayananKhusus::query()
        .filter(LayananKhusus::id.is_in(id.to_vec()))
        .get()
        .await?
        .iter()
        .map(|r| (r.id, baris_ruang(r)))
        .collect())
}
