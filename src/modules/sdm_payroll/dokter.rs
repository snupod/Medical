//! Aksi dokter: halaman daftar, tambah, ubah, hapus, dan verifikasi (pendidikan dan pelatihan).
//! Foto dokter diterima tetapi kolomnya tidak ada di aplikasi lama, sehingga tidak tersimpan.

use std::collections::BTreeMap;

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
use crate::modules::master::Poli;
use crate::modules::master::wilayah::{self, Tingkat};

use super::akun;
use super::baris::{
    self, BARIS_PER_HALAMAN, BarisJadwal, BarisPegawai, Saringan, pengguna_id, posker_id, wilayah_pegawai,
};
use super::models::{Dokter, DokterJadwal, DokterPelatihan, DokterPendidikan};
use super::perawat::{ItemPelatihan, ItemPendidikan};
use super::unggah;

/// Statistik halaman dokter.
#[derive(Serialize)]
#[allow(non_snake_case)]
pub struct Statistik {
    pub totalDokter: i64,
    pub dokterVerifikasi: i64,
    pub dokterBelumVerifikasi: i64,
    pub dokterBulanIni: i64,
}

/// Halaman daftar dokter: terbaru dahulu, relasinya, dan data wilayahnya dalam batch.
pub async fn halaman(saringan: &Saringan) -> laravel::Result<(Paginator<BarisPegawai>, Statistik)> {
    let kata = saringan.search.as_deref().unwrap_or_default().trim();
    let mut daftar = Dokter::query()
        .order_by(Dokter::created_at.desc())
        .order_by(Dokter::id.desc());
    if !kata.is_empty() {
        let pola = format!("%{kata}%");
        daftar = daftar.filter(db::any([
            Dokter::nama.like(pola.clone()),
            Dokter::kode.like(pola.clone()),
            Dokter::nik.like(pola.clone()),
            Dokter::telepon.like(pola),
        ]));
    }

    let halaman = daftar.paginate(saringan.per_page.unwrap_or(BARIS_PER_HALAMAN)).await?;
    let baris = halaman.items();
    let posker = posker_id(&kolom(baris, |d| d.status_pegawaian)).await?;
    let pengguna = pengguna_id(&kolom(baris, |d| d.user_id)).await?;
    let poli = poli_id(&kolom(baris, |d| d.poli.clone())).await?;
    let mut jadwal = jadwal_halaman(baris).await?;
    let wilayah = wilayah_pegawai(
        &kolom(baris, |d| d.provinsi_kode.clone()),
        &kolom(baris, |d| d.kabupaten_kode.clone()),
        &kolom(baris, |d| d.kecamatan_kode.clone()),
        &kolom(baris, |d| d.desa_kode.clone()),
    )
    .await?;
    let isi = halaman.map(|d| {
        let milik = d.id;
        BarisPegawai::dokter(
            &d,
            &posker,
            &pengguna,
            &poli,
            jadwal.remove(&milik).unwrap_or_default(),
            &wilayah,
        )
    });

    Ok((isi, statistik_dokter().await?))
}

/// Statistik halaman dokter dalam satu kueri agregat.
async fn statistik_dokter() -> laravel::Result<Statistik> {
    let awal = awal_bulan(sekarang()).map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    let statistik: (i64, i64, i64, i64) = db::query!(
        "SELECT CAST(COUNT(*) AS SIGNED) AS total,
                CAST(COALESCE(SUM(verifikasi = 2), 0) AS SIGNED) AS terverifikasi,
                CAST(COALESCE(SUM(verifikasi = 1), 0) AS SIGNED) AS belum,
                CAST(COALESCE(SUM(created_at >= {awal}), 0) AS SIGNED) AS bulan_ini
         FROM dokters"
    )
    .select_as()
    .await?
    .into_iter()
    .next()
    .expect("agregat selalu satu baris");

    Ok(Statistik {
        totalDokter: statistik.0,
        dokterVerifikasi: statistik.1,
        dokterBelumVerifikasi: statistik.2,
        dokterBulanIni: statistik.3,
    })
}

/// Peta id poli → {id, nama, kode}; kolom `poli` berteks, id yang tidak sah diabaikan.
async fn poli_id(kode_kumpulan: &[String]) -> laravel::Result<BTreeMap<i64, baris::PemilikPoli>> {
    let id_kumpulan: Vec<i64> = kode_kumpulan.iter().filter_map(|s| s.parse().ok()).collect();
    if id_kumpulan.is_empty() {
        return Ok(BTreeMap::new());
    }
    Ok(Poli::query()
        .filter(Poli::id.is_in(&id_kumpulan))
        .get()
        .await?
        .into_iter()
        .map(|p| {
            (
                p.id,
                baris::PemilikPoli {
                    id: p.id,
                    nama: p.nama,
                    kode: Some(p.kode),
                },
            )
        })
        .collect())
}

/// Jadwal setiap dokter pada halaman: satu kueri per halaman, bukan per baris.
async fn jadwal_halaman(baris: &[Dokter]) -> laravel::Result<BTreeMap<i64, Vec<BarisJadwal>>> {
    let id_kumpulan: Vec<i64> = baris.iter().map(|d| d.id).collect();
    if id_kumpulan.is_empty() {
        return Ok(BTreeMap::new());
    }
    let jadwal: Vec<DokterJadwal> = DokterJadwal::query()
        .filter(DokterJadwal::dokter_id.is_in(&id_kumpulan))
        .order_by(DokterJadwal::id)
        .get()
        .await?;

    let mut peta: BTreeMap<i64, Vec<BarisJadwal>> = BTreeMap::new();
    for j in jadwal {
        peta.entry(j.dokter_id).or_default().push(BarisJadwal::dari(&j));
    }
    Ok(peta)
}

/// Masukan form dokter; `seks` dikirim sebagai id kelamin seperti halaman lama.
#[laravel::input(fills = Dokter)]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(required, max_length(20))]
    pub kode: String,
    #[validate(max_length(20))]
    pub kode_satu: Option<String>,
    #[validate(max_length(16))]
    #[fill(skip)]
    pub nik: Option<String>,
    #[validate(max_length(20))]
    #[fill(skip)]
    pub npwp: Option<String>,
    #[validate(exists(Poli::id))]
    #[fill(skip)]
    pub poli: Option<i64>,
    #[fill(skip)]
    pub tgl_masuk: Option<jiff::civil::Date>,
    #[validate(exists(Posker::id))]
    pub status_pegawaian: Option<i64>,
    #[validate(max_length(50))]
    pub sip: Option<String>,
    #[fill(skip)]
    pub exp_spri: Option<jiff::civil::Date>,
    #[validate(max_length(50))]
    pub str: Option<String>,
    #[fill(skip)]
    pub exp_str: Option<jiff::civil::Date>,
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
    pub foto: Option<UploadedFile>,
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

/// Tambahkan dokter baru bersama akunnya; satu transaksi. `verifikasi` baru selalu belum lengkap.
pub async fn tambah(input: Masukan) -> laravel::Result<()> {
    await_ungik(&input.foto).await?;
    let wilayah = input.wilayah().await?;
    let nama = input.nama.clone();
    let lahir = input
        .tanggal_lahir
        .unwrap_or_else(|| tanggal(sekarang()).expect("tanggal sah"));
    kode_unik(&input.kode, None).await?;

    db::transaction(async move |_| {
        let pengguna_id = akun::buat(&nama, lahir).await?.id;
        buat_dokter(&input, wilayah, Some(pengguna_id)).await?;
        Ok(())
    })
    .await?;

    Ok(())
}

/// Perbarui dokter dan sinkronkan akunnya; status verifikasi dipertahankan bila sudah terverifikasi,
/// selain itu mengikuti kelengkapan data (lama `checkDataCompleteness`).
pub async fn perbarui(id: i64, input: Masukan) -> laravel::Result<super::kelengkapan::VerifikasiDokter> {
    let Some(mut dokter) = Dokter::find(id).await? else {
        invalid!(msg => "Data dokter tidak ditemukan.");
    };
    await_ungik(&input.foto).await?;
    let wilayah = input.wilayah().await?;
    let nama = input.nama.clone();
    kode_unik(&input.kode, Some(id)).await?;

    let wajib = super::kelengkapan::wajib_dokter(&input, &dokter);
    let sudah = dokter.verifikasi == Some(2);
    let status = super::kelengkapan::status_dokter(sudah, &wajib);

    db::transaction(async move |_| {
        let pengguna_id = akun::sinkronkan(dokter.user_id, &nama, dokter.tanggal_lahir).await?;
        let [provinsi, kabupaten, kecamatan, desa] = wilayah;
        dokter
            .update()
            .fill(&input)
            .user_id(Some(pengguna_id))
            .provinsi_kode(provinsi)
            .kabupaten_kode(kabupaten)
            .kecamatan_kode(kecamatan)
            .desa_kode(desa)
            .verifikasi(Some(status.nilai()))
            .nik(input.nik.clone().unwrap_or_default())
            .npwp(input.npwp.clone().unwrap_or_default())
            .poli(input.poli.map(|p| p.to_string()).unwrap_or_default())
            .tgl_masuk(
                input
                    .tgl_masuk
                    .unwrap_or_else(|| tanggal(sekarang()).expect("tanggal sah")),
            )
            .exp_spri(input.exp_spri.map(|d| d.to_string()))
            .exp_str(input.exp_str.map(|d| d.to_string()))
            .kewarganegaraan(input.kewarganegaraan.clone().unwrap_or_default())
            .await?;
        Ok(())
    })
    .await?;

    Ok(status)
}

/// Masukan verifikasi dokter: larik pendidikan dan pelatihan.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanVerifikasiDokter {
    #[validate(required, exists(Dokter::id))]
    pub dokter_id: i64,
    #[validate(max_items(100))]
    #[serde(rename = "pendidikans")]
    pub riwayat_pendidikan: Option<Vec<ItemPendidikan>>,
    #[validate(max_items(100))]
    pub pelatihans: Option<Vec<ItemPelatihan>>,
}

/// Verifikasi dokter: pendidikan dan pelatihannya ditambahkan, lalu statusnya jadi terverifikasi.
pub async fn verifikasi(input: MasukanVerifikasiDokter) -> laravel::Result<()> {
    let Some(mut dokter) = Dokter::find(input.dokter_id).await? else {
        invalid!(msg => "Data dokter tidak ditemukan.");
    };

    for item in input.riwayat_pendidikan.unwrap_or_default() {
        let berkas = match &item.file_ijazah {
            Some(berkas) => Some(unggah::dokumen("dokter/ijazah", berkas).await?),
            None => None,
        };
        create!(DokterPendidikan {
            dokter_id: dokter.id,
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
            Some(berkas) => Some(unggah::dokumen("dokter/sertifikat", berkas).await?),
            None => None,
        };
        create!(DokterPelatihan {
            dokter_id: dokter.id,
            nama_pelatihan: item.nama_pelatihan,
            penyelenggara: item.penyelenggara,
            tanggal_mulai: item.tanggal_mulai,
            tanggal_selesai: item.tanggal_selesai,
            nomor_sertifikat: item.nomor_sertifikat,
            file_sertifikat: berkas,
        })
        .await?;
    }

    dokter.update().verifikasi(Some(2)).await?;

    Ok(())
}

/// Hapus dokter beserta akunnya dan baris-baris yang tersambung (jadwal, pendidikan, pelatihan,
/// pemetaan subspesialis; lama menyisakan baris yatim).
pub async fn hapus(id: i64) -> laravel::Result<()> {
    let Some(dokter) = Dokter::find(id).await? else {
        return Ok(());
    };
    akun::hapus(dokter.user_id).await?;
    DokterJadwal::query()
        .filter(DokterJadwal::dokter_id.eq(id))
        .delete()
        .await?;
    DokterPendidikan::query()
        .filter(DokterPendidikan::dokter_id.eq(id))
        .delete()
        .await?;
    DokterPelatihan::query()
        .filter(DokterPelatihan::dokter_id.eq(id))
        .delete()
        .await?;
    hapus_pivot(id).await?;
    dokter.delete().await?;

    Ok(())
}

/// Buat baris dokter dari masukan; foto dokter tidak tersimpan (kolomnya tidak ada).
async fn buat_dokter(
    input: &Masukan,
    wilayah: [Option<String>; 4],
    pengguna_id: Option<i64>,
) -> laravel::Result<Dokter> {
    create!(Dokter {
        nama: input.nama.clone(),
        nik: input.nik.clone().unwrap_or_default(),
        poli: input.poli.map(|p| p.to_string()).unwrap_or_default(),
        npwp: input.npwp.clone().unwrap_or_default(),
        kode: Some(input.kode.clone()),
        kode_satu: input.kode_satu.clone(),
        tgl_masuk: input
            .tgl_masuk
            .unwrap_or_else(|| tanggal(sekarang()).expect("tanggal sah")),
        status_pegawaian: input.status_pegawaian,
        sip: input.sip.clone(),
        exp_spri: input.exp_spri.map(|d| d.to_string()),
        str: input.str.clone(),
        exp_str: input.exp_str.map(|d| d.to_string()),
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
        user_id: pengguna_id,
    })
    .await
}

/// `kode` dokter wajib unik; yang sudah dipakai ditolak pada fieldnya (lama: validasi `unique`).
async fn kode_unik(kode: &str, kecuali: Option<i64>) -> laravel::Result<()> {
    let dipakai = Dokter::query()
        .filter(Dokter::kode.eq(kode))
        .filter(Dokter::id.ne(kecuali.unwrap_or(0)))
        .exists()
        .await?;
    if dipakai {
        invalid!(kode => "Kode dokter sudah dipakai.");
    }
    Ok(())
}

/// Simpan foto dokter bila dikirim (kolomnya tidak ada; berkas tetap terarsip).
async fn await_ungik(foto: &Option<UploadedFile>) -> laravel::Result<()> {
    match foto {
        Some(berkas) => {
            unggah::foto_dokter(berkas).await?;
            Ok(())
        }
        None => Ok(()),
    }
}

/// Pemetaan dokter-subspesialis dihapus bersama dokternya; kueri pada modul pemetaan.
async fn hapus_pivot(dokter_id: i64) -> laravel::Result<()> {
    super::pemetaan::hapus_pivot_dokter(dokter_id).await
}

fn kolom<T, F: Fn(&Dokter) -> T>(baris: &[Dokter], ambil: F) -> Vec<T> {
    baris.iter().map(&ambil).collect()
}
