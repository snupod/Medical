//! Aksi pegawai (staff): halaman daftar, tambah, ubah, hapus. Akun penggunanya dibuat dan
//! dihapus bersama barisnya (perilaku lama).

use laravel::db;
use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::pagination::Paginator;
use laravel::validation::invalid;
use serde::Serialize;

use crate::adaptor::waktu::sekarang;
use crate::kernel::waktu::awal_bulan;
use crate::kernel::waktu::tanggal;
use crate::modules::akses::Posker;
use crate::modules::master::wilayah::{self, Tingkat};

use super::akun;
use super::baris::{BARIS_PER_HALAMAN, BarisPegawai, Saringan, pengguna_id, posker_id, wilayah_pegawai};
use super::models::Staff;
use super::unggah;

/// Statistik halaman staff.
#[derive(Serialize)]
#[allow(non_snake_case)]
pub struct Statistik {
    pub totalStaff: i64,
    pub staffBulanIni: i64,
}

/// Halaman daftar staff: terbaru dahulu, `namastatuspegawai`, `namauser`, dan keempat data
/// wilayahnya. Delapan kueri berapa pun banyaknya baris.
pub async fn halaman(saringan: &Saringan) -> laravel::Result<(Paginator<BarisPegawai>, Statistik)> {
    let kata = saringan.search.as_deref().unwrap_or_default().trim();
    let mut daftar = Staff::query()
        .order_by(Staff::created_at.desc())
        .order_by(Staff::id.desc());
    if !kata.is_empty() {
        let pola = format!("%{kata}%");
        daftar = daftar.filter(db::any([
            Staff::nama.like(pola.clone()),
            Staff::nik.like(pola.clone()),
            Staff::telepon.like(pola),
        ]));
    }

    let halaman = daftar.paginate(saringan.per_page.unwrap_or(BARIS_PER_HALAMAN)).await?;
    let baris = halaman.items();
    let posker = posker_id(&kolom(baris, |s| s.status_pegawaian)).await?;
    let pengguna = pengguna_id(&kolom(baris, |s| s.user_id)).await?;
    let wilayah = wilayah_pegawai(
        &kolom(baris, |s| s.provinsi_kode.clone()),
        &kolom(baris, |s| s.kabupaten_kode.clone()),
        &kolom(baris, |s| s.kecamatan_kode.clone()),
        &kolom(baris, |s| s.desa_kode.clone()),
    )
    .await?;
    let isi = halaman.map(|s| BarisPegawai::staff(&s, &posker, &pengguna, &wilayah));

    let awal = awal_bulan(sekarang()).map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    let (total, bulan_ini): (i64, i64) = db::query!(
        "SELECT CAST(COUNT(*) AS SIGNED) AS total,
                CAST(COALESCE(SUM(created_at >= {awal}), 0) AS SIGNED) AS bulan_ini
         FROM staff"
    )
    .select_as()
    .await?
    .into_iter()
    .next()
    .expect("agregat selalu satu baris");

    Ok((
        isi,
        Statistik {
            totalStaff: total,
            staffBulanIni: bulan_ini,
        },
    ))
}

/// Masukan form staff; nama fieldnya sama dengan yang dikirim halaman lama.
#[laravel::input(fills = Staff)]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(max_length(16))]
    #[fill(skip)]
    pub nik: Option<String>,
    #[validate(max_length(20))]
    #[fill(skip)]
    pub npwp: Option<String>,
    #[fill(skip)]
    pub tgl_masuk: Option<jiff::civil::Date>,
    #[validate(exists(Posker::id))]
    pub status_pegawaian: Option<i64>,
    #[validate(max_length(100))]
    pub tempat_lahir: Option<String>,
    pub tanggal_lahir: Option<jiff::civil::Date>,
    pub alamat: Option<String>,
    pub rt: Option<i32>,
    pub rw: Option<i32>,
    pub kode_pos: Option<i32>,
    #[validate(max_length(50))]
    #[fill(skip)]
    pub kewarganegaraan: Option<String>,
    pub seks: Option<String>,
    pub agama: Option<String>,
    pub pendidikan: Option<String>,
    pub goldar: Option<i64>,
    pub pernikahan: Option<String>,
    #[validate(max_length(15))]
    pub telepon: Option<String>,
    pub suku: Option<i32>,
    pub bahasa: Option<i32>,
    pub bangsa: Option<i32>,
    #[validate(image, max_kilobytes(2048))]
    #[fill(skip)]
    pub profile: Option<UploadedFile>,
    #[fill(skip)]
    pub provinsi: Option<String>,
    #[fill(skip)]
    pub kabupaten: Option<String>,
    #[fill(skip)]
    pub kecamatan: Option<String>,
    #[fill(skip)]
    pub desa: Option<String>,
}

/// Masukan atur akses staff: daftar nama izin efektif (`domain.aksi`) yang dicentang.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanAkses {
    #[validate(max_items(300))]
    pub izin: Vec<String>,
}

impl Masukan {
    /// Kode wilayah dari masukan (boleh kode atau id); masukan kosong berarti kosong.
    async fn wilayah(&self) -> laravel::Result<[Option<String>; 4]> {
        Ok([
            kode_tingkat(Tingkat::Provinsi, self.provinsi.clone()).await?,
            kode_tingkat(Tingkat::Kabupaten, self.kabupaten.clone()).await?,
            kode_tingkat(Tingkat::Kecamatan, self.kecamatan.clone()).await?,
            kode_tingkat(Tingkat::Desa, self.desa.clone()).await?,
        ])
    }
}

/// Kode wilayah menurut tingkat; nilai yang tidak dikenal dikembalikan apa adanya seperti lama.
async fn kode_tingkat(tingkat: Tingkat, nilai: Option<String>) -> laravel::Result<Option<String>> {
    match nilai {
        Some(nilai) if !nilai.is_empty() => wilayah::kode(tingkat, &nilai).await,
        _ => Ok(None),
    }
}

/// Tambahkan staff baru bersama akun penggunanya; keduanya satu transaksi (lama: akun bisa yatim
/// bila penyimpanan staff gagal).
pub async fn tambah(input: Masukan) -> laravel::Result<()> {
    let profile = match &input.profile {
        Some(berkas) => Some(unggah::pegawai("staff", berkas).await?),
        None => None,
    };
    let wilayah = input.wilayah().await?;
    let nama = input.nama.clone();
    let lahir = input
        .tanggal_lahir
        .unwrap_or_else(|| tanggal(sekarang()).expect("tanggal sah"));

    db::transaction(async move |_| {
        let pengguna_id = akun::buat(&nama, lahir).await?.id;
        buat_staff(&input, wilayah, profile, Some(pengguna_id)).await?;
        Ok(())
    })
    .await?;

    Ok(())
}

/// Perbarui staff: seluruh field yang dikirim menggantikan nilai lamanya (frontend selalu mengirim
/// semuanya), dan akun penggunanya disinkronkan tanpa mengatur ulang sandi.
pub async fn perbarui(id: i64, input: Masukan) -> laravel::Result<()> {
    let Some(mut staff) = Staff::find(id).await? else {
        invalid!(msg => "Data staff tidak ditemukan.");
    };
    let wilayah = input.wilayah().await?;
    let profile = match &input.profile {
        Some(berkas) => Some(unggah::pegawai("staff", berkas).await?),
        None => None,
    };
    let nama = input.nama.clone();

    db::transaction(async move |_| {
        let pengguna_id = akun::sinkronkan(staff.user_id, &nama, staff.tanggal_lahir).await?;
        let [provinsi, kabupaten, kecamatan, desa] = wilayah;
        staff
            .update()
            .fill(&input)
            .user_id(Some(pengguna_id))
            .provinsi_kode(provinsi)
            .kabupaten_kode(kabupaten)
            .kecamatan_kode(kecamatan)
            .desa_kode(desa)
            .profile(profile.clone())
            .nik(input.nik.clone().unwrap_or_default())
            .npwp(input.npwp.clone().unwrap_or_default())
            .tgl_masuk(
                input
                    .tgl_masuk
                    .unwrap_or_else(|| tanggal(sekarang()).expect("tanggal sah")),
            )
            .kewarganegaraan(input.kewarganegaraan.clone().unwrap_or_default())
            .await?;
        Ok(())
    })
    .await?;

    Ok(())
}

/// Hapus staff beserta akun penggunanya.
pub async fn hapus(id: i64) -> laravel::Result<()> {
    let Some(staff) = Staff::find(id).await? else {
        return Ok(());
    };
    akun::hapus(staff.user_id).await?;
    staff.delete().await?;

    Ok(())
}

/// Buat baris staff dari masukan.
async fn buat_staff(
    input: &Masukan,
    wilayah: [Option<String>; 4],
    profile: Option<String>,
    pengguna_id: Option<i64>,
) -> laravel::Result<Staff> {
    create!(Staff {
        nama: input.nama.clone(),
        profile,
        nik: input.nik.clone().unwrap_or_default(),
        npwp: input.npwp.clone().unwrap_or_default(),
        tgl_masuk: input
            .tgl_masuk
            .unwrap_or_else(|| tanggal(sekarang()).expect("tanggal sah")),
        status_pegawaian: input.status_pegawaian,
        tempat_lahir: input.tempat_lahir.clone(),
        tanggal_lahir: input.tanggal_lahir,
        alamat: input.alamat.clone(),
        rt: input.rt,
        rw: input.rw,
        kode_pos: input.kode_pos,
        kewarganegaraan: input.kewarganegaraan.clone().unwrap_or_default(),
        seks: input.seks.clone(),
        agama: input.agama.clone(),
        pendidikan: input.pendidikan.clone(),
        goldar: input.goldar,
        pernikahan: input.pernikahan.clone(),
        telepon: input.telepon.clone(),
        provinsi_kode: wilayah[0].clone(),
        kabupaten_kode: wilayah[1].clone(),
        kecamatan_kode: wilayah[2].clone(),
        desa_kode: wilayah[3].clone(),
        suku: input.suku,
        bahasa: input.bahasa,
        bangsa: input.bangsa,
        user_id: pengguna_id,
    })
    .await
}

/// Nilai satu kolom dari kumpulan baris, untuk kumpulan kueri batch halaman.
fn kolom<T, F: Fn(&Staff) -> T>(baris: &[Staff], ambil: F) -> Vec<T> {
    baris.iter().map(&ambil).collect()
}
