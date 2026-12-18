//! Permintaan penunjang dan surat (perilaku `Pelayanan_Permintaan_Controller`), beserta data
//! cetaknya (`permintaan_cetak`).

use laravel::model::create;
use serde::Serialize;
use serde_json::{Value, json};

use crate::kernel::pelaku::Pelaku;
use crate::modules::akses::User;

use super::domain::JenisPermintaan;
use super::models::{Pelayanan, Permintaan, PermintaanCetak};
use super::{kunjungan, riwayat, status};

/// Saringan jenis data cetak.
#[laravel::query]
pub struct SaringanJenis {
    pub jenis: Option<String>,
}

/// Masukan penyimpanan permintaan.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanSimpan {
    #[validate(required)]
    pub nomor_register: String,
    #[validate(
        required,
        one_of(["radiologi", "laboratorium", "surat_sakit", "surat_sehat", "surat_kematian", "skdp"])
    )]
    pub jenis_permintaan: String,
    pub detail_permintaan: Option<Value>,
    pub judul: Option<String>,
    pub keterangan: Option<String>,
}

/// Masukan pembaruan permintaan.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPerbarui {
    #[validate(
        required,
        one_of(["radiologi", "laboratorium", "surat_sakit", "surat_sehat", "surat_kematian", "skdp"])
    )]
    pub jenis_permintaan: String,
    pub detail_permintaan: Option<Value>,
}

/// Isi halaman permintaan.
#[derive(Serialize)]
pub struct HalamanPermintaan {
    pub pelayanan: Value,
    pub norawat: String,
    /// Pilihan pemeriksaan radiologi dari master (`[{id, nama, id_jenis}]`).
    #[serde(rename = "radiologi_pemeriksaans")]
    pub pilihan_radiologi: Value,
}

/// Halaman permintaan `no_rawat`; `None` berarti kunjungannya tidak ada.
pub async fn halaman(no_rawat: &str) -> laravel::Result<Option<HalamanPermintaan>> {
    let Some(k) = kunjungan::kunjungan(no_rawat).await? else {
        return Ok(None);
    };

    Ok(Some(HalamanPermintaan {
        pelayanan: data_pasien(&k).await?,
        norawat: no_rawat.to_owned(),
        pilihan_radiologi: crate::modules::master::medis::daftar_radiologi_pemeriksaan().await?,
    }))
}

/// Data pasien halaman permintaan, bentuknya sama dengan prop lama.
async fn data_pasien(k: &Pelayanan) -> laravel::Result<Value> {
    use crate::modules::pasien::Pasien;

    let pasien = k.pasien_id.parse::<i64>().ok();
    let pasien = match pasien {
        Some(id) => Pasien::find(id).await?,
        None => None,
    };
    let lahir = pasien.as_ref().and_then(|p| p.tanggal_lahir);

    Ok(json!({
        "nomor_rm": k.nomor_rm,
        "nama": pasien.as_ref().map(|p| p.nama.clone()).unwrap_or_default(),
        "nomor_register": k.nomor_register,
        "jenis_kelamin": pasien.as_ref().and_then(|p| p.jenis_kelamin.clone()).unwrap_or_default(),
        "penjamin": "",
        "tanggal_lahir": lahir.map(|l| l.to_string()).unwrap_or_default(),
        "umur": "",
    }))
}

/// Simpan permintaan baru (draf, status 0): riwayat `permintaan_tambah` dan status medik menuju
/// 3 untuk penunjang (perlu konfirmasi) atau 4 untuk surat dan SKDP.
pub async fn simpan(pengguna: &User, input: MasukanSimpan) -> laravel::Result<()> {
    let pelaku = Pelaku::from(pengguna);
    let jenis = jenis_dari(&input.jenis_permintaan)?;
    let nomor_rm = Pelayanan::query()
        .filter(Pelayanan::nomor_register.eq(&input.nomor_register))
        .first()
        .await?
        .map(|k| k.nomor_rm);

    create!(Permintaan {
        user_input: Some(pelaku.nama.clone()),
        nomor_rm: nomor_rm.clone(),
        no_rawat: input.nomor_register.clone(),
        jenis_permintaan: input.jenis_permintaan.clone(),
        judul: input.judul.clone(),
        keterangan: input.keterangan.clone(),
        detail_permintaan: input.detail_permintaan.clone().map(|d| d.to_string()),
        tanggal_permintaan: Some(laravel::now()),
    })
    .await?;

    riwayat::catat(
        &pelaku,
        "permintaan_tambah",
        nomor_rm.as_deref().unwrap_or_default(),
        "",
        &input.nomor_register,
        json!({ "jenis_permintaan": input.jenis_permintaan, "detail_permintaan": input.detail_permintaan, "judul": input.judul, "keterangan": input.keterangan }),
        &[("klinik_name", kunjungan::nama_klinik().await)],
    )
    .await?;
    pindahkan_status(&input.nomor_register, jenis).await?;

    Ok(())
}

/// Perbarui permintaan `no_rawat`; riwayat `permintaan_edit` dan status medik seperti simpan.
pub async fn perbarui(pengguna: &User, no_rawat: &str, input: MasukanPerbarui) -> laravel::Result<()> {
    let pelaku = Pelaku::from(pengguna);
    let jenis = jenis_dari(&input.jenis_permintaan)?;
    let permintaan = Permintaan::query()
        .filter(Permintaan::no_rawat.eq(no_rawat))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Data permintaan tidak ditemukan"))?;

    let mut permintaan = permintaan;
    permintaan
        .update()
        .jenis_permintaan(input.jenis_permintaan.clone())
        .detail_permintaan(input.detail_permintaan.clone().map(|d| d.to_string()))
        .await?;

    riwayat::catat(
        &pelaku,
        "permintaan_edit",
        "",
        "",
        no_rawat,
        json!({ "jenis_permintaan": input.jenis_permintaan, "detail_permintaan": input.detail_permintaan }),
        &[],
    )
    .await?;
    pindahkan_status(no_rawat, jenis).await?;

    Ok(())
}

/// Data cetak `no_rawat` (dan jenis bila disebut): permintaan draf dahulu, lalu jejak cetak.
pub async fn data_cetak(no_rawat: &str, jenis: Option<&str>) -> laravel::Result<Vec<Value>> {
    let mut kueri = Permintaan::query().filter(Permintaan::no_rawat.eq(no_rawat));
    if let Some(j) = jenis {
        kueri = kueri.filter(Permintaan::jenis_permintaan.eq(j));
    }
    let draf = kueri.order_by(Permintaan::id.desc()).get().await?;
    if !draf.is_empty() {
        return Ok(draf.iter().map(|p| json!(p)).collect());
    }

    let mut kueri = PermintaanCetak::query().filter(PermintaanCetak::no_rawat.eq(no_rawat));
    if let Some(j) = jenis {
        kueri = kueri.filter(PermintaanCetak::jenis_permintaan.eq(j));
    }
    let cetak = kueri.order_by(PermintaanCetak::id.desc()).get().await?;
    Ok(cetak.iter().map(|p| json!(p)).collect())
}

/// Tandai jejak cetak `id` sudah dicetak.
pub async fn tandai_cetak(pelaku: &Pelaku, id: i64) -> laravel::Result<()> {
    let cetak = PermintaanCetak::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    let mut cetak = cetak;
    cetak
        .update()
        .status("printed".to_owned())
        .tanggal_cetak(Some(laravel::now().timestamp()))
        .printed_by(Some(pelaku.nama.clone()))
        .await?;

    Ok(())
}

/// Hapus jejak cetak `id`.
pub async fn hapus_cetak(id: i64) -> laravel::Result<()> {
    let cetak = PermintaanCetak::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    cetak.delete().await?;

    Ok(())
}

/// Pindahkan status medik hanya bila berubah: 3 untuk penunjang, 4 untuk surat dan SKDP.
/// Kolom sasarannya bidan bila poli kunjungannya berkode `K` (KIA), selain itu dokter,
/// seperti `updateDokterStatus` lama.
async fn pindahkan_status(no_rawat: &str, jenis: JenisPermintaan) -> laravel::Result<()> {
    let tujuan = jenis.status_tujuan();
    let sekarang = status::ambil(no_rawat).await?;
    if tujuan_kia(no_rawat).await? {
        if sekarang.status_bidan != tujuan {
            status::set_status_bidan(no_rawat, tujuan).await?;
        }
    } else if sekarang.status_dokter != tujuan {
        status::set_status_dokter(no_rawat, tujuan).await?;
        jejak_antrean_bila_bertujuan(no_rawat, sekarang.status_dokter, tujuan).await;
    }
    Ok(())
}

/// Apakah kunjungan berada pada alur KIA: kode poli pendaftarannya `K` (huruf besar).
async fn tujuan_kia(no_rawat: &str) -> laravel::Result<bool> {
    let Some(kunjungan) = crate::modules::pendaftaran::Pendaftaran::query()
        .filter(crate::modules::pendaftaran::Pendaftaran::nomor_register.eq(no_rawat))
        .first()
        .await?
    else {
        return Ok(false);
    };
    let Some(poli_id) = kunjungan.poli_id else {
        return Ok(false);
    };
    let poli = crate::modules::master::Poli::find(poli_id).await?;

    Ok(poli.is_some_and(|poli| poli.kode.to_uppercase() == "K"))
}

/// Sinyal antrian bila status berubah menuju 3 (dilayani lagi) atau 4 (selesai).
async fn jejak_antrean_bila_bertujuan(no_rawat: &str, sekarang: i32, tujuan: i32) {
    if tujuan == super::domain::STATUS_MEDIK_SETENGAH {
        super::kait::umumkan_antrian(no_rawat, "dilayani").await;
    } else if tujuan == super::domain::STATUS_MEDIK_PENUH && sekarang != super::domain::STATUS_MEDIK_SETENGAH {
        super::kait::umumkan_antrian(no_rawat, "selesai_dokter").await;
    }
}

/// Jenis permintaan dari masukan; nilai di luar daftar ditolak.
fn jenis_dari(jenis: &str) -> laravel::Result<JenisPermintaan> {
    JenisPermintaan::dari_teks(jenis).ok_or_else(|| laravel::Error::msg("Jenis permintaan tidak dikenal."))
}
