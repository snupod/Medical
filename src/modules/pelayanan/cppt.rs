//! Aksi CPPT (perilaku `Cppt_Controller` + `LayananCppt`): simpan draf, ubah draf, finalkan
//! (konten dikunci), verifikasi DPJP, dan koreksi entri final dengan entri baru yang merujuk
//! entri lamanya.

use laravel::model::{create, update};
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::akses::User;
use crate::modules::pendaftaran::Pendaftaran;

use super::domain;
use super::models::Cppt;

fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}

/// Masukan entri CPPT.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required, exists(Pendaftaran::id))]
    pub pendaftaran_id: i64,
    #[validate(max_length(5000))]
    pub subjektif: Option<String>,
    #[validate(max_length(5000))]
    pub objektif: Option<String>,
    #[validate(max_length(5000))]
    pub asesmen: Option<String>,
    #[validate(max_length(5000))]
    pub rencana: Option<String>,
}

/// Simpan entri CPPT baru (draf); pasiennya diambil dari kunjungannya.
pub async fn simpan(pengguna: &User, masukan: Masukan) -> laravel::Result<Cppt> {
    let kunjungan = Pendaftaran::find_or_fail(masukan.pendaftaran_id)
        .await
        .map_err(dari_galat_framework)?;

    Ok(create!(Cppt {
        pendaftaran_id: kunjungan.id,
        pasien_id: kunjungan.pasien_id,
        oleh: Some(pengguna.id),
        status: "draf".to_owned(),
        subjektif: masukan.subjektif.clone(),
        objektif: masukan.objektif.clone(),
        asesmen: masukan.asesmen.clone(),
        rencana: masukan.rencana.clone(),
    })
    .await
    .map_err(dari_galat_framework)?)
}

/// Ubah entri yang masih draf; entri final terkunci.
pub async fn ubah(pengguna: &User, cppt: Cppt, masukan: Masukan) -> laravel::Result<Cppt> {
    if cppt.status == "final" {
        return Err(galat(
            "Entri CPPT yang sudah final tidak dapat diubah; tulis koreksi baru.",
        ));
    }

    let mut cppt = cppt;
    update!(cppt {
        oleh: Some(pengguna.id),
        subjektif: masukan.subjektif.clone(),
        objektif: masukan.objektif.clone(),
        asesmen: masukan.asesmen.clone(),
        rencana: masukan.rencana.clone(),
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(cppt)
}

/// Finalkan entri: isinya tidak boleh kosong, lalu terkunci.
pub async fn finalkan(cppt: Cppt) -> laravel::Result<Cppt> {
    if cppt.status == "final" {
        return Err(galat("Entri CPPT sudah final."));
    }
    if domain::cppt_kosong(
        cppt.subjektif.as_deref(),
        cppt.objektif.as_deref(),
        cppt.asesmen.as_deref(),
        cppt.rencana.as_deref(),
    ) {
        return Err(galat("Entri CPPT tidak boleh kosong."));
    }

    let mut cppt = cppt;
    update!(cppt {
        status: "final".to_owned()
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(cppt)
}

/// Verifikasi oleh DPJP: hanya dokter yang menangani kunjungan itu yang dapat memverifikasi,
/// seperti aturan lama ("Verifikasi CPPT hanya dapat di lakukan oleh DPJP terkait").
pub async fn verifikasi(pengguna: &User, cppt: Cppt) -> laravel::Result<Cppt> {
    if cppt.status != "final" {
        return Err(galat("Hanya entri CPPT final yang dapat diverifikasi."));
    }
    if cppt.diverifikasi_oleh.is_some() {
        return Err(galat("Entri CPPT sudah diverifikasi."));
    }

    let kunjungan = Pendaftaran::find_or_fail(cppt.pendaftaran_id)
        .await
        .map_err(dari_galat_framework)?;
    let dokter = super::kunjungan::dokter_pengguna(pengguna).await?;
    if kunjungan.dokter_id != dokter.map(|d| d.id) {
        return Err(galat("Verifikasi CPPT hanya dapat dilakukan oleh DPJP terkait."));
    }

    let mut cppt = cppt;
    let pada: Option<Timestamp> = Some(laravel::now().timestamp());
    update!(cppt {
        diverifikasi_oleh: Some(pengguna.id),
        diverifikasi_pada: pada,
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(cppt)
}

/// Koreksi entri final: tulis entri baru yang merujuk entri lama; riwayatnya tidak hilang.
pub async fn koreksi(pengguna: &User, cppt: &Cppt, masukan: Masukan) -> laravel::Result<Cppt> {
    if cppt.status != "final" {
        return Err(galat("Koreksi hanya untuk entri CPPT final."));
    }

    let mut baru = simpan(pengguna, masukan).await?;
    update!(baru {
        mengoreksi_cppt_id: Some(cppt.id)
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(baru)
}

/// Linimasa CPPT satu kunjungan, terbaru lebih dahulu; termasuk rantai koreksinya.
pub async fn linimasa(pendaftaran_id: i64) -> laravel::Result<Value> {
    let baris: Vec<Cppt> = Cppt::query()
        .filter(Cppt::pendaftaran_id.eq(pendaftaran_id))
        .order_by(Cppt::id.desc())
        .limit(100)
        .get()
        .await?;

    Ok(json!(
        baris
            .iter()
            .map(|b| {
                json!({
                    "id": b.id,
                    "status": b.status,
                    "subjektif": b.subjektif,
                    "objektif": b.objektif,
                    "asesmen": b.asesmen,
                    "rencana": b.rencana,
                    "mengoreksi_cppt_id": b.mengoreksi_cppt_id,
                    "diverifikasi_oleh": b.diverifikasi_oleh,
                    "diverifikasi_pada": b.diverifikasi_pada,
                    "created_at": b.created_at,
                })
            })
            .collect::<Vec<_>>()
    ))
}
