//! Aksi perawat: halaman daftar, tambah, ubah, hapus, dan verifikasi (pendidikan dan pelatihan).
//! Polanya sama dengan staff; akun penggunanya ikut dibuat dan dihapus (lama: tautan akunnya tidak
//! pernah tersimpan, kini seperti staff).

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
use super::models::{Perawat, PerawatPelatihan, PerawatPendidikan};
use super::unggah;

/// Statistik halaman perawat.
#[derive(Serialize)]
#[allow(non_snake_case)]
pub struct Statistik {
    pub totalPerawat: i64,
    pub perawatVerifikasi: i64,
    pub perawatBelumVerifikasi: i64,
    pub perawatBulanIni: i64,
}

/// Halaman daftar perawat: terbaru dahulu, `namastatuspegawai`, `namauser`, data wilayah.
pub async fn halaman(saringan: &Saringan) -> laravel::Result<(Paginator<BarisPegawai>, Statistik)> {
    let kata = saringan.search.as_deref().unwrap_or_default().trim();
    let mut daftar = Perawat::query()
        .order_by(Perawat::created_at.desc())
        .order_by(Perawat::id.desc());
    if !kata.is_empty() {
        let pola = format!("%{kata}%");
        daftar = daftar.filter(db::any([
            Perawat::nama.like(pola.clone()),
            Perawat::nik.like(pola.clone()),
            Perawat::telepon.like(pola),
        ]));
    }

    let halaman = daftar.paginate(saringan.per_page.unwrap_or(BARIS_PER_HALAMAN)).await?;
    let baris = halaman.items();
    let posker = posker_id(&kolom(baris, |p| p.status_pegawaian)).await?;
    let pengguna = pengguna_id(&kolom(baris, |p| p.user_id)).await?;
    let wilayah = wilayah_pegawai(
        &kolom(baris, |p| p.provinsi_kode.clone()),
        &kolom(baris, |p| p.kabupaten_kode.clone()),
        &kolom(baris, |p| p.kecamatan_kode.clone()),
        &kolom(baris, |p| p.desa_kode.clone()),
    )
    .await?;
    let isi = halaman.map(|p| BarisPegawai::perawat(&p, &posker, &pengguna, &wilayah));

    let awal = awal_bulan(sekarang()).map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    let statistik: (i64, i64, i64, i64) = db::query!(
        "SELECT CAST(COUNT(*) AS SIGNED) AS total,
                CAST(COALESCE(SUM(verifikasi = 2), 0) AS SIGNED) AS terverifikasi,
                CAST(COALESCE(SUM(verifikasi = 1), 0) AS SIGNED) AS belum,
                CAST(COALESCE(SUM(created_at >= {awal}), 0) AS SIGNED) AS bulan_ini
         FROM perawats"
    )
    .select_as()
    .await?
    .into_iter()
    .next()
    .expect("agregat selalu satu baris");

    Ok((
        isi,
        Statistik {
            totalPerawat: statistik.0,
            perawatVerifikasi: statistik.1,
            perawatBelumVerifikasi: statistik.2,
            perawatBulanIni: statistik.3,
        },
    ))
}

/// Masukan form perawat; pola yang sama dengan form staff.
#[laravel::input(fills = Perawat)]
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

impl Masukan {
    async fn wilayah(&self) -> laravel::Result<[Option<String>; 4]> {
        Ok([
            kode_tingkat(Tingkat::Provinsi, self.provinsi.clone()).await?,
            kode_tingkat(Tingkat::Kabupaten, self.kabupaten.clone()).await?,
            kode_tingkat(Tingkat::Kecamatan, self.kecamatan.clone()).await?,
            kode_tingkat(Tingkat::Desa, self.desa.clone()).await?,
        ])
    }
}

async fn kode_tingkat(tingkat: Tingkat, nilai: Option<String>) -> laravel::Result<Option<String>> {
    match nilai {
        Some(nilai) if !nilai.is_empty() => wilayah::kode(tingkat, &nilai).await,
        _ => Ok(None),
    }
}

/// Tambahkan perawat baru bersama akunnya; satu transaksi.
pub async fn tambah(input: Masukan) -> laravel::Result<()> {
    let profile = match &input.profile {
        Some(berkas) => Some(unggah::pegawai("perawat", berkas).await?),
        None => None,
    };
    let wilayah = input.wilayah().await?;
    let nama = input.nama.clone();
    let lahir = input
        .tanggal_lahir
        .unwrap_or_else(|| tanggal(sekarang()).expect("tanggal sah"));

    db::transaction(async move |_| {
        let pengguna_id = akun::buat(&nama, lahir).await?.id;
        let mut perawat = buat_perawat(&input, wilayah, profile).await?;
        perawat.update().user_id(Some(pengguna_id)).await?;
        Ok(())
    })
    .await?;

    Ok(())
}

/// Perbarui perawat dan sinkronkan akunnya tanpa mengatur ulang sandi.
pub async fn perbarui(id: i64, input: Masukan) -> laravel::Result<()> {
    let Some(mut perawat) = Perawat::find(id).await? else {
        invalid!(msg => "Data perawat tidak ditemukan.");
    };
    let wilayah = input.wilayah().await?;
    let profile = match &input.profile {
        Some(berkas) => Some(unggah::pegawai("perawat", berkas).await?),
        None => None,
    };
    let nama = input.nama.clone();

    db::transaction(async move |_| {
        let pengguna_id = akun::sinkronkan(perawat.user_id, &nama, perawat.tanggal_lahir).await?;
        let [provinsi, kabupaten, kecamatan, desa] = wilayah;
        perawat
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

/// Hapus perawat beserta akunnya.
pub async fn hapus(id: i64) -> laravel::Result<()> {
    let Some(perawat) = Perawat::find(id).await? else {
        return Ok(());
    };
    akun::hapus(perawat.user_id).await?;
    perawat.delete().await?;

    Ok(())
}

/// Masukan verifikasi perawat: larik pendidikan dan pelatihan, sama dengan dokter.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanVerifikasi {
    #[validate(required, exists(Perawat::id))]
    pub perawat_id: i64,
    #[validate(max_items(100))]
    #[serde(rename = "pendidikans")]
    pub riwayat_pendidikan: Option<Vec<ItemPendidikan>>,
    #[validate(max_items(100))]
    pub pelatihans: Option<Vec<ItemPelatihan>>,
}

#[laravel::input]
#[validate(anyone)]
pub struct ItemPendidikan {
    #[validate(required, max_length(100))]
    pub jenjang: String,
    pub institusi: Option<String>,
    pub tahun_lulus: Option<String>,
    pub nomor_ijazah: Option<String>,
    #[validate(mimes("pdf"), extensions("jpg", "jpeg", "png"), max_kilobytes(4096))]
    pub file_ijazah: Option<UploadedFile>,
}

#[laravel::input]
#[validate(anyone)]
pub struct ItemPelatihan {
    #[validate(required, max_length(255))]
    pub nama_pelatihan: String,
    pub penyelenggara: Option<String>,
    pub tanggal_mulai: Option<jiff::civil::Date>,
    pub tanggal_selesai: Option<jiff::civil::Date>,
    pub nomor_sertifikat: Option<String>,
    #[validate(mimes("pdf"), extensions("jpg", "jpeg", "png"), max_kilobytes(4096))]
    pub file_sertifikat: Option<UploadedFile>,
}

/// Verifikasi perawat: pendidikan dan pelatihannya ditambahkan (lama: daftar ulang menambah
/// duplikat), lalu statusnya jadi terverifikasi.
pub async fn verifikasi(input: MasukanVerifikasi) -> laravel::Result<()> {
    let Some(mut perawat) = Perawat::find(input.perawat_id).await? else {
        invalid!(msg => "Data perawat tidak ditemukan.");
    };

    for item in input.riwayat_pendidikan.unwrap_or_default() {
        let berkas = match &item.file_ijazah {
            Some(berkas) => Some(unggah::dokumen("perawat/ijazah", berkas).await?),
            None => None,
        };
        create!(PerawatPendidikan {
            perawat_id: perawat.id,
            jenjang: item.jenjang,
            institusi: item.institusi,
            tahun_lulus: item.tahun_lulus,
            nomor_ijazah: item.nomor_ijazah,
            file_ijazah: berkas,
        })
        .await?;
    }
    for item in input.pelatihans.unwrap_or_default() {
        let berkas = match &item.file_sertifikat {
            Some(berkas) => Some(unggah::dokumen("perawat/sertifikat", berkas).await?),
            None => None,
        };
        create!(PerawatPelatihan {
            perawat_id: perawat.id,
            nama_pelatihan: item.nama_pelatihan,
            penyelenggara: item.penyelenggara,
            tanggal_mulai: item.tanggal_mulai,
            tanggal_selesai: item.tanggal_selesai,
            nomor_sertifikat: item.nomor_sertifikat,
            file_sertifikat: berkas,
        })
        .await?;
    }

    perawat.update().verifikasi(Some(2)).await?;

    Ok(())
}

async fn buat_perawat(
    input: &Masukan,
    wilayah: [Option<String>; 4],
    profile: Option<String>,
) -> laravel::Result<Perawat> {
    create!(Perawat {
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
        verifikasi: Some(1),
        user_id: None,
    })
    .await
}

fn kolom<T, F: Fn(&Perawat) -> T>(baris: &[Perawat], ambil: F) -> Vec<T> {
    baris.iter().map(&ambil).collect()
}
