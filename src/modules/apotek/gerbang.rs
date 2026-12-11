//! Penyedia kontrak [`crate::modules::pendaftaran::GerbangKunjungan`]: gerbang keselamatan
//! obat ditegakkan saat kunjungan difinalkan pendaftaran. `periksa` menghimpun temuan seluruh
//! resep kunjungan tanpa mengubah apa pun; `terapkan` mencatat bypass yang dilewati ke
//! `apotek_audit_bypass` lalu memotong stok resepnya lewat [`super::pengurang`], idempoten —
//! resep yang sudah dipotong tidak dipotong dua kali.
//!
//! Indeks bypass menunjuk daftar temuan gabungan dari `periksa` dengan urutan resep yang
//! sama, sehingga urutannya dibangun ulang dengan cara yang persis sama.

use async_trait::async_trait;
use jiff::civil::Date;
use laravel::container::singleton;
use laravel::model::create;

use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::pendaftaran::domain::Temuan as TemuanKontrak;
use crate::modules::pendaftaran::kontrak::{GerbangKunjungan, KonteksKunjungan, Temuan};

use super::domain::gerbang;
use super::models::{AuditBypass, Resep};
use super::{pengurang, penyusun};

/// Galat aturan gerbang yang menolak finalisasi.
fn galat(pesan: impl Into<String>) -> Galat {
    Galat::baru(JenisGalat::AturanBisnis, pesan)
}

/// Satu resep yang diperiksa beserta hasilnya.
struct Pemeriksaan {
    resep: Resep,
    hasil: gerbang::HasilGerbang,
}

/// Periksa seluruh resep kunjungan ini, urut id resep: daftar temuan gabungan yang diindeks
/// oleh `terapkan`.
async fn periksa_reseps(konteks: &KonteksKunjungan) -> Result<Vec<Pemeriksaan>, Galat> {
    let pulang = konteks
        .tanggal_pulang
        .as_deref()
        .and_then(|teks| teks.get(..10))
        .and_then(|hari| hari.parse::<Date>().ok());
    let reseps: Vec<Resep> = Resep::query()
        .filter(Resep::episode_type.eq("pendaftaran") & Resep::episode_id.eq(konteks.id))
        .order_by(Resep::id)
        .get()
        .await
        .map_err(dari_galat_framework)?;

    let mut pemeriksaan = Vec::with_capacity(reseps.len());
    for resep in reseps {
        let konteks_resep = penyusun::untuk_resep(&resep, pulang)
            .await
            .map_err(dari_galat_framework)?;
        let hasil = gerbang::periksa(&konteks_resep);
        pemeriksaan.push(Pemeriksaan { resep, hasil });
    }

    Ok(pemeriksaan)
}

/// Susun daftar temuan gabungan berurutan resep; indeks global ke (resep ke-i, temuan ke-j).
fn temuan_gabungan(pemeriksaan: &[Pemeriksaan]) -> Vec<TemuanKontrak> {
    let mut gabungan = Vec::new();
    for satu in pemeriksaan {
        for temuan in &satu.hasil.temuan {
            gabungan.push(temuan_ke_kontrak(temuan));
        }
    }
    gabungan
}

/// Peta temuan gerbang apotek menjadi temuan kontrak pendaftaran.
fn temuan_ke_kontrak(temuan: &gerbang::Temuan) -> TemuanKontrak {
    TemuanKontrak {
        jenis: temuan.jenis.nilai().to_owned(),
        kode: temuan.jenis.kode().to_owned(),
        label: temuan.jenis.label().to_owned(),
        pesan: temuan.pesan.clone(),
        context: Some(penyusun::temuan_ke_json(temuan)),
        bisa_dilewati: temuan.jenis.boleh_dilewati(),
    }
}

/// Indeks temuan `periksa` menunjuk resep dan temuan lokalnya; urutan yang sama dengan
/// [`temuan_gabungan`].
fn alamat_temuan(total_lokal: &[usize], indeks: usize) -> Result<(usize, usize), Galat> {
    let mut sisa = indeks;
    for (resep_ke, jumlah) in total_lokal.iter().enumerate() {
        if sisa < *jumlah {
            return Ok((resep_ke, sisa));
        }
        sisa -= jumlah;
    }
    Err(galat("Indeks bypass tidak menunjuk temuan yang sedang diperiksa."))
}

/// Penyedia gerbang kunjungan milik modul apotek.
struct GerbangApotek;

#[async_trait]
impl GerbangKunjungan for GerbangApotek {
    async fn periksa(&self, konteks: &KonteksKunjungan) -> Result<Vec<Temuan>, Galat> {
        let semua = periksa_reseps(konteks).await?;

        Ok(temuan_gabungan(&semua))
    }

    async fn terapkan(
        &self,
        konteks: &KonteksKunjungan,
        temuan_bypass: &[usize],
        alasan_bypass: Option<&str>,
        petugas_id: i64,
    ) -> Result<usize, Galat> {
        let semua = periksa_reseps(konteks).await?;
        let total_lokal: Vec<usize> = semua.iter().map(|satu| satu.hasil.temuan.len()).collect();

        let alasan = alasan_bypass.unwrap_or_default().trim();
        if !temuan_bypass.is_empty() && alasan.chars().count() < 10 {
            return Err(galat("Alasan bypass minimal 10 karakter agar dapat ditelaah."));
        }

        let mut mutasi = 0;
        let mut bypass_resep: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
        for indeks in temuan_bypass {
            let (resep_ke, lokal) = alamat_temuan(&total_lokal, *indeks)?;
            let satu = &semua[resep_ke];
            let temuan = satu
                .hasil
                .temuan
                .get(lokal)
                .ok_or_else(|| galat("Indeks bypass tidak menunjuk temuan yang sedang diperiksa."))?;
            if !temuan.jenis.boleh_dilewati() {
                return Err(galat("Aturan ini tidak dapat dilewati karena menyangkut keselamatan."));
            }
            catat_bypass(satu, temuan, alasan, petugas_id).await?;
            bypass_resep.entry(resep_ke).or_default().push(lokal);
        }

        // Resep yang temuan aktifnya masih memblokir tidak boleh stoknya dipotong; resep yang
        // sudah pernah dipotong tidak dipotong dua kali (idempoten).
        for (resep_ke, satu) in semua.iter().enumerate() {
            let hasil = gerbang::HasilGerbang {
                temuan: satu.hasil.temuan.clone(),
                bypass: bypass_resep.get(&resep_ke).cloned().unwrap_or_default(),
                catatan_bypass: Some(alasan.to_owned()),
            };
            hasil.pastikan_boleh_difinalisasi()?;

            if pengurang::sudah_mempotong("apotek_resep", satu.resep.id)
                .await
                .map_err(dari_galat_framework)?
            {
                continue;
            }
            mutasi += pengurang::serahkan_resep(satu.resep.id, petugas_id)
                .await
                .map_err(dari_galat_framework)?;
        }

        Ok(mutasi)
    }
}

/// Catat satu bypass yang dilewati beserta alasannya pada jejak audit.
async fn catat_bypass(satu: &Pemeriksaan, temuan: &gerbang::Temuan, alasan: &str, petugas: i64) -> Result<(), Galat> {
    create!(AuditBypass {
        episode_ref: penyusun::episode_ref(&satu.resep),
        kode_barang: temuan.nilai_konteks("kode_barang").unwrap_or("").to_owned(),
        nama_barang: temuan.nilai_konteks("nama").unwrap_or("").to_owned(),
        jenis_pelanggaran: temuan.jenis.nilai().to_owned(),
        rincian: penyusun::temuan_ke_json(temuan),
        alasan: alasan.to_owned(),
        disetujui_oleh: Some(petugas),
        disetujui_pada: Some(crate::adaptor::waktu::sekarang()),
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(())
}

/// Daftarkan gerbang kunjungan ke container di bawah kontraknya.
#[singleton(as = dyn GerbangKunjungan)]
async fn gerbang_kunjungan() -> laravel::Result<GerbangApotek> {
    Ok(GerbangApotek)
}
