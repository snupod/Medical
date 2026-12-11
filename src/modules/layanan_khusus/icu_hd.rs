//! Penilaian ICU dan penjadwalan hemodialisa (perilaku `LayananIcuHd`).

use jiff::civil::Date;
use laravel::model::create;
use serde_json::Value;

use crate::kernel::galat::{Galat, JenisGalat};

use super::models::{HdJadwal, IcuPenilaian};

/// Masukan penilaian ICU.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanIcu {
    pub layanan_id: Option<i64>,
    #[validate(required)]
    pub pasien_id: i64,
    #[validate(required)]
    pub tanggal: Date,
    pub ventilator: Option<bool>,
    #[validate(required, min_value(0), max_value(100))]
    pub skor: i32,
    pub catatan: Option<String>,
}

/// Masukan jadwal HD baru.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanHd {
    #[validate(required)]
    pub pasien_id: i64,
    pub layanan_id: Option<i64>,
    #[validate(required)]
    pub tanggal: Date,
    #[validate(required, min_value(1), max_value(3))]
    pub sesi: i32,
    pub catatan: Option<String>,
}

/// Daftar penilaian ICU terbaru beserta ruang intensifnya.
pub async fn halaman_icu() -> laravel::Result<(Vec<Value>, Vec<Value>)> {
    let penilaian: Vec<IcuPenilaian> = IcuPenilaian::query()
        .order_by(IcuPenilaian::tanggal.desc())
        .order_by(IcuPenilaian::id.desc())
        .limit(200)
        .get()
        .await?;
    Ok((penilaian_json(&penilaian).await?, ruang_intensif().await?))
}

/// Simpan penilaian ICU; kategori dihitung server dari skor.
pub async fn nilai_icu(masukan: &MasukanIcu) -> laravel::Result<()> {
    let ventilator = masukan.ventilator.unwrap_or(false);
    if ventilator && masukan.skor < 40 {
        return Err(galat(
            "Inkonsisten klinis: ventilator membutuhkan skor minimal 40.".to_owned(),
        ));
    }
    let (nama, no_rm) = snapshot(masukan.pasien_id).await?;
    create!(IcuPenilaian {
        layanan_id: masukan.layanan_id,
        pasien_id: masukan.pasien_id,
        nama_pasien: nama,
        no_rm,
        tanggal: masukan.tanggal,
        ventilator,
        skor: masukan.skor,
        kategori: kategori(masukan.skor).to_owned(),
        catatan: masukan.catatan.clone(),
    })
    .await?;
    Ok(())
}

/// Daftar jadwal HD terbaru beserta ruang HD-nya.
pub async fn halaman_hd() -> laravel::Result<(Vec<Value>, Vec<Value>)> {
    let jadwal: Vec<HdJadwal> = HdJadwal::query()
        .order_by(HdJadwal::tanggal.desc())
        .order_by(HdJadwal::id.desc())
        .limit(200)
        .get()
        .await?;
    Ok((jadwal_json(&jadwal).await?, ruang_hd().await?))
}

/// Jadwalkan sesi HD; tolak ganda pada pasien, tanggal, dan sesi yang sama.
pub async fn jadwalkan_hd(masukan: &MasukanHd) -> laravel::Result<()> {
    let ganda = HdJadwal::query()
        .filter(
            HdJadwal::pasien_id.eq(masukan.pasien_id)
                & HdJadwal::tanggal.eq(masukan.tanggal)
                & HdJadwal::sesi.eq(masukan.sesi),
        )
        .exists()
        .await?;
    if ganda {
        return Err(galat(
            "Jadwal HD ganda: pasien sudah terjadwal pada tanggal dan sesi tersebut.".to_owned(),
        ));
    }
    let (nama, no_rm) = snapshot(masukan.pasien_id).await?;
    create!(HdJadwal {
        pasien_id: masukan.pasien_id,
        nama_pasien: nama,
        no_rm,
        layanan_id: masukan.layanan_id,
        tanggal: masukan.tanggal,
        sesi: masukan.sesi,
        status: "terjadwal".to_owned(),
        catatan: masukan.catatan.clone(),
    })
    .await?;
    Ok(())
}

/// Tandai jadwal HD selesai; hanya dari status terjadwal.
pub async fn selesaikan_hd(id: i64) -> laravel::Result<()> {
    ubah_status(
        HdJadwal::find(id).await?,
        "selesai",
        "Hanya jadwal terjadwal yang dapat diselesaikan.",
    )
    .await
}

/// Batalkan jadwal HD; hanya dari status terjadwal.
pub async fn batalkan_hd(id: i64) -> laravel::Result<()> {
    ubah_status(
        HdJadwal::find(id).await?,
        "batal",
        "Hanya jadwal terjadwal yang dapat dibatalkan.",
    )
    .await
}

async fn ubah_status(jadwal: Option<HdJadwal>, status: &str, pesan: &str) -> laravel::Result<()> {
    let mut jadwal = jadwal.ok_or_else(|| laravel::Error::msg("Jadwal HD tidak ditemukan."))?;
    if jadwal.status != "terjadwal" {
        return Err(galat(pesan.to_owned()));
    }
    laravel::model::update!(jadwal {
        status: status.to_owned()
    })
    .await?;
    Ok(())
}

/// Kategori klinis dari skor 0-100: ringan, sedang, atau berat.
fn kategori(skor: i32) -> &'static str {
    if skor <= 30 {
        "ringan"
    } else if skor <= 70 {
        "sedang"
    } else {
        "berat"
    }
}

/// Nama dan no. RM pasien bila tersedia.
async fn snapshot(pasien_id: i64) -> laravel::Result<(Option<String>, Option<String>)> {
    let pasien = crate::modules::pasien::Pasien::find(pasien_id).await?;
    Ok(pasien.map(|p| (Some(p.nama), Some(p.no_rm))).unwrap_or((None, None)))
}

async fn penilaian_json(penilaian: &[IcuPenilaian]) -> laravel::Result<Vec<Value>> {
    let id: Vec<i64> = penilaian.iter().filter_map(|p| p.layanan_id).collect();
    let ruang = super::ruang_layanan(&id).await?;
    Ok(penilaian
        .iter()
        .map(|p| {
            serde_json::json!({
                "id": p.id, "layanan_id": p.layanan_id, "layanan": p.layanan_id.and_then(|id| ruang.get(&id).cloned()),
                "pasien_id": p.pasien_id, "nama_pasien": p.nama_pasien, "no_rm": p.no_rm,
                "tanggal": p.tanggal.to_string(), "ventilator": p.ventilator, "skor": p.skor,
                "kategori": p.kategori, "catatan": p.catatan,
            })
        })
        .collect())
}

async fn jadwal_json(jadwal: &[HdJadwal]) -> laravel::Result<Vec<Value>> {
    let id: Vec<i64> = jadwal.iter().filter_map(|j| j.layanan_id).collect();
    let ruang = super::ruang_layanan(&id).await?;
    Ok(jadwal
        .iter()
        .map(|j| {
            serde_json::json!({
                "id": j.id, "pasien_id": j.pasien_id, "nama_pasien": j.nama_pasien, "no_rm": j.no_rm,
                "layanan_id": j.layanan_id, "layanan": j.layanan_id.and_then(|id| ruang.get(&id).cloned()),
                "tanggal": j.tanggal.to_string(), "sesi": j.sesi, "status": j.status, "catatan": j.catatan,
            })
        })
        .collect())
}

/// Ruang intensif aktif (ICU/HCU/NICU) untuk halaman ICU.
async fn ruang_intensif() -> laravel::Result<Vec<Value>> {
    Ok(super::models::LayananKhusus::query()
        .filter(
            super::models::LayananKhusus::jenis.is_in(["ICU".to_owned(), "HCU".to_owned(), "NICU".to_owned()].to_vec())
                & super::models::LayananKhusus::aktif.eq(true),
        )
        .order_by(super::models::LayananKhusus::nama_ruang)
        .get()
        .await?
        .iter()
        .map(super::baris_ruang)
        .collect())
}

/// Ruang HD aktif untuk halaman HD.
async fn ruang_hd() -> laravel::Result<Vec<Value>> {
    Ok(super::models::LayananKhusus::query()
        .filter(super::models::LayananKhusus::jenis.eq("HD") & super::models::LayananKhusus::aktif.eq(true))
        .order_by(super::models::LayananKhusus::nama_ruang)
        .get()
        .await?
        .iter()
        .map(super::baris_ruang)
        .collect())
}

/// Galat bisnis ICU/HD.
fn galat(pesan: String) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}
