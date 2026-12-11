//! Pembantu test modul `pasien`: data induk, wilayah contoh, isi form, dan pembacaan baris.

use app::modules::akses::User;
use app::modules::master::{
    Agama, Asuransi, Bahasa, Bangsa, Desa, Goldar, Kabupaten, Kecamatan, Kelamin, Pekerjaan, Pendidikan, Pernikahan,
    Provinsi, Suku,
};
use app::modules::pasien::Pasien;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Id data induk yang dipakai form pasien.
#[derive(Clone, Copy)]
pub struct DataInduk {
    pub kelamin: i64,
    pub goldar: i64,
    pub pernikahan: i64,
    pub agama: i64,
    pub pendidikan: i64,
    pub pekerjaan: i64,
    pub suku: i64,
    pub bangsa: i64,
    pub bahasa: i64,
    pub asuransi: i64,
}

/// Satu baris di setiap tabel data induk yang dipakai form pasien.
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

    let asuransi = create!(Asuransi {
        nama: "BPJS".to_owned(),
        jenis_asuransi: "JKN".to_owned(),
        verif_pasien: "ya".to_owned(),
        filter_obat: "semua".to_owned(),
        tanggal_mulai: "2026-01-01".parse::<jiff::civil::Date>().expect("tanggal"),
        tanggal_akhir: "2026-12-31".parse::<jiff::civil::Date>().expect("tanggal"),
    })
    .await?
    .id;
    let goldar = create!(Goldar {
        nama: "A".to_owned(),
        rhesus: "positif".to_owned(),
    })
    .await?
    .id;

    Ok(DataInduk {
        kelamin: buat!(Kelamin, "Laki-Laki"),
        goldar,
        pernikahan: buat!(Pernikahan, "Menikah"),
        agama: buat!(Agama, "Islam"),
        pendidikan: buat!(Pendidikan, "SMA"),
        pekerjaan: buat!(Pekerjaan, "Swasta"),
        suku: buat!(Suku, "Jawa"),
        bangsa: buat!(Bangsa, "Indonesia"),
        bahasa: buat!(Bahasa, "Indonesia"),
        asuransi,
    })
}

/// Wilayah contoh: satu provinsi, kabupaten/kota, kecamatan, dan desa, beserta id-nya.
pub struct Wilayah {
    pub provinsi_id: i64,
    pub kabupaten_id: i64,
    pub kecamatan_id: i64,
    pub desa_id: i64,
}

/// Buat wilayah contoh (Jawa Timur → Sidoarjo → Sidoarjo → Bulang).
pub async fn wilayah() -> laravel::Result<Wilayah> {
    let provinsi = create!(Provinsi {
        code: "32".to_owned(),
        name: "Jawa Timur".to_owned(),
        meta: None
    })
    .await?;
    let kabupaten = create!(Kabupaten {
        code: "3215".to_owned(),
        province_code: "32".to_owned(),
        name: "Sidoarjo".to_owned(),
        meta: None,
    })
    .await?;
    let kecamatan = create!(Kecamatan {
        code: "3215010".to_owned(),
        city_code: "3215".to_owned(),
        name: "Sidoarjo".to_owned(),
        meta: None,
    })
    .await?;
    let desa = create!(Desa {
        code: "3215010001".to_owned(),
        district_code: "3215010".to_owned(),
        name: "Bulang".to_owned(),
        meta: None,
    })
    .await?;

    Ok(Wilayah {
        provinsi_id: provinsi.id,
        kabupaten_id: kabupaten.id,
        kecamatan_id: kecamatan.id,
        desa_id: desa.id,
    })
}

/// Isi form pendaftaran pasien baru; pilihannya diambil dari `induk`.
pub fn form_baru(nama: &str, nik: &str, induk: &DataInduk) -> Value {
    json!({
        "nama": nama,
        "nik": nik,
        "tgl_lahir": "1990-05-17",
        "kelamin": induk.kelamin.to_string(),
        "telepon": "081234567890",
        "alamat": "Jl. Merdeka No. 1",
        "goldar": induk.goldar.to_string(),
        "pernikahan": induk.pernikahan.to_string(),
    })
}

/// Isi form verifikasi yang melengkapi seluruh data wajib pasien `no_rm`. Wilayah dikirim sebagai
/// nomor id, seperti pilihan pada halaman lama.
pub fn form_lengkap(no_rm: &str, induk: &DataInduk, wilayah: &Wilayah) -> Value {
    json!({
        "nomor_rm": no_rm,
        "nama": "Budi Santoso",
        "nik": "3515171705900001",
        "tempat_lahir": "Sidoarjo",
        "tanggal_lahir": "1990-05-17",
        "provinsi": wilayah.provinsi_id.to_string(),
        "kabupaten": wilayah.kabupaten_id.to_string(),
        "kecamatan": wilayah.kecamatan_id.to_string(),
        "desa": wilayah.desa_id.to_string(),
        "rt": "003",
        "rw": "005",
        "kode_pos": "61212",
        "alamat": "Jl. Merdeka No. 1",
        "noka": "0001234567890",
        "noihs": "1000123456789",
        "jenis_kartu": "PBI JKN",
        "kelas": "Kelas III",
        "provide": "Puskesmas Sidoarjo",
        "kodeprovide": "1234567",
        "hubungan_keluarga": "Peserta",
        "tgl_exp_bpjs": "2027-01-31",
        "seks": induk.kelamin.to_string(),
        "goldar": induk.goldar.to_string(),
        "pernikahan": induk.pernikahan.to_string(),
        "kewarganegaraan": "WNI",
        "agama": induk.agama.to_string(),
        "pendidikan": induk.pendidikan.to_string(),
        "status_kerja": induk.pekerjaan.to_string(),
        "telepon": "081234567890",
        "suku": induk.suku.to_string(),
        "bangsa": induk.bangsa.to_string(),
        "bahasa": induk.bahasa.to_string(),
        "penjamin_2": "",
        "penjamin_2_info": "",
        "penjamin_3": "",
        "penjamin_3_info": "",
        "aktif_penjamin_2": "0",
        "aktif_penjamin_3": "0",
        "pst_prol": "",
        "pst_prb": "",
    })
}

/// Daftarkan satu pasien lewat rute; kembalikan nomor rekam medisnya.
pub async fn daftarkan(
    app: &Application,
    pengguna: &User,
    induk: &DataInduk,
    nama: &str,
    nik: &str,
) -> laravel::Result<String> {
    app.post("/pasien/store")
        .acting_as(pengguna)
        .form(form_baru(nama, nik, induk))
        .await
        .assert_redirect();

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .expect("hitungan ada");
    Ok(format!("{jumlah:06}"))
}

/// Pasien bernomor rekam medis `no_rm`.
pub async fn pasien(no_rm: &str) -> laravel::Result<Pasien> {
    Pasien::query()
        .filter(Pasien::no_rm.eq(no_rm))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("pasien tidak ada"))
}

/// Akun pegawai berperan tertentu; perannya harus sudah terpasang oleh seeder peran.
pub async fn pengguna_peran(nama_peran: &str, email: &str) -> laravel::Result<User> {
    let id = app::testing::pegawai_dengan_peran(nama_peran, email).await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Pasang seeder lalu buat data induk dan akun admin: bentuk awal setiap test proses pasien.
pub async fn siapkan(email: &str) -> laravel::Result<(DataInduk, User)> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;
    Ok((data_induk().await?, pengguna_peran("Admin", email).await?))
}

/// Lengkapi data pasien `no_rm` dengan seluruh data wajib lewat rute verifikasi.
pub async fn lengkapi(
    app: &Application,
    pengguna: &User,
    induk: &DataInduk,
    wilayah: &Wilayah,
    no_rm: &str,
) -> laravel::Result<()> {
    app.post("/pasien/verifikasi")
        .acting_as(pengguna)
        .form(form_lengkap(no_rm, induk, wilayah))
        .await
        .assert_redirect();

    Ok(())
}
