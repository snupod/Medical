//! Logika pemeriksaan kesehatan aplikasi: koneksi database, cache Redis, panjang antrean job,
//! dan jejak bridging yang gagal. Ditulis sebagai fungsi aksi tanpa konsol agar test bisa
//! memanggilnya langsung; command [`super::pemantauan`] hanya membungkusnya.
//!
//! Hasil tiap komponen ikut ditulis pada `bridging_kesehatans` (satu baris per komponen,
//! pola pemantau kesehatan lama `PemantauKesehatan`): dasbor membaca status terakhirnya,
//! perintah ini tetap mencetak ringkasannya.

use laravel::db;
use laravel::model::create;

use crate::adaptor::waktu::sekarang;
use crate::modules::bridging::{BridgingLog, KesehatanBridging};

/// Banyaknya jejak gagal yang ditampilkan (terbaru dahulu), bawaan command dan pembatas aksi.
pub const BATIS_JEJAK: u64 = 10;

/// Kunci cache untuk uji tulis-baca satu putaran.
const KUNCI_CACHE: &str = "pemantauan:kesehatan";

/// Satu jejak bridging gagal pada ringkasan.
#[derive(Clone, Debug)]
pub struct BarisJejak {
    pub sistem: String,
    pub endpoint: Option<String>,
    pub kode_http: Option<u32>,
    pub waktu: Option<String>,
}

/// Hasil satu kali pemeriksaan kesehatan.
#[derive(Clone, Debug)]
pub struct Laporan {
    /// Database menjawab `SELECT 1`.
    pub database_ok: bool,
    /// Cache menelan nilai uji lalu mengembalikannya utuh.
    pub cache_ok: bool,
    /// Job siap jalan pada antrean bawaan; `None` bila driver tidak mendukung pencacahan.
    pub antrean_pending: Option<u64>,
    /// Penjelasan bila antrean tidak bisa dibaca.
    pub antrean_pesan: String,
    /// Jejak bridging gagal (transport 0, tanpa kode, atau HTTP 4xx/5xx), terbaru dahulu.
    pub jejak_gagal: Vec<BarisJejak>,
}

impl Laporan {
    /// Seluruh pemeriksaan infrastruktur sehat; jejak gagal tidak ikut menurunkan nilai ini —
    /// ia bahan tinjauan, bukan gangguan.
    pub fn sehat(&self) -> bool {
        self.database_ok && self.cache_ok && self.antrean_pesan.is_empty()
    }
}

/// Periksa keadaan aplikasi sekarang dan simpan hasilnya satu baris per komponen pada
/// `bridging_kesehatans`. Pemeriksaan antrean yang gagal dibaca (driver tanpa dukungan,
/// Redis mati) dilaporkan pada `antrean_pesan`, bukan menjadikan aksi gagal.
pub async fn periksa() -> laravel::Result<Laporan> {
    let database_ok = komponen_database().await;
    let cache_ok = komponen_cache().await;
    let (antrean_pending, antrean_pesan) = komponen_antrean().await;
    let jejak_gagal = komponen_jejak().await?;

    Ok(Laporan {
        database_ok,
        cache_ok,
        antrean_pending,
        antrean_pesan,
        jejak_gagal,
    })
}

/// Ukur dan catat komponen database; benar bila SELECT 1 dijawab.
async fn komponen_database() -> bool {
    let mulai = std::time::Instant::now();
    let database_ok = database_hidup().await;
    catat(
        "database",
        (
            database_ok,
            "SELECT 1 dijawab.".to_owned(),
            "Database tidak menjawab SELECT 1.".to_owned(),
        ),
        mulai.elapsed(),
    )
    .await;
    database_ok
}

/// Ukur dan catat komponen cache; benar bila tulis-baca utuh.
async fn komponen_cache() -> bool {
    let mulai = std::time::Instant::now();
    let cache_ok = cache_hidup().await;
    catat(
        "cache",
        (
            cache_ok,
            "Tulis-baca cache utuh.".to_owned(),
            "Cache gagal tulis-baca.".to_owned(),
        ),
        mulai.elapsed(),
    )
    .await;
    cache_ok
}

/// Ukur dan catat komponen antrean; kembalikan jumlah job menunggu dan pesannya.
async fn komponen_antrean() -> (Option<u64>, String) {
    let mulai = std::time::Instant::now();
    let (antrean_pending, antrean_pesan) = panjang_antrean().await;
    let antrean_ok = antrean_pending.is_some() && antrean_pesan.is_empty();
    catat(
        "antrean",
        (
            antrean_ok,
            match antrean_pending {
                Some(pending) => format!("{pending} job menunggu."),
                None => String::new(),
            },
            antrean_pesan.clone(),
        ),
        mulai.elapsed(),
    )
    .await;
    (antrean_pending, antrean_pesan)
}

/// Ukur dan catat komponen jejak bridging; kembalikan daftar jejak yang gagal.
async fn komponen_jejak() -> laravel::Result<Vec<BarisJejak>> {
    let mulai = std::time::Instant::now();
    let jejak_gagal = jejak_gagal(BATIS_JEJAK).await?;
    catat(
        "jejak-bridging",
        (
            jejak_gagal.is_empty(),
            "Tidak ada kegagalan bridging terakhir.".to_owned(),
            format!(
                "{} jejak gagal terakhir; periksa tabel bridging_logs.",
                jejak_gagal.len()
            ),
        ),
        mulai.elapsed(),
    )
    .await;
    Ok(jejak_gagal)
}

/// Catat satu hasil komponen pada `bridging_kesehatans`, pola pemantau lama: status
/// `terhubung` untuk yang sehat dan `terputus` untuk yang tidak; kegagalan pencatatan tidak
/// menggagalkan pemeriksaan (pola jejak bridging).
async fn catat(sistem: &str, hasil: (bool, String, String), latensi: std::time::Duration) {
    let (sehat, pesan_sehat, pesan_gagal) = hasil;
    let baris = create!(KesehatanBridging {
        sistem: sistem.to_owned(),
        endpoint: None,
        status: (if sehat { "terhubung" } else { "terputus" }).to_owned(),
        kode_http: None,
        latency_ms: Some(latensi.as_millis() as u32),
        pesan: Some(
            if sehat { pesan_sehat } else { pesan_gagal }
                .chars()
                .take(255)
                .collect::<String>()
        ),
        diperiksa_pada: Some(sekarang()),
    })
    .await;

    if let Err(galat) = baris {
        laravel::report(laravel::Error::msg(format!(
            "Gagal mencatat kesehatan {sistem}: {galat}"
        )));
    }
}

/// Database menjawab satu kueri paling ringan.
async fn database_hidup() -> bool {
    db::query!("SELECT 1").scalar::<i64>().await.is_ok()
}

/// Cache menelan satu nilai uji lalu mengembalikannya utuh.
async fn cache_hidup() -> bool {
    use jiff::ToSpan;
    use laravel::cache;

    let isi = "hidup";
    if cache::put(KUNCI_CACHE, isi, 10.seconds()).await.is_err() {
        return false;
    }
    matches!(cache::get::<String>(KUNCI_CACHE).await, Ok(Some(nilai)) if nilai == isi)
}

/// Banyaknya job siap jalan pada antrean bawaan koneksi bawaan.
async fn panjang_antrean() -> (Option<u64>, String) {
    let manajer = laravel::queue::manager();
    let koneksi = manajer.default_connection().to_owned();
    match manajer.sizes(&koneksi, "default").await {
        Ok(Some(sizes)) => (Some(sizes.pending), String::new()),
        Ok(None) => (
            None,
            format!("Koneksi antrean `{koneksi}` tidak melaporkan panjang antrean."),
        ),
        Err(galat) => (None, format!("Antrean `{koneksi}` tidak bisa dibaca: {galat}")),
    }
}

/// Jejak bridging gagal terbaru: tanpa kode (transport), kode 0, atau HTTP 4xx/5xx.
async fn jejak_gagal(batis: u64) -> laravel::Result<Vec<BarisJejak>> {
    let gagal = BridgingLog::query()
        .filter(BridgingLog::kode_http.is_null() | BridgingLog::kode_http.eq(0) | BridgingLog::kode_http.ge(400))
        .order_by(BridgingLog::id.desc())
        .limit(batis)
        .get()
        .await?;

    Ok(gagal
        .into_iter()
        .map(|log| BarisJejak {
            sistem: log.sistem,
            endpoint: log.endpoint,
            kode_http: log.kode_http,
            waktu: log.created_at.map(|t| t.to_string()),
        })
        .collect())
}
