//! Jejak bridging: setiap panggilan ke layanan luar wajib tercatat pada tabel milik modul ini;
//! kegagalan pencatatan tidak boleh menggagalkan transport.

use laravel::model::create;
use laravel::pagination::Paginator;
use serde_json::Value;

use crate::kernel::pelaku::Pelaku;

use super::domain::batasi_jejak;

pub use super::models::BridgingLog;

/// Daftar jejak terbaru, disaring sistem bila diminta.
pub async fn daftar(sistem: Option<&str>) -> laravel::Result<Paginator<BridgingLog>> {
    let mut kueri = BridgingLog::query().order_by(BridgingLog::id.desc());
    if let Some(sistem) = sistem.map(str::trim).filter(|s| !s.is_empty()) {
        kueri = kueri.filter(BridgingLog::sistem.eq(sistem));
    }

    kueri.paginate(25).await
}

/// Batas isi satu kolom jejak, mengikuti aplikasi lama.
pub const BATIS: usize = 65_535;

/// Catat satu panggilan bridging; pemanggil tidak boleh gagal karena jejaknya.
/// Bentuk kolom tabelnya tetap; dipecah memaksa perubahan di semua pemanggil jejak.
#[allow(clippy::too_many_arguments)]
pub async fn catat(
    pelaku: Option<&Pelaku>,
    sistem: &str,
    endpoint: &str,
    metode: &str,
    headers: Option<Value>,
    request: Option<Value>,
    respons: Option<Value>,
    kode_http: Option<u32>,
    durasi_ms: Option<u64>,
) {
    let baris = create!(BridgingLog {
        sistem: sistem.chars().take(20).collect::<String>(),
        endpoint: Some(endpoint.chars().take(191).collect::<String>()),
        metode: metode.chars().take(10).collect::<String>(),
        headers: batasi_jejak(headers, BATIS),
        request: batasi_jejak(request, BATIS),
        response: batasi_jejak(respons, BATIS),
        kode_http,
        durasi_ms,
        ip_asal: None,
        user_input: pelaku.map(|p| p.nama.clone()),
    })
    .await;

    if let Err(galat) = baris {
        laravel::report(laravel::Error::msg(format!(
            "Gagal mencatat jejak bridging {sistem}: {galat}"
        )));
    }
}
