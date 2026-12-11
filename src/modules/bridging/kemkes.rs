//! Aksi antrean laporan Kemenkes: daftar, susun periode, dan kirim
//! (perilaku `PemantauSatuSehat_Controller` + `TransportKemkes` aplikasi lama).

use jiff::civil::Date;
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use serde::Serialize;
use std::str::FromStr;

use crate::adaptor::waktu::sekarang;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::pelaku::Pelaku;

use super::models::KemkesLaporanAntrean;

/// Sistem pelaporan Kemenkes yang diakui.
pub const SISTEM: &[&str] = &["sirs", "siranap", "sitb", "sisrute", "rsonline"];

/// Baris antrean laporan pada prop halaman.
#[derive(Serialize)]
pub struct BarisAntrean {
    pub id: i64,
    pub sistem: String,
    pub jenis: String,
    pub periode_awal: String,
    pub periode_akhir: Option<String>,
    pub status_request: String,
    pub kode_http: Option<u32>,
    pub percobaan: u32,
    pub kirim_pada: Option<String>,
}

/// Masukan penyusunan antrean laporan.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanSusun {
    #[validate(required)]
    pub sistem: String,
    #[validate(required, max_length(60))]
    pub jenis: String,
    #[validate(required)]
    pub periode_awal: Date,
    pub periode_akhir: Option<Date>,
    pub payload: Option<serde_json::Value>,
}

/// Halaman daftar antrean laporan Kemenkes terbaru.
pub async fn halaman() -> laravel::Result<Paginator<BarisAntrean>> {
    let daftar = KemkesLaporanAntrean::query()
        .order_by(KemkesLaporanAntrean::id.desc())
        .paginate(25)
        .await?;

    Ok(daftar.map(|a| BarisAntrean {
        id: a.id,
        sistem: a.sistem.clone(),
        jenis: a.jenis.clone(),
        periode_awal: a.periode_awal.to_string(),
        periode_akhir: a.periode_akhir.map(|d| d.to_string()),
        status_request: a.status_request.clone(),
        kode_http: a.kode_http,
        percobaan: a.percobaan,
        kirim_pada: a.kirim_pada.map(|t| t.to_string()),
    }))
}

/// Antrikan satu laporan periode; idempoten atas sistem + jenis + periode.
pub async fn susun(oleh: Option<i64>, input: MasukanSusun) -> Result<KemkesLaporanAntrean, Galat> {
    if !SISTEM.contains(&input.sistem.as_str()) {
        return Err(galat_aturan("Sistem pelaporan Kemenkes tidak dikenal."));
    }

    if let Some(mut lama) = KemkesLaporanAntrean::query()
        .filter(KemkesLaporanAntrean::sistem.eq(&input.sistem))
        .filter(KemkesLaporanAntrean::jenis.eq(&input.jenis))
        .filter(KemkesLaporanAntrean::periode_awal.eq(input.periode_awal))
        .filter(KemkesLaporanAntrean::periode_akhir.eq(input.periode_akhir))
        .first()
        .await
        .map_err(galat_sistem)?
    {
        lama.update()
            .payload(input.payload.clone())
            .buat_oleh(oleh)
            .status_request("menunggu".to_owned())
            .await
            .map_err(galat_sistem)?;
        lama.payload = input.payload.clone();
        return Ok(lama);
    }

    create!(KemkesLaporanAntrean {
        sistem: input.sistem.clone(),
        jenis: input.jenis.clone(),
        periode_awal: input.periode_awal,
        periode_akhir: input.periode_akhir,
        status_request: "menunggu".to_owned(),
        payload: input.payload.clone(),
        respons: None,
        kode_http: None,
        kirim_pada: None,
        percobaan: 0,
        buat_oleh: oleh,
    })
    .await
    .map_err(galat_sistem)
}

/// Kirim satu antrean; tanpa konfigurasi `KEMKES_SIRS_URL` jawab `menunggu`, jawaban 2xx
/// menjadi `terkirim`, selain itu `gagal_permanen`.
pub async fn kirim(pelaku: Option<&Pelaku>, antrean: KemkesLaporanAntrean) -> Result<KemkesLaporanAntrean, Galat> {
    let mut antrean = antrean;
    update!(antrean {
        status_request: "menunggu".to_owned()
    })
    .await
    .map_err(galat_sistem)?;

    let url = std::env::var("KEMKES_SIRS_URL").unwrap_or_default();
    if url.trim().is_empty() {
        update!(antrean {
            status_request: "menunggu".to_owned(),
            respons: Some(serde_json::json!("transport belum dikonfigurasi")),
        })
        .await
        .map_err(galat_sistem)?;
        return Ok(antrean);
    }
    let Some(payload) = antrean.payload.clone() else {
        return Err(galat_aturan("Antrean tanpa payload tidak dapat dikirim."));
    };

    let (kode_http, isi, _durasi) = post_laporan(pelaku, &antrean.sistem, &url, payload).await;
    terima_hasil(antrean, kode_http, isi).await
}

/// Kirim bodi laporan ke Kemenkes dan catat jejaknya; jawaban diubah jadi
/// `(kode_http, isi, durasi_ms)` dengan kode 0 bila transport gagal.
async fn post_laporan(
    pelaku: Option<&Pelaku>,
    sistem: &str,
    url: &str,
    payload: serde_json::Value,
) -> (u32, serde_json::Value, u64) {
    let mulai = std::time::Instant::now();
    let jawaban = laravel::http::client::post(url).accept_json().json(&payload).await;
    let durasi = mulai.elapsed().as_millis() as u64;

    let (kode_http, isi) = match jawaban {
        Ok(jawaban) => {
            let kode = jawaban.status().as_u16() as u32;
            let isi = jawaban.json::<serde_json::Value>().unwrap_or(serde_json::Value::Null);
            (kode, isi)
        }
        Err(galat) => (0, serde_json::json!({ "galat_transport": galat.to_string() })),
    };
    super::jejak::catat(
        pelaku,
        sistem,
        url,
        "POST",
        None,
        Some(payload),
        Some(isi.clone()),
        Some(kode_http),
        Some(durasi),
    )
    .await;

    (kode_http, isi, durasi)
}

/// Simpan hasil kirim ke antrean: status, respons, kode HTTP, waktu kirim, dan percobaan.
async fn terima_hasil(
    mut antrean: KemkesLaporanAntrean,
    kode_http: u32,
    isi: serde_json::Value,
) -> Result<KemkesLaporanAntrean, Galat> {
    let status = if kode_http == 200 || kode_http == 201 {
        "terkirim"
    } else {
        "gagal_permanen"
    };
    let percobaan = antrean.percobaan + 1;
    update!(antrean {
        status_request: status.to_owned(),
        respons: Some(isi),
        kode_http: Some(kode_http),
        kirim_pada: Some(sekarang()),
        percobaan,
    })
    .await
    .map_err(galat_sistem)?;

    Ok(antrean)
}

/// Antrean dari id-nya.
pub async fn baca(antrean_id: i64) -> Result<KemkesLaporanAntrean, Galat> {
    KemkesLaporanAntrean::query()
        .filter(KemkesLaporanAntrean::id.eq(antrean_id))
        .first()
        .await
        .map_err(galat_sistem)?
        .ok_or_else(|| galat_aturan("Antrean laporan tidak ditemukan."))
}

/// Jenis RL 4 yang disusun modul ini: 4a operasi dan 4b kelahiran.
pub const RL4A: &str = "RL4a";
pub const RL4B: &str = "RL4b";

/// Susun antrean RL 4a (operasi) untuk periode `dari`–`sampai` (`YYYY-MM-DD`); barisnya
/// dihitung modul `pelayanan` lewat API publiknya lalu dimasukkan ke antrean kirim.
pub async fn susun_rl4a(oleh: Option<i64>, dari: &str, sampai: &str) -> Result<KemkesLaporanAntrean, Galat> {
    Date::from_str(dari).map_err(|_| galat_aturan("Periode awal harus berbentuk YYYY-MM-DD."))?;
    Date::from_str(sampai).map_err(|_| galat_aturan("Periode akhir harus berbentuk YYYY-MM-DD."))?;
    let baris = crate::modules::pelayanan::rl4_operasi(dari, sampai)
        .await
        .map_err(galat_sistem)?;
    susun_rl4(RL4A, oleh, dari, sampai, baris).await
}

/// Susun antrean RL 4b (kelahiran) untuk periode yang dipilih, sumber barisnya sama.
pub async fn susun_rl4b(oleh: Option<i64>, dari: &str, sampai: &str) -> Result<KemkesLaporanAntrean, Galat> {
    Date::from_str(dari).map_err(|_| galat_aturan("Periode awal harus berbentuk YYYY-MM-DD."))?;
    Date::from_str(sampai).map_err(|_| galat_aturan("Periode akhir harus berbentuk YYYY-MM-DD."))?;
    let baris = crate::modules::pelayanan::rl4_kelahiran(dari, sampai)
        .await
        .map_err(galat_sistem)?;
    susun_rl4(RL4B, oleh, dari, sampai, baris).await
}

/// Rakit payload RL 4 (jenis, periode, baris) dan antrikan; idempoten atas sistem + jenis +
/// periode lewat [`susun`].
async fn susun_rl4(
    jenis: &str,
    oleh: Option<i64>,
    dari: &str,
    sampai: &str,
    baris: serde_json::Value,
) -> Result<KemkesLaporanAntrean, Galat> {
    let periode_awal = Date::from_str(dari).map_err(|_| galat_aturan("Periode awal harus berbentuk YYYY-MM-DD."))?;
    let periode_akhir =
        Date::from_str(sampai).map_err(|_| galat_aturan("Periode akhir harus berbentuk YYYY-MM-DD."))?;

    susun(
        oleh,
        MasukanSusun {
            sistem: "sirs".to_owned(),
            jenis: jenis.to_owned(),
            periode_awal,
            periode_akhir: Some(periode_akhir),
            payload: Some(serde_json::json!({
                "jenis": jenis,
                "periode": { "dari": dari, "sampai": sampai },
                "baris": baris,
            })),
        },
    )
    .await
}

fn galat_aturan(pesan: &str) -> Galat {
    Galat::baru(JenisGalat::AturanBisnis, pesan.to_owned())
}

fn galat_sistem(galat: laravel::Error) -> Galat {
    Galat::baru(JenisGalat::Sistem, galat.to_string())
}
