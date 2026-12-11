//! Bentuk baris dan pilihan bersama halaman pegawai: staff, dokter, perawat. Kunci dan jenis
//! nilainya sama dengan prop yang dibaca halaman lama.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Value, json};

use crate::modules::akses::User;
use crate::modules::master::wilayah::{self, Wilayah};
use crate::modules::master::{Agama, Bahasa, Bangsa, Goldar, Kelamin, Pendidikan, Pernikahan, Suku};

use super::models::{Dokter, DokterJadwal, Perawat, Staff};

/// Pemilik posisi kerja pada baris pegawai (`namastatuspegawai`).
#[derive(Clone, Serialize)]
pub struct Pemilik {
    pub id: i64,
    pub nama: String,
}

/// Akun pengguna pada baris pegawai (`namauser`).
#[derive(Clone, Serialize)]
pub struct Pengguna {
    pub id: i64,
    pub name: String,
}

/// Pilihan posisi kerja untuk form.
pub async fn pilihan_posker() -> laravel::Result<Vec<Pemilik>> {
    Ok(crate::modules::akses::Posker::query()
        .order_by(crate::modules::akses::Posker::nama)
        .get()
        .await?
        .into_iter()
        .map(|p| Pemilik { id: p.id, nama: p.nama })
        .collect())
}

/// Satu baris jadwal pada prop dokter (`jadwals[]`).
#[derive(Clone, Serialize)]
pub struct BarisJadwal {
    pub id: i64,
    pub hari: String,
    pub jam_mulai: Option<String>,
    pub jam_selesai: Option<String>,
    pub kuota: i32,
    pub aktif: bool,
}

impl BarisJadwal {
    pub(crate) fn dari(j: &DokterJadwal) -> Self {
        Self {
            id: j.id,
            hari: j.hari.clone(),
            jam_mulai: j.jam_mulai.map(|t| t.to_string()),
            jam_selesai: j.jam_selesai.map(|t| t.to_string()),
            kuota: j.kuota,
            aktif: j.aktif,
        }
    }
}

/// Satu baris pegawai pada prop halamannya. Kolom id data induk dikirim sebagai bilangan atau teks
/// sesuai kolomnya; frontend memanggil `toString()` atas semuanya.
#[derive(Serialize)]
pub struct BarisPegawai {
    pub id: i64,
    pub nama: String,
    pub profile: Option<String>,
    pub nik: Option<String>,
    pub npwp: Option<String>,
    pub tgl_masuk: Option<String>,
    pub tanggal_lahir: Option<String>,
    pub status_pegawaian: Option<i64>,
    pub namastatuspegawai: Option<Pemilik>,
    pub tempat_lahir: Option<String>,
    pub alamat: Option<String>,
    pub rt: Option<i32>,
    pub rw: Option<i32>,
    pub kode_pos: Option<i32>,
    pub kewarganegaraan: String,
    /// Staff dan perawat `L`/`P`; dokter dikonversi dari id kelamin.
    pub seks: Option<String>,
    pub agama: Option<String>,
    pub pendidikan: Option<String>,
    pub goldar: Option<i64>,
    pub pernikahan: Option<String>,
    pub telepon: Option<String>,
    pub provinsi_kode: Option<String>,
    pub kabupaten_kode: Option<String>,
    pub kecamatan_kode: Option<String>,
    pub desa_kode: Option<String>,
    pub provinsi_data: Option<Wilayah>,
    pub kabupaten_data: Option<Wilayah>,
    pub kecamatan_data: Option<Wilayah>,
    pub desa_data: Option<Wilayah>,
    pub suku: Option<i32>,
    pub bahasa: Option<i32>,
    pub bangsa: Option<i32>,
    pub namauser: Option<Pengguna>,
    /// Dokter dan perawat: 1 belum lengkap, 2 terverifikasi.
    pub verifikasi: Option<i32>,
    /// Hanya dokter.
    pub kode: Option<String>,
    pub kode_satu: Option<String>,
    pub poli: Option<String>,
    pub namapoli: Option<PemilikPoli>,
    pub sip: Option<String>,
    pub exp_spri: Option<String>,
    pub str: Option<String>,
    pub exp_str: Option<String>,
    pub foto: Option<String>,
    pub jadwals: Vec<BarisJadwal>,
}

/// Poli pada baris dokter (`namapoli`).
#[derive(Clone, Serialize)]
pub struct PemilikPoli {
    pub id: i64,
    pub nama: String,
    pub kode: Option<String>,
}

/// Saringan halaman daftar pegawai: `?search=` dan `?per_page=` (bawaan 50 seperti lama).
#[laravel::query]
pub struct Saringan {
    pub search: Option<String>,
    #[validate(min_value(1), max_value(100))]
    pub per_page: Option<u64>,
}

pub const BARIS_PER_HALAMAN: u64 = 50;

/// Kumpulan data induk untuk dropdown form pegawai; pola yang sama dengan form pasien.
pub async fn pilihan_pegawai() -> laravel::Result<Value> {
    macro_rules! daftar {
        ($model:ident) => {
            $model::query()
                .order_by($model::nama)
                .get()
                .await?
                .into_iter()
                .map(|b| json!({ "id": b.id, "nama": b.nama }))
                .collect::<Vec<Value>>()
        };
    }

    Ok(json!({
        "posker": pilihan_posker().await?,
        "provinsi": wilayah::provinsi().await?,
        "kelamin": daftar!(Kelamin),
        "goldar": Goldar::query().order_by(Goldar::nama).get().await?.into_iter().map(|g| json!({ "id": g.id, "nama": g.nama, "rhesus": g.rhesus })).collect::<Vec<Value>>(),
        "pernikahan": daftar!(Pernikahan),
        "agama": daftar!(Agama),
        "pendidikan": daftar!(Pendidikan),
        "suku": daftar!(Suku),
        "bangsa": daftar!(Bangsa),
        "bahasa": daftar!(Bahasa),
    }))
}

/// Peta id posisi kerja → namanya, untuk `namastatuspegawai` halaman pegawai.
pub async fn posker_id(nilai: &[Option<i64>]) -> laravel::Result<BTreeMap<i64, Pemilik>> {
    let ids: Vec<i64> = nilai.iter().flatten().copied().collect();
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    Ok(crate::modules::akses::Posker::query()
        .filter(crate::modules::akses::Posker::id.is_in(&ids))
        .get()
        .await?
        .into_iter()
        .map(|p| (p.id, Pemilik { id: p.id, nama: p.nama }))
        .collect())
}

/// Peta id pengguna → {id, name}, untuk `namauser` halaman pegawai.
pub async fn pengguna_id(nilai: &[Option<i64>]) -> laravel::Result<BTreeMap<i64, Pengguna>> {
    let ids: Vec<i64> = nilai.iter().flatten().copied().collect();
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    Ok(User::query()
        .filter(User::id.is_in(&ids))
        .get()
        .await?
        .into_iter()
        .map(|u| (u.id, Pengguna { id: u.id, name: u.name }))
        .collect())
}

/// Empat peta kode → wilayah untuk halaman pegawai (satu kueri per tingkat, tanpa N+1; lama
/// dokter memakai empat kueri per baris).
pub async fn wilayah_pegawai(
    provinsi: &[Option<String>],
    kabupaten: &[Option<String>],
    kecamatan: &[Option<String>],
    desa: &[Option<String>],
) -> laravel::Result<[std::collections::BTreeMap<String, Wilayah>; 4]> {
    Ok([
        wilayah::kumpulan(wilayah::Tingkat::Provinsi, provinsi.iter().flatten()).await?,
        wilayah::kumpulan(wilayah::Tingkat::Kabupaten, kabupaten.iter().flatten()).await?,
        wilayah::kumpulan(wilayah::Tingkat::Kecamatan, kecamatan.iter().flatten()).await?,
        wilayah::kumpulan(wilayah::Tingkat::Desa, desa.iter().flatten()).await?,
    ])
}

/// Bidang pegawai yang dibaca pembentuk baris; ketiganya punya kolom yang sama. `profile` diisi
/// menurut modelnya: staff dan perawat punya kolomnya, dokter tidak pernah menyimpannya.
trait KiblatPegawai {
    fn id(&self) -> i64;
    fn nama(&self) -> &str;
    fn profile(&self) -> Option<&String>;
    fn nik(&self) -> &str;
    fn npwp(&self) -> &str;
    fn tgl_masuk(&self) -> jiff::civil::Date;
    fn status_pegawaian(&self) -> Option<i64>;
    fn tempat_lahir(&self) -> &Option<String>;
    fn tanggal_lahir(&self) -> &Option<jiff::civil::Date>;
    fn alamat(&self) -> &Option<String>;
    fn rt(&self) -> Option<i32>;
    fn rw(&self) -> Option<i32>;
    fn kode_pos(&self) -> Option<i32>;
    fn kewarganegaraan(&self) -> &str;
    fn seks(&self) -> &Option<String>;
    fn agama(&self) -> &Option<String>;
    fn pendidikan(&self) -> &Option<String>;
    fn goldar(&self) -> Option<i64>;
    fn pernikahan(&self) -> &Option<String>;
    fn telepon(&self) -> &Option<String>;
    fn provinsi_kode(&self) -> &Option<String>;
    fn kabupaten_kode(&self) -> &Option<String>;
    fn kecamatan_kode(&self) -> &Option<String>;
    fn desa_kode(&self) -> &Option<String>;
    fn suku(&self) -> Option<i32>;
    fn bahasa(&self) -> Option<i32>;
    fn bangsa(&self) -> Option<i32>;
    fn user_id(&self) -> Option<i64>;
}
/// Terapkan bidang bersama pada satu model pegawai; `profil` menandai ada-tidaknya kolom foto.
macro_rules! kiblat_pegawai {
    ($model:ident, profil) => {
        impl KiblatPegawai for $model {
            fn id(&self) -> i64 {
                self.id
            }
            fn nama(&self) -> &str {
                &self.nama
            }
            fn profile(&self) -> Option<&String> {
                self.profile.as_ref()
            }
            fn nik(&self) -> &str {
                &self.nik
            }
            fn npwp(&self) -> &str {
                &self.npwp
            }
            fn tgl_masuk(&self) -> jiff::civil::Date {
                self.tgl_masuk
            }
            fn status_pegawaian(&self) -> Option<i64> {
                self.status_pegawaian
            }
            fn tempat_lahir(&self) -> &Option<String> {
                &self.tempat_lahir
            }
            fn tanggal_lahir(&self) -> &Option<jiff::civil::Date> {
                &self.tanggal_lahir
            }
            fn alamat(&self) -> &Option<String> {
                &self.alamat
            }
            fn rt(&self) -> Option<i32> {
                self.rt
            }
            fn rw(&self) -> Option<i32> {
                self.rw
            }
            fn kode_pos(&self) -> Option<i32> {
                self.kode_pos
            }
            fn kewarganegaraan(&self) -> &str {
                &self.kewarganegaraan
            }
            fn seks(&self) -> &Option<String> {
                &self.seks
            }
            fn agama(&self) -> &Option<String> {
                &self.agama
            }
            fn pendidikan(&self) -> &Option<String> {
                &self.pendidikan
            }
            fn goldar(&self) -> Option<i64> {
                self.goldar
            }
            fn pernikahan(&self) -> &Option<String> {
                &self.pernikahan
            }
            fn telepon(&self) -> &Option<String> {
                &self.telepon
            }
            fn provinsi_kode(&self) -> &Option<String> {
                &self.provinsi_kode
            }
            fn kabupaten_kode(&self) -> &Option<String> {
                &self.kabupaten_kode
            }
            fn kecamatan_kode(&self) -> &Option<String> {
                &self.kecamatan_kode
            }
            fn desa_kode(&self) -> &Option<String> {
                &self.desa_kode
            }
            fn suku(&self) -> Option<i32> {
                self.suku
            }
            fn bahasa(&self) -> Option<i32> {
                self.bahasa
            }
            fn bangsa(&self) -> Option<i32> {
                self.bangsa
            }
            fn user_id(&self) -> Option<i64> {
                self.user_id
            }
        }
    };
    ($model:ident, kosong) => {
        impl KiblatPegawai for $model {
            fn id(&self) -> i64 {
                self.id
            }
            fn nama(&self) -> &str {
                &self.nama
            }
            fn profile(&self) -> Option<&String> {
                None
            }
            fn nik(&self) -> &str {
                &self.nik
            }
            fn npwp(&self) -> &str {
                &self.npwp
            }
            fn tgl_masuk(&self) -> jiff::civil::Date {
                self.tgl_masuk
            }
            fn status_pegawaian(&self) -> Option<i64> {
                self.status_pegawaian
            }
            fn tempat_lahir(&self) -> &Option<String> {
                &self.tempat_lahir
            }
            fn tanggal_lahir(&self) -> &Option<jiff::civil::Date> {
                &self.tanggal_lahir
            }
            fn alamat(&self) -> &Option<String> {
                &self.alamat
            }
            fn rt(&self) -> Option<i32> {
                self.rt
            }
            fn rw(&self) -> Option<i32> {
                self.rw
            }
            fn kode_pos(&self) -> Option<i32> {
                self.kode_pos
            }
            fn kewarganegaraan(&self) -> &str {
                &self.kewarganegaraan
            }
            fn seks(&self) -> &Option<String> {
                &self.seks
            }
            fn agama(&self) -> &Option<String> {
                &self.agama
            }
            fn pendidikan(&self) -> &Option<String> {
                &self.pendidikan
            }
            fn goldar(&self) -> Option<i64> {
                self.goldar
            }
            fn pernikahan(&self) -> &Option<String> {
                &self.pernikahan
            }
            fn telepon(&self) -> &Option<String> {
                &self.telepon
            }
            fn provinsi_kode(&self) -> &Option<String> {
                &self.provinsi_kode
            }
            fn kabupaten_kode(&self) -> &Option<String> {
                &self.kabupaten_kode
            }
            fn kecamatan_kode(&self) -> &Option<String> {
                &self.kecamatan_kode
            }
            fn desa_kode(&self) -> &Option<String> {
                &self.desa_kode
            }
            fn suku(&self) -> Option<i32> {
                self.suku
            }
            fn bahasa(&self) -> Option<i32> {
                self.bahasa
            }
            fn bangsa(&self) -> Option<i32> {
                self.bangsa
            }
            fn user_id(&self) -> Option<i64> {
                self.user_id
            }
        }
    };
}

kiblat_pegawai!(Staff, profil);
kiblat_pegawai!(Perawat, profil);
// Foto dokter tidak pernah tersimpan di aplikasi lama, jadi selalu kosong.
kiblat_pegawai!(Dokter, kosong);
impl BarisPegawai {
    /// Baris pegawai manapun (staff, perawat, atau dokter); bidang khusus dokter diatur setelahnya.
    fn pegawai(
        p: &impl KiblatPegawai,
        posker: &BTreeMap<i64, Pemilik>,
        pengguna: &BTreeMap<i64, Pengguna>,
        wilayah: &[BTreeMap<String, Wilayah>],
    ) -> Self {
        let data = |kode: &Option<String>, peta: &BTreeMap<String, Wilayah>| {
            kode.as_deref().and_then(|kode| peta.get(kode)).cloned()
        };
        Self {
            namauser: p.user_id().and_then(|id| pengguna.get(&id)).cloned(),
            namastatuspegawai: p.status_pegawaian().and_then(|id| posker.get(&id)).cloned(),
            provinsi_data: data(p.provinsi_kode(), &wilayah[0]),
            kabupaten_data: data(p.kabupaten_kode(), &wilayah[1]),
            kecamatan_data: data(p.kecamatan_kode(), &wilayah[2]),
            desa_data: data(p.desa_kode(), &wilayah[3]),
            tgl_masuk: Some(p.tgl_masuk().to_string()),
            tanggal_lahir: p.tanggal_lahir().map(|t| t.to_string()),
            verifikasi: None,
            kode: None,
            kode_satu: None,
            poli: None,
            namapoli: None,
            sip: None,
            exp_spri: None,
            str: None,
            exp_str: None,
            foto: None,
            jadwals: Vec::new(),
            id: p.id(),
            nama: p.nama().to_owned(),
            profile: p.profile().cloned(),
            nik: Some(p.nik().to_owned()),
            npwp: Some(p.npwp().to_owned()),
            status_pegawaian: p.status_pegawaian(),
            tempat_lahir: p.tempat_lahir().clone(),
            alamat: p.alamat().clone(),
            rt: p.rt(),
            rw: p.rw(),
            kode_pos: p.kode_pos(),
            kewarganegaraan: p.kewarganegaraan().to_owned(),
            seks: p.seks().clone(),
            agama: p.agama().clone(),
            pendidikan: p.pendidikan().clone(),
            goldar: p.goldar(),
            pernikahan: p.pernikahan().clone(),
            telepon: p.telepon().clone(),
            provinsi_kode: p.provinsi_kode().clone(),
            kabupaten_kode: p.kabupaten_kode().clone(),
            kecamatan_kode: p.kecamatan_kode().clone(),
            desa_kode: p.desa_kode().clone(),
            suku: p.suku(),
            bahasa: p.bahasa(),
            bangsa: p.bangsa(),
        }
    }

    /// Baris staff.
    pub fn staff(
        s: &Staff,
        posker: &BTreeMap<i64, Pemilik>,
        pengguna: &BTreeMap<i64, Pengguna>,
        wilayah: &[BTreeMap<String, Wilayah>],
    ) -> Self {
        Self::pegawai(s, posker, pengguna, wilayah)
    }

    /// Baris perawat: bidang yang sama dengan staff ditambah status verifikasinya.
    pub fn perawat(
        p: &Perawat,
        posker: &BTreeMap<i64, Pemilik>,
        pengguna: &BTreeMap<i64, Pengguna>,
        wilayah: &[BTreeMap<String, Wilayah>],
    ) -> Self {
        let mut baris = Self::pegawai(p, posker, pengguna, wilayah);
        baris.verifikasi = p.verifikasi;
        baris
    }

    /// Baris dokter: bidang yang sama dengan staff ditambah kode, poli, SIP/STR, dan jadwalnya.
    pub fn dokter(
        d: &Dokter,
        posker: &BTreeMap<i64, Pemilik>,
        pengguna: &BTreeMap<i64, Pengguna>,
        poli: &BTreeMap<i64, PemilikPoli>,
        jadwal: Vec<BarisJadwal>,
        wilayah: &[BTreeMap<String, Wilayah>],
    ) -> Self {
        let mut baris = Self::pegawai(d, posker, pengguna, wilayah);
        baris.verifikasi = d.verifikasi;
        baris.kode = d.kode.clone();
        baris.kode_satu = d.kode_satu.clone();
        baris.poli = Some(d.poli.clone());
        baris.namapoli = d.poli.parse::<i64>().ok().and_then(|id| poli.get(&id)).cloned();
        baris.sip = d.sip.clone();
        baris.exp_spri = d.exp_spri.clone();
        baris.str = d.str.clone();
        baris.exp_str = d.exp_str.clone();
        baris.jadwals = jadwal;
        baris
    }
}
