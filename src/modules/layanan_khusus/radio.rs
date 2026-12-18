//! Penjadwalan fraksi radioterapi dan penerbitan surat visum forensik.

use jiff::civil::Date;
use laravel::model::create;
use serde_json::{Value, json};

use crate::kernel::galat::{Galat, JenisGalat};

use super::models::{RadioterapiJadwal, VisumForensik};

/// Masukan fraksi radioterapi.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanRadioterapi {
    #[validate(required)]
    pub pasien_id: i64,
    #[validate(required)]
    pub tanggal: Date,
    #[validate(required, min_value(1))]
    pub fraksi_ke: i32,
    #[validate(required, min_value(0.0001))]
    pub dosis_gray: f64,
    #[validate(required, one_of(["eksternal", "braki", "nuklir"]))]
    pub jenis: String,
    pub catatan: Option<String>,
}

/// Masukan surat visum.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanVisum {
    #[validate(required, max_length(150))]
    pub nama: String,
    #[validate(max_length(50))]
    pub no_identitas: Option<String>,
    #[validate(required)]
    pub tanggal: Date,
    #[validate(required, one_of(["hidup", "mati"]))]
    pub jenis: String,
    #[validate(max_length(40))]
    pub no_surat: Option<String>,
    pub hasil: Option<String>,
    pub dokter_id: Option<i64>,
}

/// Daftar fraksi radioterapi terbaru.
pub async fn halaman_radioterapi() -> laravel::Result<Vec<Value>> {
    let jadwal: Vec<RadioterapiJadwal> = RadioterapiJadwal::query()
        .order_by(RadioterapiJadwal::id.desc())
        .limit(200)
        .get()
        .await?;
    Ok(jadwal
        .iter()
        .map(|j| {
            json!({
                "id": j.id, "pasien_id": j.pasien_id, "nama_pasien": j.nama_pasien, "no_rm": j.no_rm,
                "tanggal": j.tanggal.to_string(), "fraksi_ke": j.fraksi_ke, "dosis_gray": j.dosis_gray,
                "jenis": j.jenis, "status": j.status, "catatan": j.catatan,
            })
        })
        .collect())
}

/// Jadwalkan satu fraksi; nomornya wajib berurutan per pasien.
pub async fn jadwalkan(masukan: &MasukanRadioterapi) -> laravel::Result<()> {
    let maks: Option<i32> = RadioterapiJadwal::query()
        .filter(RadioterapiJadwal::pasien_id.eq(masukan.pasien_id))
        .max("fraksi_ke")
        .await?;
    let harusnya = maks.unwrap_or(0) + 1;
    if masukan.fraksi_ke != harusnya {
        return Err(galat(format!(
            "Fraksi harus berurutan: fraksi berikutnya untuk pasien ini adalah {harusnya}."
        )));
    }
    let (nama, no_rm) = snapshot(masukan.pasien_id).await?;
    create!(RadioterapiJadwal {
        pasien_id: masukan.pasien_id,
        nama_pasien: nama,
        no_rm,
        tanggal: masukan.tanggal,
        fraksi_ke: masukan.fraksi_ke,
        dosis_gray: masukan.dosis_gray,
        jenis: masukan.jenis.clone(),
        status: "terjadwal".to_owned(),
        catatan: masukan.catatan.clone(),
    })
    .await?;
    Ok(())
}

/// Tandai fraksi selesai; hanya dari status terjadwal.
pub async fn selesaikan(id: i64) -> laravel::Result<()> {
    ubah_status(
        RadioterapiJadwal::find(id).await?,
        "selesai",
        "Hanya jadwal terjadwal yang dapat diselesaikan.",
    )
    .await
}

/// Batalkan fraksi; hanya dari status terjadwal.
pub async fn batalkan(id: i64) -> laravel::Result<()> {
    ubah_status(
        RadioterapiJadwal::find(id).await?,
        "batal",
        "Hanya jadwal terjadwal yang dapat dibatalkan.",
    )
    .await
}

async fn ubah_status(jadwal: Option<RadioterapiJadwal>, status: &str, pesan: &str) -> laravel::Result<()> {
    let mut jadwal = jadwal.ok_or_else(|| laravel::Error::msg("Jadwal radioterapi tidak ditemukan."))?;
    if jadwal.status != "terjadwal" {
        return Err(galat(pesan.to_owned()));
    }
    laravel::model::update!(jadwal {
        status: status.to_owned()
    })
    .await?;
    Ok(())
}

/// Daftar visum terbaru.
pub async fn halaman_visum() -> laravel::Result<Vec<Value>> {
    let visum: Vec<VisumForensik> = VisumForensik::query()
        .order_by(VisumForensik::id.desc())
        .limit(200)
        .get()
        .await?;
    Ok(visum
        .iter()
        .map(|v| {
            json!({
                "id": v.id, "nama": v.nama, "no_identitas": v.no_identitas, "tanggal": v.tanggal.to_string(),
                "jenis": v.jenis, "no_surat": v.no_surat, "hasil": v.hasil,
                "dokter_id": v.dokter_id, "status": v.status,
            })
        })
        .collect())
}

/// Buat visum baru; nomor surat otomatis `VRM/YYYY/MM/NNN` bila kosong.
pub async fn buat_visum(masukan: &MasukanVisum) -> laravel::Result<()> {
    let no_surat = match masukan.no_surat.as_deref().map(str::trim) {
        Some("") | None => nomor_berikutnya(masukan.tanggal).await?,
        Some(no) => no.to_owned(),
    };
    let ganda = VisumForensik::query()
        .filter(VisumForensik::no_surat.eq(&no_surat))
        .exists()
        .await?;
    if ganda {
        return Err(galat("forensik: nomor surat ganda."));
    }
    create!(VisumForensik {
        nama: masukan.nama.clone(),
        no_identitas: masukan.no_identitas.clone(),
        tanggal: masukan.tanggal,
        jenis: masukan.jenis.clone(),
        no_surat,
        hasil: masukan.hasil.clone(),
        dokter_id: masukan.dokter_id,
        status: "draf".to_owned(),
    })
    .await?;
    Ok(())
}

/// Finalkan visum draf; visum final terkunci.
pub async fn finalkan(id: i64) -> laravel::Result<()> {
    let mut visum = VisumForensik::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Visum tidak ditemukan."))?;
    if visum.status != "draf" {
        return Err(galat("Hanya visum draf yang dapat difinalkan."));
    }
    laravel::model::update!(visum {
        status: "final".to_owned()
    })
    .await?;
    Ok(())
}

/// Nomor surat berikutnya pada bulan berjalan: `VRM/YYYY/MM/NNN`.
async fn nomor_berikutnya(acuan: Date) -> laravel::Result<String> {
    let awalan = format!("VRM/{}/", acuan.strftime("%Y/%m"));
    let nomor = nomor_baru(&awalan).await?;
    Ok(format!("{awalan}{nomor:03}"))
}

/// Hitung nomor urut berikutnya pada satu awalan, menahan galat tabrakan lewat perulangan.
async fn nomor_baru(awalan: &str) -> laravel::Result<i64> {
    let mut nomor: i64 = VisumForensik::query()
        .filter(VisumForensik::no_surat.like(format!("{awalan}%")))
        .count()
        .await? as i64
        + 1;
    while VisumForensik::query()
        .filter(VisumForensik::no_surat.eq(format!("{awalan}{nomor:03}")))
        .exists()
        .await?
    {
        nomor += 1;
    }
    Ok(nomor)
}

/// Nama dan no. RM pasien bila tersedia.
async fn snapshot(pasien_id: i64) -> laravel::Result<(Option<String>, Option<String>)> {
    let pasien = crate::modules::pasien::Pasien::find(pasien_id).await?;
    Ok(pasien.map(|p| (Some(p.nama), Some(p.no_rm))).unwrap_or((None, None)))
}

/// Galat bisnis radio/forensik.
fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}
