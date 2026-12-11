//! Pembantu test modul `pendaftaran`: data induk, penyedia status tiruan, gerbang tiruan, dan
//! bentuk awal setiap proses.

use std::collections::BTreeMap;
use std::sync::Arc;

use app::kernel::galat::Galat;
use app::modules::akses::User;
use app::modules::master::{Penjamin, Poli};
use app::modules::pendaftaran::domain::Temuan;
use app::modules::pendaftaran::{GerbangKunjungan, KonteksKunjungan, PenyediaStatusKunjungan, StatusKunjungan};
use app::modules::sdm_payroll::Dokter;
use async_trait::async_trait;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Aplikasi uji; rute modul `pendaftaran` sudah terdaftar lewat konfigurasi aplikasi.
pub fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Id data yang dipakai form pendaftaran.
pub struct DataInduk {
    pub poli: i64,
    pub dokter: i64,
    pub penjamin: i64,
    pub penjamin_bpjs: i64,
    pub kelamin: i64,
}

/// Satu baris data yang dipakai pendaftaran: poli, loketnya, dokter, penjamin, dan pasien.
pub async fn data_induk() -> laravel::Result<DataInduk> {
    let kelamin = create!(app::modules::master::Kelamin {
        nama: "Laki-Laki".to_owned()
    })
    .await?
    .id;

    let poli = create!(Poli {
        nama: "Poli Umum".to_owned(),
        kode: "PU".to_owned(),
        jenis: "Umum".to_owned(),
    })
    .await?
    .id;
    create!(app::modules::pendaftaran::Loket {
        nama: "A".to_owned(),
        poli_id: Some(poli),
    })
    .await?;

    let dokter = create!(Dokter {
        nama: "Dokter Umum".to_owned(),
        nik: "3501000000000001".to_owned(),
        poli: poli.to_string(),
        npwp: "00.000.000.0-000.001".to_owned(),
        tgl_masuk: "2026-01-05".parse::<jiff::civil::Date>().expect("tanggal"),
        kewarganegaraan: "WNI".to_owned(),
    })
    .await?
    .id;

    let penjamin = create!(Penjamin {
        nama: "UMUM".to_owned()
    })
    .await?
    .id;
    let penjamin_bpjs = create!(Penjamin {
        nama: "BPJS Kesehatan".to_owned()
    })
    .await?
    .id;

    Ok(DataInduk {
        poli,
        dokter,
        penjamin,
        penjamin_bpjs,
        kelamin,
    })
}

/// Daftarkan pasien lewat rute modul pasien; kembalikan nomor rekam medisnya.
pub async fn daftarkan_pasien(
    app: &Application,
    pengguna: &User,
    kelamin: i64,
    nama: &str,
    nik: &str,
) -> laravel::Result<String> {
    app.post("/pasien/store")
        .acting_as(pengguna)
        .form(json!({
            "nama": nama,
            "nik": nik,
            "tgl_lahir": "1990-05-17",
            "kelamin": kelamin.to_string(),
        }))
        .await
        .assert_redirect();

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .expect("hitungan");
    Ok(format!("{jumlah:06}"))
}

/// Pasien bernomor rekam medis `no_rm`.
pub async fn pasien(no_rm: &str) -> laravel::Result<app::modules::pasien::Pasien> {
    app::modules::pasien::Pasien::query()
        .filter(app::modules::pasien::Pasien::no_rm.eq(no_rm))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("pasien tidak ada"))
}

/// Isi form pendaftaran kunjungan untuk pasien bernomor id `pasien_id`; tanggalnya hari ini
/// agar papan harian membacanya.
pub fn form_kunjungan(pasien_id: i64, no_rm: &str, induk: &DataInduk, penjamin: Option<i64>) -> Value {
    json!({
        "pasien_id": pasien_id.to_string(),
        "poli_id": induk.poli.to_string(),
        "dokter_id": induk.dokter.to_string(),
        "penjamin_id": penjamin.unwrap_or(induk.penjamin).to_string(),
        "tanggal": app::kernel::waktu::tanggal(app::adaptor::waktu::sekarang())
            .expect("tanggal sah")
            .to_string(),
        "jam": "08:30",
        "pasien_info_nama": "Pasien Pendaftaran",
        "pasien_info_no_rm": no_rm,
    })
}

/// Kunjungan yang sudah tersimpan, dibaca dari database menurut nomor RM.
pub async fn kunjungan(no_rm: &str) -> laravel::Result<app::modules::pendaftaran::Pendaftaran> {
    app::modules::pendaftaran::Pendaftaran::query()
        .filter(app::modules::pendaftaran::Pendaftaran::nomor_rm.eq(no_rm))
        .order_by(app::modules::pendaftaran::Pendaftaran::id.desc())
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("kunjungan tidak ada"))
}

/// Penyedia status kunjungan yang menjawab peta tetap, supaya test mengatur tahapan pasien.
pub struct PenyediaTiruan(pub BTreeMap<String, StatusKunjungan>);

#[async_trait]
impl PenyediaStatusKunjungan for PenyediaTiruan {
    async fn muat(&self, nomor: &[String]) -> Result<BTreeMap<String, StatusKunjungan>, Galat> {
        Ok(nomor
            .iter()
            .map(|n| (n.clone(), self.0.get(n).cloned().unwrap_or_default()))
            .collect())
    }
}

/// Pasang penyedia status tiruan ke aplikasi.
pub async fn pasang_status(app: &Application, peta: BTreeMap<String, StatusKunjungan>) -> laravel::Result<()> {
    app.swap_as(Arc::new(PenyediaTiruan(peta)) as Arc<dyn PenyediaStatusKunjungan>);
    Ok(())
}

/// Status kunjungan sederhana menurut nomor register.
pub fn status(nomor: &str, daftar: i64, perawat: i64, dokter: i64, bidan: i64) -> (String, StatusKunjungan) {
    (
        nomor.to_owned(),
        StatusKunjungan {
            status_daftar: daftar,
            status_perawat: perawat,
            status_dokter: dokter,
            waktu: None,
            status_bidan: bidan,
        },
    )
}

/// Gerbang keselamatan tiruan: temuan tetap dan pencatat panggilan `terapkan`.
pub struct GerbangPalsu {
    pub temuan: Vec<Temuan>,
    /// Indeks temuan yang diminta diterapkan, tercatat di sini.
    pub diterapkan: std::sync::Mutex<Vec<Vec<usize>>>,
}

impl GerbangPalsu {
    pub fn baru(temuan: Vec<Temuan>) -> Self {
        Self {
            temuan,
            diterapkan: std::sync::Mutex::new(Vec::new()),
        }
    }

    pub fn temuan(jenis: &str, label: &str, pesan: &str, bisa_dilewati: bool) -> Temuan {
        Temuan {
            jenis: jenis.to_owned(),
            kode: format!("{}_kode", jenis),
            label: label.to_owned(),
            pesan: pesan.to_owned(),
            context: None,
            bisa_dilewati,
        }
    }
}

#[async_trait]
impl GerbangKunjungan for GerbangPalsu {
    async fn periksa(&self, _konteks: &KonteksKunjungan) -> Result<Vec<Temuan>, Galat> {
        Ok(self.temuan.clone())
    }

    async fn terapkan(
        &self,
        _konteks: &KonteksKunjungan,
        bypass: &[usize],
        _alasan: Option<&str>,
        _petugas: i64,
    ) -> Result<usize, Galat> {
        self.diterapkan.lock().expect("kunci tiruan").push(bypass.to_vec());
        Ok(bypass.len() + 1)
    }
}

/// Pasang gerbang tiruan ke aplikasi.
pub async fn pasang_gerbang(app: &Application, gerbang: GerbangPalsu) -> laravel::Result<Arc<GerbangPalsu>> {
    let gerbang = Arc::new(gerbang);
    app.swap_as(gerbang.clone() as Arc<dyn GerbangKunjungan>);
    Ok(gerbang)
}

/// Akun pegawai berperan tertentu; perannya harus sudah terpasang oleh seeder peran.
pub async fn pengguna_peran(nama_peran: &str, email: &str) -> laravel::Result<User> {
    let id = app::testing::pegawai_dengan_peran(nama_peran, email).await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Pasang seeder lalu buat data induk dan akun admin: bentuk awal setiap test proses.
pub async fn siapkan(email: &str) -> laravel::Result<(DataInduk, User)> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;
    Ok((data_induk().await?, pengguna_peran("Admin", email).await?))
}

/// Kunjungan bernomor register `nomor` di database, untuk peta status tiruan.
pub async fn nomor_register_baru(no_rm: &str) -> laravel::Result<String> {
    Ok(kunjungan(no_rm).await?.nomor_register)
}

/// Isi JSON papan yang ringkas untuk ditegaskan.
pub fn papan_pertama(isi: &Value) -> &Value {
    &isi["data"]["pendaftaran"][0]
}
