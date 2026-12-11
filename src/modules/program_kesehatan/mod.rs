//! Program kesehatan: KIA, KB, imunisasi, kesling, surveilans STP, SPM, dan PIS-PK.

mod handlers;
mod imunisasi;
mod kesling;
mod kia_kb;
mod models;
mod pispk;
mod spm;
mod surveilans;

pub use handlers::routes;
pub use models::{
    ImunisasiJadwal, ImunisasiRiwayat, KbPeserta, KeslingPemeriksaan, KiaKunjungan, KiaRegister, PisPkIndikator,
    PisPkKeluarga, SpmCapaian, StpLaporan, StpPenyakit,
};

/// Jumlah kunjungan register KIA per id; satu kueri.
pub(super) async fn hitungan_kunjungan(id: &[i64]) -> laravel::Result<std::collections::BTreeMap<i64, i64>> {
    if id.is_empty() {
        return Ok(Default::default());
    }
    let register_id: Vec<i64> = KiaKunjungan::query()
        .filter(KiaKunjungan::register_id.is_in(id.to_vec()))
        .get()
        .await?
        .iter()
        .map(|k| k.register_id)
        .collect();
    let mut hasil = std::collections::BTreeMap::new();
    for id in register_id {
        *hasil.entry(id).or_default() += 1;
    }
    Ok(hasil)
}

/// Jadwal vaksin per id; dipakai riwayat imunisasi.
pub(super) async fn jadwal_vaksin(id: &[i64]) -> laravel::Result<std::collections::BTreeMap<i64, serde_json::Value>> {
    if id.is_empty() {
        return Ok(Default::default());
    }
    Ok(ImunisasiJadwal::query()
        .filter(ImunisasiJadwal::id.is_in(id.to_vec()))
        .get()
        .await?
        .iter()
        .map(|j| {
            (
                j.id,
                serde_json::json!({ "id": j.id, "vaksin": j.vaksin, "dosis_ke": j.dosis_ke, "usia_bulan_min": j.usia_bulan_min }),
            )
        })
        .collect())
}
