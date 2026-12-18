//! Rujukan dokter dan bidan (perilaku `Pelayanan_Rujukan_Controller` dan versi bidannya):
//! header `pelayanan_rujukan` dengan revisi sebagai baris baru `pelayanan_rujukan_detail`.

use laravel::model::create;
use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::json;

use crate::kernel::pelaku::Pelaku;
use crate::modules::master::{Spesialis, Subspesialis};

use super::domain;
use super::models::{Pelayanan, Rujukan, RujukanDetail};
use super::{kunjungan, riwayat, status};

/// Masukan penyimpanan rujukan; bentuknya sama dengan yang dikirim halaman lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanSimpan {
    #[validate(required)]
    pub no_rawat: String,
    #[validate(required)]
    pub nomor_rm: String,
    #[validate(required, one_of(["BPJS", "JKN", "UMUM"]))]
    pub penjamin: String,
    pub tanggal_rujukan: Option<String>,
    pub tanggal_rujukan_khusus: Option<String>,
    #[validate(required)]
    pub tujuan_rujukan: String,
    #[validate(required)]
    pub opsi_rujukan: String,
    pub sarana: Option<String>,
    pub kategori_rujukan: Option<String>,
    pub alasan_tacc: Option<String>,
    #[serde(rename = "spesialis")]
    pub spesialis_kode: Option<String>,
    pub sub_spesialis: Option<String>,
    pub tujuan_rujukan_spesialis: Option<String>,
    pub igd_rujukan_khusus: Option<String>,
    pub subspesialis_khusus: Option<String>,
    pub tanggal_rujukan_khusus_lama: Option<String>,
    pub tujuan_rujukan_khusus: Option<String>,
    pub catatan_rujukan_khusus: Option<String>,
    /// Informasi faskes dari pilihan daftar faskes (`faskes_detail` halaman lama).
    pub nama_faskes: Option<String>,
    pub alamat_faskes: Option<String>,
    pub telepon_faskes: Option<String>,
    pub kelas: Option<String>,
    pub kecamatan: Option<String>,
    pub jarak: Option<String>,
    pub jam_buka: Option<String>,
    pub kapasitas: Option<String>,
    pub jumlah_rujukan: Option<String>,
    pub persentase_kapasitas: Option<String>,
}

/// Masukan revisi rujukan.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPerbarui {
    #[validate(required)]
    pub jenis_rujukan: String,
    #[validate(required)]
    pub tujuan_rujukan: String,
    #[validate(required)]
    pub opsi_rujukan: String,
    pub penjamin: Option<String>,
    pub tanggal_rujukan: Option<String>,
    pub tanggal_rujukan_khusus: Option<String>,
    pub sarana: Option<String>,
    pub kategori_rujukan: Option<String>,
    pub alasan_tacc: Option<String>,
    #[serde(rename = "spesialis")]
    pub spesialis_kode: Option<String>,
    pub sub_spesialis: Option<String>,
    pub tujuan_rujukan_spesialis: Option<String>,
    pub igd_rujukan_khusus: Option<String>,
    pub subspesialis_khusus: Option<String>,
    pub tujuan_rujukan_khusus: Option<String>,
    pub nama_faskes: Option<String>,
    pub alamat_faskes: Option<String>,
    pub telepon_faskes: Option<String>,
    pub kelas: Option<String>,
    pub kecamatan: Option<String>,
    pub jarak: Option<String>,
    pub jam_buka: Option<String>,
    pub kapasitas: Option<String>,
    pub jumlah_rujukan: Option<String>,
    pub persentase_kapasitas: Option<String>,
}

/// Isi halaman rujukan.
#[derive(Serialize)]
pub struct HalamanRujukan {
    pub pelayanan: super::so_perawat::DataPasien,
    pub daftar_spesialis: Vec<Spesialis>,
    pub daftar_subspesialis: Vec<Subspesialis>,
    /// Pilihan sarana rujukan dari master, bentuk lama `[{kode, nama}]`.
    pub sarana: serde_json::Value,
    pub existing_rujukan: Option<RujukanTersimpan>,
}

/// Rujukan yang sudah ada beserta revisi terbarunya.
#[derive(Serialize)]
pub struct RujukanTersimpan {
    pub rujukan: Rujukan,
    pub detail: Option<RujukanDetail>,
}

/// Halaman rujukan `no_rawat`: data pasien, pilihan spesialis/subspesialis, dan rujukan yang
/// sudah ada.
pub async fn halaman(no_rawat: &str) -> laravel::Result<Option<HalamanRujukan>> {
    let Some(k) = kunjungan::kunjungan(no_rawat).await? else {
        return Ok(None);
    };
    let rujukan = Rujukan::query()
        .filter(Rujukan::nomor_register.eq(no_rawat))
        .first()
        .await?;
    let detail = match &rujukan {
        Some(r) => {
            RujukanDetail::query()
                .filter(RujukanDetail::pelayanan_rujukan_id.eq(r.id))
                .order_by(RujukanDetail::id.desc())
                .first()
                .await?
        }
        None => None,
    };

    Ok(Some(HalamanRujukan {
        pelayanan: data_pasien(&k).await?,
        daftar_spesialis: Spesialis::query().order_by(Spesialis::nama).get().await?,
        daftar_subspesialis: Subspesialis::query().order_by(Subspesialis::nama).get().await?,
        sarana: crate::modules::master::medis::daftar_sarana().await?,
        existing_rujukan: rujukan.map(|r| RujukanTersimpan { rujukan: r, detail }),
    }))
}

/// Data pasien halaman rujukan, bentuknya sama dengan prop lama.
async fn data_pasien(k: &Pelayanan) -> laravel::Result<super::so_perawat::DataPasien> {
    use crate::modules::pasien::Pasien;

    let pasien = k.pasien_id.parse::<i64>().ok();
    let pasien = match pasien {
        Some(id) => Pasien::find(id).await?,
        None => None,
    };
    let lahir = pasien.as_ref().and_then(|p| p.tanggal_lahir);

    Ok(super::so_perawat::DataPasien {
        nomor_rm: k.nomor_rm.clone(),
        nama: pasien.as_ref().map(|p| p.nama.clone()).unwrap_or_default(),
        nomor_register: k.nomor_register.clone(),
        jenis_kelamin: domain::kelamin_teks(
            &pasien
                .as_ref()
                .and_then(|p| p.jenis_kelamin.clone())
                .unwrap_or_default(),
        )
        .to_owned(),
        penjamin: String::new(),
        tanggal_lahir: lahir.map(|l| l.to_string()).unwrap_or_default(),
        umur: domain::umur_lengkap(lahir, laravel::now().date()),
        pst_prol: None,
        pst_prb: None,
    })
}

/// Simpan rujukan baru: ditolak bila `no_rawat` sudah punya rujukan (pesan duplikat sama dengan
/// lama), header dibuat, detailnya dibuat, status dokter selesai (4), riwayat, dan titik kait
/// BPJS PCare. Aplikasi lama juga mencoba menulis tabel `rujukans` lewat kelas yang tidak
/// diimpor (selalu gagal); bug itu tidak diterjemahkan.
pub async fn simpan(pengguna: &crate::modules::akses::User, input: MasukanSimpan) -> laravel::Result<()> {
    let pelaku = Pelaku::from(pengguna);
    let sudah = Rujukan::query()
        .filter(Rujukan::nomor_register.eq(&input.no_rawat))
        .exists()
        .await?;
    if sudah {
        return Err(laravel::Error::msg(domain::RUJUKAN_DUPLIKAT));
    }

    let tanggal = pilih_tanggal(&input.tanggal_rujukan, &input.tanggal_rujukan_khusus);
    let rujukan = create!(Rujukan {
        nomor_rm: input.nomor_rm.clone(),
        nomor_register: input.no_rawat.clone(),
        penjamin: Some(input.penjamin.clone()),
        tanggal_rujukan: tanggal,
        user_input_id: Some(pelaku.nama.clone()),
        user_input_name: Some(pelaku.nama.clone()),
    })
    .await?;

    buat_detail_rujukan(rujukan.id, &input).await?;

    status::set_status_dokter(&input.no_rawat, domain::STATUS_MEDIK_PENUH).await?;
    super::kait::kirim_rujukan_pcare(&input.no_rawat, &input.tujuan_rujukan).await;
    catat_riwayat(&pelaku, &input, "rujukan_tambah").await?;

    Ok(())
}

/// Baris detail rujukan baru (`jenis_rujukan` sakit) untuk header yang baru dibuat.
async fn buat_detail_rujukan(rujukan_id: i64, input: &MasukanSimpan) -> laravel::Result<()> {
    create!(RujukanDetail {
        pelayanan_rujukan_id: rujukan_id,
        jenis_rujukan: Some("sakit".to_owned()),
        tujuan_rujukan: Some(input.tujuan_rujukan.clone()),
        opsi_rujukan: Some(input.opsi_rujukan.clone()),
        sarana: input.sarana.clone(),
        kategori_rujukan: input.kategori_rujukan.clone(),
        alasan_tacc: input.alasan_tacc.clone(),
        spesialis_kode: input.spesialis_kode.clone(),
        sub_spesialis: input.sub_spesialis.clone(),
        tujuan_rujukan_spesialis: input.tujuan_rujukan_spesialis.clone(),
        igd_rujukan_khusus: input.igd_rujukan_khusus.clone(),
        subspesialis_khusus: input.subspesialis_khusus.clone(),
        tanggal_rujukan_khusus: pilih_tanggal(&input.tanggal_rujukan_khusus, &input.tanggal_rujukan_khusus_lama),
        tujuan_rujukan_khusus: input.tujuan_rujukan_khusus.clone(),
        nama_faskes: input.nama_faskes.clone(),
        alamat_faskes: input.alamat_faskes.clone(),
        telepon_faskes: input.telepon_faskes.clone(),
        kelas: input.kelas.clone(),
        kecamatan: input.kecamatan.clone(),
        jarak: input.jarak.clone(),
        jam_buka: input.jam_buka.clone(),
        kapasitas: input.kapasitas.clone(),
        jumlah_rujukan: input.jumlah_rujukan.clone(),
        persentase_kapasitas: input.persentase_kapasitas.clone(),
    })
    .await?;

    Ok(())
}

/// Perbarui rujukan `no_rawat`: header ditimpa dan revisinya menjadi baris detail baru
/// (riwayat revisi, seperti lama).
pub async fn perbarui(
    pengguna: &crate::modules::akses::User,
    no_rawat: &str,
    input: MasukanPerbarui,
) -> laravel::Result<()> {
    let pelaku = Pelaku::from(pengguna);
    let rujukan = Rujukan::query()
        .filter(Rujukan::nomor_register.eq(no_rawat))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Rujukan tidak ditemukan"))?;
    let tanggal = pilih_tanggal(&input.tanggal_rujukan, &input.tanggal_rujukan_khusus);

    let mut rujukan = rujukan;
    rujukan
        .update()
        .penjamin(input.penjamin.clone())
        .tanggal_rujukan(tanggal)
        .await?;

    create!(RujukanDetail {
        pelayanan_rujukan_id: rujukan.id,
        jenis_rujukan: Some(input.jenis_rujukan.clone()),
        tujuan_rujukan: Some(input.tujuan_rujukan.clone()),
        opsi_rujukan: Some(input.opsi_rujukan.clone()),
        sarana: input.sarana.clone(),
        kategori_rujukan: input.kategori_rujukan.clone(),
        alasan_tacc: input.alasan_tacc.clone(),
        spesialis_kode: input.spesialis_kode.clone(),
        sub_spesialis: input.sub_spesialis.clone(),
        tujuan_rujukan_spesialis: input.tujuan_rujukan_spesialis.clone(),
        igd_rujukan_khusus: input.igd_rujukan_khusus.clone(),
        subspesialis_khusus: input.subspesialis_khusus.clone(),
        tanggal_rujukan_khusus: None,
        tujuan_rujukan_khusus: input.tujuan_rujukan_khusus.clone(),
        nama_faskes: input.nama_faskes.clone(),
        alamat_faskes: input.alamat_faskes.clone(),
        telepon_faskes: input.telepon_faskes.clone(),
        kelas: input.kelas.clone(),
        kecamatan: input.kecamatan.clone(),
        jarak: input.jarak.clone(),
        jam_buka: input.jam_buka.clone(),
        kapasitas: input.kapasitas.clone(),
        jumlah_rujukan: input.jumlah_rujukan.clone(),
        persentase_kapasitas: input.persentase_kapasitas.clone(),
    })
    .await?;
    catat_riwayat_revisi(&pelaku, no_rawat, &input).await?;

    Ok(())
}

/// Tanggal rujukan dari pasangan kolom tanggal biasa dan tanggal khusus.
fn pilih_tanggal(biasa: &Option<String>, khusus: &Option<String>) -> Option<Date> {
    biasa
        .as_deref()
        .or(khusus.as_deref())
        .and_then(|teks| teks.trim().parse::<Date>().ok())
}

/// Catat riwayat `rujukan_tambah`/`rujukan_edit` seperti lama (best effort).
async fn catat_riwayat(pelaku: &Pelaku, input: &MasukanSimpan, tipe: &str) -> laravel::Result<()> {
    let isi = json!({
        "type": tipe,
        "nomor_register": input.no_rawat,
        "tujuan_rujukan": input.tujuan_rujukan,
        "opsi_rujukan": input.opsi_rujukan,
        "spesialis": input.spesialis_kode,
        "sub_spesialis": input.sub_spesialis,
        "tanggal_rujukan": input.tanggal_rujukan,
        "tujuan_rujukan_spesialis": input.tujuan_rujukan_spesialis,
        "igd_rujukan_khusus": input.igd_rujukan_khusus,
        "subspesialis_khusus": input.subspesialis_khusus,
        "tanggal_rujukan_khusus": input.tanggal_rujukan_khusus,
        "tujuan_rujukan_khusus": input.tujuan_rujukan_khusus,
    });

    riwayat::catat(pelaku, tipe, &input.nomor_rm, "", &input.no_rawat, isi, &[]).await
}

/// Catat riwayat revisi rujukan.
async fn catat_riwayat_revisi(pelaku: &Pelaku, no_rawat: &str, input: &MasukanPerbarui) -> laravel::Result<()> {
    let isi = json!({
        "type": "rujukan_edit",
        "nomor_register": no_rawat,
        "jenis_rujukan": input.jenis_rujukan,
        "tujuan_rujukan": input.tujuan_rujukan,
        "opsi_rujukan": input.opsi_rujukan,
        "spesialis": input.spesialis_kode,
        "sub_spesialis": input.sub_spesialis,
        "tanggal_rujukan": input.tanggal_rujukan,
        "tujuan_rujukan_spesialis": input.tujuan_rujukan_spesialis,
        "igd_rujukan_khusus": input.igd_rujukan_khusus,
        "subspesialis_khusus": input.subspesialis_khusus,
        "tujuan_rujukan_khusus": input.tujuan_rujukan_khusus,
    });

    riwayat::catat(pelaku, "rujukan_edit", "", "", no_rawat, isi, &[]).await
}

/// Subspesialis dalam satu spesialis (API `get-subspesialis`).
pub async fn subspesialis_dalam(id_spesialis: i64) -> laravel::Result<Vec<Subspesialis>> {
    Subspesialis::query()
        .filter(Subspesialis::id_spesialis.eq(id_spesialis))
        .order_by(Subspesialis::nama)
        .get()
        .await
}
