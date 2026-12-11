//! Nomor dokumen kasir: `yymmdd-0001` per jenis per hari seperti pola tagihan lama.
//!
//! Pencacahnya berasal dari baris tabel milik modul ini, bukan dari tabel penghitung modul
//! lain: nomor tiap dokumen unik di tabelnya sendiri, jadi menghitung baris yang sudah ada
//! memberikan urutan yang sama tanpa menyentuh tabel modul lain.

use std::time::Duration;

use laravel::db;

use crate::adaptor::galat::{dari_galat_framework, ke_galat_framework};
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::kontrak::{KunciAtomik, dengan_kunci};

use super::models::{Deposit, Piutang, Tagihan, VirtualAccount};

/// Jenis dokumen yang diberi nomor oleh modul kasir.
#[derive(Clone, Copy)]
pub enum JenisDokumen {
    Tagihan,
    Piutang,
    Deposit,
    VirtualAccount,
}

impl JenisDokumen {
    /// Nama jenis yang juga dipakai kunci atomik.
    fn nama(self) -> &'static str {
        match self {
            Self::Tagihan => "tagihan",
            Self::Piutang => "piutang",
            Self::Deposit => "deposit",
            Self::VirtualAccount => "virtual_account",
        }
    }
}

/// Nomor berikutnya untuk jenis dokumen pada tanggal ini, bentuknya `yymmdd-0001`
/// seperti pola tagihan aplikasi lama. `tanggal` berbentuk YYYY-MM-DD.
pub async fn berikut(jenis: JenisDokumen, tanggal: &str) -> laravel::Result<String> {
    let ymd = tanggal.replace('-', "");
    let ymd = &ymd[2..8];
    let kunci = laravel::resolve::<dyn KunciAtomik>().await?;
    let nama = format!("kasir-nomor-{}-{ymd}", jenis.nama());
    let awalan = format!("{ymd}-");

    dengan_kunci(
        &*kunci,
        &nama,
        Duration::from_secs(10),
        Duration::from_secs(5),
        async move { hitung_lalu_nomor(jenis, &awalan).await },
    )
    .await
    .map_err(ke_galat_framework)
}

/// Hitung baris yang sudah memakai awalan hari ini, lalu naikkan satu.
async fn hitung_lalu_nomor(jenis: JenisDokumen, awalan: &str) -> Result<String, Galat> {
    let pola = format!("{awalan}%");
    let jumlah: i64 = match jenis {
        JenisDokumen::Tagihan => {
            db::query!("SELECT CAST(COUNT(*) AS SIGNED) FROM pembayaran_tagihans WHERE nomor LIKE {pola}")
                .scalar::<i64>()
                .await
        }
        JenisDokumen::Piutang => {
            db::query!("SELECT CAST(COUNT(*) AS SIGNED) FROM pembayaran_piutangs WHERE nomor LIKE {pola}")
                .scalar::<i64>()
                .await
        }
        JenisDokumen::Deposit => {
            db::query!("SELECT CAST(COUNT(*) AS SIGNED) FROM pembayaran_deposits WHERE nomor LIKE {pola}")
                .scalar::<i64>()
                .await
        }
        JenisDokumen::VirtualAccount => {
            db::query!("SELECT CAST(COUNT(*) AS SIGNED) FROM pembayaran_virtual_accounts WHERE nomor LIKE {pola}")
                .scalar::<i64>()
                .await
        }
    }
    .map_err(dari_galat_framework)?
    .unwrap_or(0);

    let urut = jumlah as u64 + 1;
    let nomor = format!("{awalan}{urut:04}");
    pasti_kosong(jenis, &nomor).await?;

    Ok(nomor)
}

/// Jaga bahwa nomor yang baru dihitung memang belum terpakai; penghitung dapat mundur bila
/// baris terhapus.
async fn pasti_kosong(jenis: JenisDokumen, nomor: &str) -> Result<(), Galat> {
    let sudah = match jenis {
        JenisDokumen::Tagihan => Tagihan::query().filter(Tagihan::nomor.eq(nomor)).exists().await,
        JenisDokumen::Piutang => Piutang::query().filter(Piutang::nomor.eq(nomor)).exists().await,
        JenisDokumen::Deposit => Deposit::query().filter(Deposit::nomor.eq(nomor)).exists().await,
        JenisDokumen::VirtualAccount => {
            VirtualAccount::query()
                .filter(VirtualAccount::nomor.eq(nomor))
                .exists()
                .await
        }
    }
    .map_err(dari_galat_framework)?;

    if sudah {
        return Err(Galat::baru(
            JenisGalat::Konflik,
            "Nomor dokumen sudah terpakai; coba lagi.",
        ));
    }
    Ok(())
}
