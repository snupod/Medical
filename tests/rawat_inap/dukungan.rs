//! Pembantu test modul `rawat_inap`: master rawat inap, kunjungan contoh, dan perekam
//! rekonsiliasi tiruan.

use std::sync::{Arc, Mutex};

use app::kernel::galat::Galat;
use app::modules::akses::User;
use app::modules::pasien::Pasien;
use app::modules::pendaftaran::Pendaftaran;
use app::modules::rawat_inap::domain::TitikRekonsiliasi;
use app::modules::rawat_inap::kontrak::PerekamRekonsiliasi;
use app::modules::rawat_inap::{Admisi, Kamar, Ruangan, TempatTidur};
use async_trait::async_trait;
use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Aplikasi uji; rute modul `rawat_inap` sudah terdaftar lewat konfigurasi aplikasi.
pub fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Master rawat inap: satu ruangan dengan satu kamar dan dua tempat tidur.
pub struct Master {
    pub ruangan: i64,
    pub kamar: i64,
    pub tidur_a: i64,
    pub tidur_b: i64,
    pub kelas: i64,
}

/// Buat ruangan, kamar, dan dua tempat tidur kosong.
pub async fn master_rawat() -> laravel::Result<Master> {
    let ruangan = create!(Ruangan {
        kode: "R01".to_owned(),
        nama: "Melati".to_owned(),
        jenis_ruang: "Reguler".to_owned(),
        kelas: Some(3),
        aktif: true,
    })
    .await?
    .id;
    let kamar = create!(Kamar {
        rawat_inap_ruangan_id: ruangan,
        nama_kamar: "Melati 1".to_owned(),
        kelas: 3,
    })
    .await?
    .id;
    let tidur_a = create!(TempatTidur {
        rawat_inap_kamar_id: kamar,
        nama_tempat_tidur: "01".to_owned(),
        status: "kosong".to_owned(),
        tarif_harian: Some(Decimal::from(150_000)),
    })
    .await?
    .id;
    let tidur_b = create!(TempatTidur {
        rawat_inap_kamar_id: kamar,
        nama_tempat_tidur: "02".to_owned(),
        status: "kosong".to_owned(),
        tarif_harian: Some(Decimal::from(150_000)),
    })
    .await?
    .id;

    Ok(Master {
        ruangan,
        kamar,
        tidur_a,
        tidur_b,
        kelas: 3,
    })
}

/// Pasien dan kunjungan contoh untuk admisi; kembalikan pasien dan kunjungannya.
pub async fn kunjungan_contoh(
    app: &Application,
    pengguna: &User,
    nama: &str,
    nik: &str,
) -> laravel::Result<(Pasien, Pendaftaran)> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;

    let kelamin = create!(app::modules::master::Kelamin {
        nama: "Laki-Laki".to_owned()
    })
    .await?;
    app.post("/pasien/store")
        .acting_as(pengguna)
        .form(json!({
            "nama": nama,
            "nik": nik,
            "tgl_lahir": "1965-01-01",
            "kelamin": kelamin.id.to_string(),
        }))
        .await
        .assert_redirect();

    let pasien = Pasien::query()
        .filter(Pasien::nama.eq(nama))
        .first()
        .await?
        .expect("pasien contoh");

    let poli = create!(app::modules::master::Poli {
        nama: "Poli Rawat".to_owned(),
        kode: "PR".to_owned(),
        jenis: "Umum".to_owned(),
    })
    .await?;
    let kunjungan = create!(Pendaftaran {
        tanggal_kujungan: format!("{} 08:00:00", laravel::now().date()),
        nomor_rm: pasien.no_rm.clone(),
        pasien_id: Some(pasien.id),
        nomor_register: format!("500-01-0800-{}", pasien.no_rm.clone()),
        poli_id: Some(poli.id),
        dokter_id: None,
        Penjamin: None,
        antrian: Some("A-1".to_owned()),
        no_urut: None,
        alasan_batal: None,
        status: Some("1".to_owned()),
        biaya_registrasi: None,
        jenis_kunjungan: None,
        perawatan: Some("rawat_inap".to_owned()),
        tanggal_pulang: None,
        final_hasil_oleh: None,
        final_hasil_tanggal: None,
    })
    .await?;

    Ok((pasien, kunjungan))
}

/// Akun pegawai berperan tertentu; perannya harus sudah terpasang oleh seeder peran.
pub async fn pengguna_peran(nama_peran: &str, email: &str) -> laravel::Result<User> {
    let id = app::testing::pegawai_dengan_peran(nama_peran, email).await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Bentuk awal setiap test proses: seeder, akun admin, dan master rawat inap.
pub async fn siapkan(email: &str) -> laravel::Result<(Master, User)> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;
    Ok((master_rawat().await?, pengguna_peran("Admin", email).await?))
}

/// Admisi bernomor id `id`.
pub async fn admisi(id: i64) -> laravel::Result<Admisi> {
    Admisi::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("admisi hilang"))
}

/// Status tempat tidur bernomor id `id`.
pub async fn status_tidur(id: i64) -> laravel::Result<String> {
    db::query!("SELECT status FROM rawat_inap_tempat_tidurs WHERE id = {id}")
        .scalar()
        .await?
        .ok_or_else(|| laravel::Error::msg("tempat tidur hilang"))
}

/// Satu titik rekonsiliasi terekam perekam tiruan: `(pendaftaran_id, titik, daftar obat
/// (nama, dosis, rute), catatan)`.
pub type TitikTerekam = (i64, TitikRekonsiliasi, Vec<(String, String, String)>, Option<String>);

/// Perekam rekonsiliasi tiruan: menyimpan isi titik dalam memori dan menjawab bacaannya.
pub struct PerekamTiruan {
    /// `(pendaftaran_id, titik, daftar, catatan)` yang direkam.
    pub terekam: Mutex<Vec<TitikTerekam>>,
}

impl PerekamTiruan {
    pub fn baru() -> Self {
        Self {
            terekam: Mutex::new(Vec::new()),
        }
    }

    pub async fn pasang(app: &Application) -> laravel::Result<Arc<Self>> {
        let perekam = Arc::new(Self::baru());
        app.swap_as(perekam.clone() as Arc<dyn PerekamRekonsiliasi>);
        Ok(perekam)
    }
}

#[async_trait]
impl PerekamRekonsiliasi for PerekamTiruan {
    async fn daftar(&self, pendaftaran_id: Option<i64>) -> Result<Value, Galat> {
        let terekam = self.terekam.lock().expect("kunci tiruan");
        let baris: Vec<Value> = terekam
            .iter()
            .filter(|(id, _, _, _)| match pendaftaran_id {
                Some(pilih) => *id == pilih,
                None => true,
            })
            .enumerate()
            .map(|(n, (id, titik, daftar, catatan))| {
                json!({
                    "id": n + 1,
                    "pendaftaran_id": id,
                    "titik": titik.nilai(),
                    "daftar": daftar.iter().map(|(name, dosis, rute)| json!({
                        "name": name, "dosis": dosis, "rute": rute,
                    })).collect::<Vec<Value>>(),
                    "catatan": catatan,
                })
            })
            .collect();

        Ok(json!(baris))
    }

    async fn catat(
        &self,
        pendaftaran_id: i64,
        titik: TitikRekonsiliasi,
        daftar: &[app::modules::rawat_inap::kontrak::ObatRekonsiliasi],
        catatan: Option<&str>,
        _petugas: i64,
    ) -> Result<(), Galat> {
        self.terekam.lock().expect("kunci tiruan").push((
            pendaftaran_id,
            titik,
            daftar
                .iter()
                .map(|o| (o.name.clone(), o.dosis.clone(), o.rute.clone()))
                .collect(),
            catatan.map(str::to_owned),
        ));

        Ok(())
    }
}
