//! Pembantu test modul `sdm_payroll`: pengguna berizin, data induk, wilayah, dan posker.

use app::modules::akses::{Posker, User};
use app::modules::master::{
    Agama, Bahasa, Bangsa, Desa, Goldar, Kabupaten, Kecamatan, Kelamin, Pendidikan, Pernikahan, Poli, Provinsi, Suku,
};
use app::modules::sdm_payroll::JabatanSdm;
use laravel::model::create;
use laravel::testing::prelude::*;

/// Id data induk dan wilayah yang dipakai form pegawai.
#[derive(Clone, Copy)]
#[allow(dead_code)]
pub struct DataInduk {
    pub posker: i64,
    pub posker_perawat: i64,
    pub kelamin: i64,
    pub goldar: i64,
    pub pernikahan: i64,
    pub agama: i64,
    pub pendidikan: i64,
    pub suku: i64,
    pub bangsa: i64,
    pub bahasa: i64,
    pub jabatan: i64,
    pub poli: i64,
    pub provinsi: i64,
    pub kabupaten: i64,
    pub kecamatan: i64,
    pub desa: i64,
}

/// Satu baris data induk yang diperlukan form pegawai, beserta wilayah contohnya.
/// Satu baris data induk yang diperlukan form pegawai, beserta wilayah contohnya.
pub async fn data_induk() -> laravel::Result<DataInduk> {
    macro_rules! buat {
        ($model:ident, $nama:literal) => {
            create!($model {
                nama: $nama.to_owned()
            })
            .await?
            .id
        };
    }
    let goldar = create!(Goldar {
        nama: "A".to_owned(),
        rhesus: "positif".to_owned(),
    })
    .await?
    .id;
    let jabatan = create!(JabatanSdm {
        nama: "Perawat Senior".to_owned()
    })
    .await?
    .id;

    Ok(DataInduk {
        posker: buat_posker("Dokter").await?,
        posker_perawat: buat_posker("Perawat").await?,
        kelamin: buat!(Kelamin, "Laki-Laki"),
        goldar,
        pernikahan: buat!(Pernikahan, "Menikah"),
        agama: buat!(Agama, "Islam"),
        pendidikan: buat!(Pendidikan, "S1"),
        suku: buat!(Suku, "Jawa"),
        bangsa: buat!(Bangsa, "Indonesia"),
        bahasa: buat!(Bahasa, "Indonesia"),
        jabatan,
        poli: poli_induk().await?,
        provinsi: provinsi_induk().await?.id,
        kabupaten: kabupaten_induk().await?.id,
        kecamatan: kecamatan_induk().await?.id,
        desa: desa_induk().await?.id,
    })
}

/// Poli contoh untuk dokter.
async fn poli_induk() -> laravel::Result<i64> {
    Ok(create!(Poli {
        nama: "Poli Umum".to_owned(),
        kode: "UMUM".to_owned(),
        jenis: "rawat_jalan".to_owned(),
    })
    .await?
    .id)
}

/// Provinsi contoh.
async fn provinsi_induk() -> laravel::Result<Provinsi> {
    create!(Provinsi {
        code: "32".to_owned(),
        name: "Jawa Timur".to_owned(),
        meta: None,
    })
    .await
}

/// Kabupaten contoh di Jawa Timur.
async fn kabupaten_induk() -> laravel::Result<Kabupaten> {
    create!(Kabupaten {
        code: "3215".to_owned(),
        province_code: "32".to_owned(),
        name: "Sidoarjo".to_owned(),
        meta: None,
    })
    .await
}

/// Kecamatan contoh di Sidoarjo.
async fn kecamatan_induk() -> laravel::Result<Kecamatan> {
    create!(Kecamatan {
        code: "3215010".to_owned(),
        city_code: "3215".to_owned(),
        name: "Sidoarjo".to_owned(),
        meta: None,
    })
    .await
}

/// Desa contoh di kecamatan Sidoarjo.
async fn desa_induk() -> laravel::Result<Desa> {
    create!(Desa {
        code: "3215010001".to_owned(),
        district_code: "3215010".to_owned(),
        name: "Bulang".to_owned(),
        meta: None,
    })
    .await
}

/// Posisi kerja bernama `nama` (peran pegawai datang darinya).
pub async fn buat_posker(nama: &str) -> laravel::Result<i64> {
    Ok(create!(Posker { nama: nama.to_owned() }).await?.id)
}

/// Akun admin; perannya harus sudah terpasang oleh seeder peran.
pub async fn pengguna_peran(nama_peran: &str, email: &str) -> laravel::Result<User> {
    let id = app::testing::pegawai_dengan_peran(nama_peran, email).await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Pasang seeder lalu buat akun admin dan data induk: bentuk awal test pegawai.
pub async fn siapkan(email: &str) -> laravel::Result<(DataInduk, User)> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;
    let pengguna = pengguna_peran("Administrasi_sdm", email).await?;
    Ok((data_induk().await?, pengguna))
}

/// Akun admin tanpa data induk (untuk payroll dan residensi yang tidak memakai form pegawai).
#[allow(dead_code)]
pub async fn siapkan_tanpa_induk(email: &str) -> laravel::Result<User> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;
    pengguna_peran("Admin", email).await
}

/// Daftarkan satu dokter lewat rute dan kembalikan barisnya.
pub async fn daftarkan_dokter(
    app: &Application,
    pengguna: &User,
    induk: &DataInduk,
    nama: &str,
    kode: &str,
) -> laravel::Result<app::modules::sdm_payroll::Dokter> {
    app.post("/sdm/dokter")
        .acting_as(pengguna)
        .form(form_dokter(nama, kode, induk))
        .await
        .assert_redirect();

    app::modules::sdm_payroll::Dokter::query()
        .filter(app::modules::sdm_payroll::Dokter::kode.eq(kode))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("dokter tidak ada"))
}

/// Isi form staff lengkap; wilayah dikirim sebagai kode seperti dropdown halaman lama.
pub fn form_staff(nama: &str, induk: &DataInduk) -> serde_json::Value {
    serde_json::json!({
        "nama": nama,
        "nik": "3515171705900001",
        "npwp": "1234567890",
        "tgl_masuk": "2026-01-05",
        "status_pegawaian": induk.posker.to_string(),
        "provinsi": "32",
        "kabupaten": "3215",
        "kecamatan": "3215010",
        "desa": "3215010001",
        "rt": "003",
        "rw": "005",
        "kode_pos": "61212",
        "alamat": "Jl. Merdeka No. 1",
        "seks": "L",
        "goldar": induk.goldar.to_string(),
        "pernikahan": induk.pernikahan.to_string(),
        "agama": induk.agama.to_string(),
        "pendidikan": induk.pendidikan.to_string(),
        "suku": induk.suku.to_string(),
        "bangsa": induk.bangsa.to_string(),
        "bahasa": induk.bahasa.to_string(),
        "kewarganegaraan": "Indonesia",
        "telepon": "081234567890",
        "tempat_lahir": "Sidoarjo",
        "tanggal_lahir": "1990-05-17",
    })
}

/// Isi form dokter; `seks` dikirim sebagai id kelamin seperti halaman lama.
/// Isi form dokter; dipakai berkas test dokter.
pub fn form_dokter(nama: &str, kode: &str, induk: &DataInduk) -> serde_json::Value {
    let mut isi = form_staff(nama, induk);
    isi["kode"] = serde_json::json!(kode);
    isi["kode_satu"] = serde_json::json!("100012345678");
    isi["poli"] = serde_json::json!(induk.poli.to_string());
    isi["sip"] = serde_json::json!("445/123/2026");
    isi["str"] = serde_json::json!("PA1234567");
    isi["exp_str"] = serde_json::json!("2027-12-31");
    isi["exp_spri"] = serde_json::json!("2027-06-30");
    isi["seks"] = serde_json::json!(induk.kelamin.to_string());
    isi
}

/// Nama akun bawaan dari nama pegawai: spasi menjadi garis bawah, huruf kecil.
pub fn identitas(nama: &str) -> String {
    nama.to_lowercase().replace(' ', "_")
}

/// Surel akun bawaan dari nama pegawai.
pub fn surel(nama: &str) -> String {
    format!("{}@dolphinhealthtech.co.id", identitas(nama))
}

/// Baris staff pertama bernama `nama`.
pub async fn staff_dengan_nama(nama: &str) -> laravel::Result<(app::modules::sdm_payroll::Staff, i64)> {
    let staff = app::modules::sdm_payroll::Staff::query()
        .filter(app::modules::sdm_payroll::Staff::nama.eq(nama))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("staff tidak ada"))?;
    let id_akun = staff.user_id.unwrap_or(0);
    Ok((staff, id_akun))
}
