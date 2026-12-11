//! Aksi surat medis (perilaku `Surat_Controller` + `LayananSurat`): terbitkan satu surat per
//! jenis per kunjungan, detail wajib per jenis, jumlah hari sakit positif, dan nomor dokumen
//! `yymmdd-0001` dari baris surat itu sendiri (unik di database, pola modul kasir).

use std::time::Duration;

use laravel::model::create;
use laravel::pagination::Paginator;
use serde::Serialize;
use serde_json::{Value, json};

use crate::adaptor::galat::{dari_galat_framework, ke_galat_framework};
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::kontrak::{KunciAtomik, dengan_kunci};
use crate::kernel::pelaku::Pelaku;
use crate::modules::pendaftaran::Pendaftaran;

use super::domain;
use super::models::Surat;

/// Banyaknya baris per halaman daftar surat, seperti aplikasi lama.
pub const BARIS_PER_HALAMAN: u64 = 25;

fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}

/// Masukan penerbitan surat.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanTerbit {
    #[validate(required, exists(Pendaftaran::id))]
    pub pendaftaran_id: i64,
    /// Nilai [`domain::JENIS_SURAT`].
    #[validate(required)]
    pub jenis: String,
    #[validate(required)]
    pub detail: Value,
}

/// Baris daftar surat pada halaman (`surats.data[]`).
#[derive(Serialize)]
pub struct BarisSurat {
    pub id: i64,
    pub nomor: String,
    pub jenis: String,
    pub tanggal: String,
    pub detail: Value,
    pub pendaftaran_id: i64,
    pub pasien: Option<Value>,
}

/// Halaman daftar surat, terbaru lebih dahulu, dengan pasiennya; saring pendaftaran bila
/// `pendaftaran_id` lebih dari nol.
pub async fn halaman(pendaftaran_id: Option<i64>) -> laravel::Result<Paginator<BarisSurat>> {
    let mut kueri = Surat::query().order_by(Surat::id.desc());
    if let Some(id) = pendaftaran_id.filter(|id| *id > 0) {
        kueri = kueri.filter(Surat::pendaftaran_id.eq(id));
    }
    let halaman = kueri.paginate(BARIS_PER_HALAMAN).await?;
    let pasien = pasien_surat(halaman.items()).await?;

    Ok(halaman.map(|s| BarisSurat {
        id: s.id,
        nomor: s.nomor.clone(),
        jenis: s.jenis.clone(),
        tanggal: s.tanggal.to_string(),
        detail: s.detail.clone(),
        pendaftaran_id: s.pendaftaran_id,
        pasien: pasien.get(&s.pendaftaran_id).cloned(),
    }))
}

/// Peta pendaftaran → pasiennya untuk satu halaman, eager load dalam satu kueri.
async fn pasien_surat(surats: &[Surat]) -> laravel::Result<std::collections::BTreeMap<i64, Value>> {
    let mut id_kumpulan: Vec<i64> = surats.iter().map(|s| s.pendaftaran_id).collect();
    id_kumpulan.sort_unstable();
    id_kumpulan.dedup();
    if id_kumpulan.is_empty() {
        return Ok(Default::default());
    }
    let kunjungan: Vec<Pendaftaran> = Pendaftaran::query()
        .filter(Pendaftaran::id.is_in(&id_kumpulan))
        .with(Pendaftaran::pasien)
        .get()
        .await?;

    Ok(kunjungan
        .into_iter()
        .filter_map(|k| {
            let pasien = (*k.pasien).as_ref()?;
            Some((
                k.id,
                json!({ "id": pasien.id, "nama": pasien.nama, "no_rm": pasien.no_rm }),
            ))
        })
        .collect())
}

/// Terbitkan satu surat atas satu kunjungan: jenis dikenal, satu per jenis per kunjungan,
/// detail wajib per jenis terisi, dan hari sakit positif.
pub async fn terbitkan(pengguna: &crate::modules::akses::User, masukan: MasukanTerbit) -> laravel::Result<Surat> {
    let _pelaku = Pelaku::from(pengguna);
    let Some(wajib) = domain::jenis_surat(&masukan.jenis) else {
        return Err(galat("Jenis surat tidak dikenal."));
    };
    let kunjungan = Pendaftaran::find_or_fail(masukan.pendaftaran_id)
        .await
        .map_err(dari_galat_framework)?;

    let ada = Surat::query()
        .filter(Surat::pendaftaran_id.eq(masukan.pendaftaran_id))
        .filter(Surat::jenis.eq(masukan.jenis.clone()))
        .exists()
        .await?;
    if ada {
        return Err(galat(format!(
            "Surat jenis '{}' sudah ada untuk kunjungan ini.",
            masukan.jenis
        )));
    }

    let kosong = domain::detail_surat_kosong(wajib, &masukan.detail);
    if let Some(kolom) = kosong.first() {
        return Err(galat(format!(
            "Detail surat belum lengkap: kolom '{kolom}' wajib diisi."
        )));
    }
    if masukan.jenis == "sakit" && !domain::jumlah_hari_sakit_sah(&masukan.detail) {
        return Err(galat("Jumlah hari sakit wajib berupa bilangan lebih dari nol."));
    }

    let nomor = nomor_baru().await?;
    create!(Surat {
        nomor,
        pendaftaran_id: kunjungan.id,
        jenis: masukan.jenis.clone(),
        tanggal: laravel::now().timestamp(),
        detail: masukan.detail.clone(),
        petugas: Some(pengguna.id),
    })
    .await
}

/// Nomor dokumen `yymmdd-0001`: hitung baris surat dengan awalan hari ini di bawah kunci
/// atomik, nomornya unik di database (pola modul kasir).
async fn nomor_baru() -> laravel::Result<String> {
    let kunci = laravel::resolve::<dyn KunciAtomik>()
        .await
        .map_err(dari_galat_framework)?;
    let hari = crate::kernel::waktu::tanggal(laravel::now().timestamp())
        .map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    let ymd = format!("{:02}{:02}{:02}", hari.year() % 100, hari.month(), hari.day());
    let awalan = format!("{ymd}-");

    dengan_kunci(
        &*kunci,
        &format!("pelayanan-nomor-surat-{ymd}"),
        Duration::from_secs(10),
        Duration::from_secs(5),
        async move { hitung_lalu_nomor(&awalan).await },
    )
    .await
    .map_err(ke_galat_framework)
}

/// Hitung surat dengan awalan hari ini, lalu naikkan satu.
async fn hitung_lalu_nomor(awalan: &str) -> Result<String, Galat> {
    let pola = format!("{awalan}%");
    let jumlah = Surat::query()
        .filter(Surat::nomor.like(pola))
        .count()
        .await
        .map_err(dari_galat_framework)?;
    let nomor = format!("{awalan}{:04}", jumlah + 1);

    Ok(nomor)
}
