//! Aksi skala penilaian satu tabel (perilaku `Penilaian_Controller` + `LayananPenilaian`):
//! komponen dari klien, skor dihitung server; Morse dulu yang punya aturan skor. Satu baris
//! per kunjungan per jenis skala.

use laravel::model::{create, update};
use serde_json::{Value, json};

use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::akses::User;
use crate::modules::pendaftaran::Pendaftaran;

use super::domain;
use super::models::Penilaian;

fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}

/// Masukan pencatatan skala.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanCatat {
    #[validate(required, exists(Pendaftaran::id))]
    pub pendaftaran_id: i64,
    /// Nama skala terdaftar, mis. `MORSE`; nilai lain disimpan apa adanya tanpa skor.
    #[validate(required, max_length(40))]
    pub jenis_skala: String,
    #[validate(required)]
    pub komponen: Value,
    #[validate(max_length(250))]
    pub kesimpulan: Option<String>,
}

/// Catat skala atas satu kunjungan: komponen tidak boleh kosong; skor dihitung server bila
/// skala itu punya aturan (Morse), dan titik yang sama ditimpa.
pub async fn catat(pengguna: &User, masukan: MasukanCatat) -> laravel::Result<Penilaian> {
    if masukan.komponen.as_object().map(|o| o.is_empty()).unwrap_or(true) {
        return Err(galat("Komponen penilaian tidak boleh kosong."));
    }
    Pendaftaran::find_or_fail(masukan.pendaftaran_id)
        .await
        .map_err(dari_galat_framework)?;

    let skor = if masukan.jenis_skala.eq_ignore_ascii_case("MORSE") {
        Some(
            domain::skor_morse(&masukan.komponen)
                .ok_or_else(|| galat("Komponen Morse belum lengkap atau pilihannya di luar daftar bobot."))?,
        )
    } else {
        None
    };

    let lama = Penilaian::query()
        .filter(Penilaian::pendaftaran_id.eq(masukan.pendaftaran_id))
        .filter(Penilaian::jenis_skala.eq(masukan.jenis_skala.clone()))
        .first()
        .await
        .map_err(dari_galat_framework)?;
    match lama {
        Some(mut baris) => {
            update!(baris {
                komponen: masukan.komponen.clone(),
                skor,
                kesimpulan: masukan.kesimpulan.clone(),
                dibuat_oleh: Some(pengguna.id),
            })
            .await
            .map_err(dari_galat_framework)?;
            Ok(baris)
        }
        None => Ok(create!(Penilaian {
            pendaftaran_id: masukan.pendaftaran_id,
            jenis_skala: masukan.jenis_skala.clone(),
            komponen: masukan.komponen.clone(),
            skor,
            kesimpulan: masukan.kesimpulan.clone(),
            dibuat_oleh: Some(pengguna.id),
        })
        .await
        .map_err(dari_galat_framework)?),
    }
}

/// Daftar penilaian satu kunjungan untuk halaman: diurut jenis skala, dibatasi wajar.
pub async fn daftar(pendaftaran_id: i64) -> laravel::Result<Value> {
    let baris: Vec<Penilaian> = Penilaian::query()
        .filter(Penilaian::pendaftaran_id.eq(pendaftaran_id))
        .order_by(Penilaian::jenis_skala)
        .limit(100)
        .get()
        .await?;

    Ok(json!(
        baris
            .iter()
            .map(|b| {
                json!({
                    "id": b.id,
                    "pendaftaran_id": b.pendaftaran_id,
                    "jenis_skala": b.jenis_skala,
                    "komponen": b.komponen,
                    "skor": b.skor,
                    "kesimpulan": b.kesimpulan,
                })
            })
            .collect::<Vec<_>>()
    ))
}
