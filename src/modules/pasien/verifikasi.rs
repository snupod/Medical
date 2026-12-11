//! Aksi verifikasi pasien: melengkapi data pasien dan menentukan status verifikasinya. Mengikuti
//! `verifikasi` aplikasi lama — satu-satunya jalur ubah data yang dipakai halaman pasien (R-17).

use laravel::http::UploadedFile;
use laravel::validation::{Sometimes, invalid};

use crate::kernel::pelaku::Pelaku;
use crate::modules::master::{self, wilayah::Tingkat};

use super::actions::simpan_foto;
use super::domain::{self, DataWajib, Verifikasi};
use super::models::Pasien;

/// Masukan form "Verifikasi Pasien". Nama fieldnya sama dengan yang dikirim halaman lama. `fills`
/// memetakan field teks dan id ke kolomnya; field yang perlu diolah diberi `#[fill(skip)]`. Field
/// yang tidak dikirim tidak mengubah kolomnya, yang dikirim kosong mengosongkannya (lama:
/// `$request->has(..)`).
#[laravel::input(fills = Pasien)]
#[validate(anyone)]
pub struct MasukanVerifikasi {
    #[validate(required, max_length(255))]
    #[fill(skip)]
    pub nomor_rm: String,

    #[validate(max_length(255))]
    pub nama: Sometimes<String>,
    #[validate(max_length(255))]
    pub nik: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    pub tempat_lahir: Sometimes<Option<String>>,
    pub tanggal_lahir: Sometimes<Option<jiff::civil::Date>>,
    #[fill(skip)]
    pub provinsi: Sometimes<Option<String>>,
    #[fill(skip)]
    pub kabupaten: Sometimes<Option<String>>,
    #[fill(skip)]
    pub kecamatan: Sometimes<Option<String>>,
    #[fill(skip)]
    pub desa: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    pub rt: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    pub rw: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    pub kode_pos: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    pub alamat: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    #[fill(column = "no_bpjs")]
    pub noka: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    #[fill(column = "kode_ihs")]
    pub noihs: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    #[fill(column = "jenis_peserta_bpjs")]
    pub jenis_kartu: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    #[fill(column = "kelas_bpjs")]
    pub kelas: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    pub provide: Sometimes<Option<String>>,
    /// Lama `-` berarti kosong.
    #[validate(max_length(255))]
    #[fill(skip)]
    pub kodeprovide: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    pub hubungan_keluarga: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    pub tgl_exp_bpjs: Sometimes<Option<String>>,
    #[validate(exists(master::Kelamin::id))]
    #[fill(column = "kelamin_id")]
    pub seks: Sometimes<Option<i64>>,
    #[validate(exists(master::Goldar::id))]
    #[fill(column = "goldar_id")]
    pub goldar: Sometimes<Option<i64>>,
    #[validate(exists(master::Pernikahan::id))]
    #[fill(column = "pernikahan_id")]
    pub pernikahan: Sometimes<Option<i64>>,
    #[validate(max_length(255))]
    pub kewarganegaraan: Sometimes<String>,
    #[validate(exists(master::Agama::id))]
    #[fill(column = "agama_id")]
    pub agama: Sometimes<Option<i64>>,
    #[validate(exists(master::Pendidikan::id))]
    #[fill(column = "pendidikan_id")]
    pub pendidikan: Sometimes<Option<i64>>,
    #[validate(exists(master::Pekerjaan::id))]
    #[fill(column = "pekerjaan_id")]
    pub status_kerja: Sometimes<Option<i64>>,
    #[validate(max_length(255))]
    pub telepon: Sometimes<Option<String>>,
    #[validate(exists(master::Suku::id))]
    #[fill(column = "suku_id")]
    pub suku: Sometimes<Option<i64>>,
    #[validate(exists(master::Bangsa::id))]
    #[fill(column = "bangsa_id")]
    pub bangsa: Sometimes<Option<i64>>,
    #[validate(exists(master::Bahasa::id))]
    #[fill(column = "bahasa_id")]
    pub bahasa: Sometimes<Option<i64>>,
    #[validate(exists(master::Asuransi::id))]
    #[fill(skip)]
    pub penjamin_2: Sometimes<Option<i64>>,
    #[validate(max_length(255))]
    #[fill(skip)]
    pub penjamin_2_info: Sometimes<Option<String>>,
    #[validate(exists(master::Asuransi::id))]
    #[fill(skip)]
    pub penjamin_3: Sometimes<Option<i64>>,
    #[validate(max_length(255))]
    #[fill(skip)]
    pub penjamin_3_info: Sometimes<Option<String>>,
    #[serde(default)]
    #[fill(skip)]
    pub aktif_penjamin_2: bool,
    #[serde(default)]
    #[fill(skip)]
    pub aktif_penjamin_3: bool,
    #[validate(max_length(255))]
    pub pst_prol: Sometimes<Option<String>>,
    #[validate(max_length(255))]
    pub pst_prb: Sometimes<Option<String>>,
    /// Aplikasi lama menerima berkas apa pun di sini; kini dibatasi gambar.
    #[validate(image, max_kilobytes(2048))]
    #[fill(skip)]
    pub profile_image: Option<UploadedFile>,
}

/// Nilai kolom setelah masukan diterapkan: yang tidak dikirim dipertahankan.
fn gabung<T: Clone>(lama: impl FnOnce() -> T, masukan: &Sometimes<T>) -> T {
    match masukan {
        Sometimes::Missing => lama(),
        Sometimes::Present(nilai) => nilai.clone(),
    }
}

/// Kode wilayah setelah masukan diterapkan. Masukan boleh berupa kode atau nomor id (lama
/// `resolveRegionCode`); mengosongkannya kini benar-benar menghapus kode lama (R-18).
async fn wilayah_kode(
    lama: Option<String>,
    masukan: &Sometimes<Option<String>>,
    tingkat: Tingkat,
) -> laravel::Result<Option<String>> {
    match masukan {
        Sometimes::Missing => Ok(lama),
        Sometimes::Present(None) => Ok(None),
        Sometimes::Present(Some(nilai)) => master::wilayah::kode(tingkat, nilai).await,
    }
}

/// Kode provinsi, kabupaten, kecamatan, dan desa setelah masukan diterapkan pada `pasien`.
async fn wilayah_terapan(pasien: &Pasien, input: &MasukanVerifikasi) -> laravel::Result<[Option<String>; 4]> {
    Ok([
        wilayah_kode(pasien.provinsi_kode.clone(), &input.provinsi, Tingkat::Provinsi).await?,
        wilayah_kode(pasien.kabupaten_kode.clone(), &input.kabupaten, Tingkat::Kabupaten).await?,
        wilayah_kode(pasien.kecamatan_kode.clone(), &input.kecamatan, Tingkat::Kecamatan).await?,
        wilayah_kode(pasien.desa_kode.clone(), &input.desa, Tingkat::Desa).await?,
    ])
}

/// Penjamin tambahan yang dicentang: pasangan (id asuransi, nomor). Tanpa centang keduanya kosong
/// (R-18: penjamin kedua kini ikut tersimpan bersama nomornya).
fn penjamin(
    aktif: bool,
    id: &Sometimes<Option<i64>>,
    info: &Sometimes<Option<String>>,
) -> (Option<i64>, Option<String>) {
    match (aktif, id, info) {
        (true, Sometimes::Present(id), Sometimes::Present(info)) => (*id, info.clone()),
        _ => (None, None),
    }
}

/// Data wajib setelah masukan diterapkan pada `pasien`; `wilayah` berkode provinsi sampai desa.
fn data_wajib(pasien: &Pasien, input: &MasukanVerifikasi, wilayah: [Option<String>; 4]) -> DataWajib {
    let mut data = DataWajib::from(pasien);
    data.tempat_lahir = gabung(|| pasien.tempat_lahir.clone(), &input.tempat_lahir);
    data.tanggal_lahir = gabung(|| pasien.tanggal_lahir, &input.tanggal_lahir);
    data.rt = gabung(|| pasien.rt.clone(), &input.rt);
    data.rw = gabung(|| pasien.rw.clone(), &input.rw);
    data.kode_pos = gabung(|| pasien.kode_pos.clone(), &input.kode_pos);
    data.alamat = gabung(|| pasien.alamat.clone(), &input.alamat);
    data.kelamin_id = gabung(|| pasien.kelamin_id, &input.seks);
    data.goldar_id = gabung(|| pasien.goldar_id, &input.goldar);
    data.pernikahan_id = gabung(|| pasien.pernikahan_id, &input.pernikahan);
    data.kewarganegaraan = Some(gabung(|| pasien.kewarganegaraan.clone(), &input.kewarganegaraan));
    data.agama_id = gabung(|| pasien.agama_id, &input.agama);
    data.pendidikan_id = gabung(|| pasien.pendidikan_id, &input.pendidikan);
    data.pekerjaan_id = gabung(|| pasien.pekerjaan_id, &input.status_kerja);
    data.telepon = gabung(|| pasien.telepon.clone(), &input.telepon);
    data.suku_id = gabung(|| pasien.suku_id, &input.suku);
    data.bangsa_id = gabung(|| pasien.bangsa_id, &input.bangsa);
    data.bahasa_id = gabung(|| pasien.bahasa_id, &input.bahasa);
    [
        data.provinsi_kode,
        data.kabupaten_kode,
        data.kecamatan_kode,
        data.desa_kode,
    ] = wilayah;
    data
}

/// Lengkapi data pasien bernomor rekam medis `input.nomor_rm` dan kembalikan status verifikasinya:
/// terverifikasi bila seluruh data wajib terisi, selain itu "belum lengkap". Foto baru menggantikan
/// yang lama.
pub async fn verifikasi(pelaku: &Pelaku, input: MasukanVerifikasi) -> laravel::Result<Verifikasi> {
    use laravel::storage;

    let Some(mut pasien) = Pasien::query()
        .filter(Pasien::no_rm.eq(&input.nomor_rm))
        .first()
        .await?
    else {
        invalid!(msg => "Pasien tidak ditemukan.");
    };

    let foto = match &input.profile_image {
        Some(berkas) => Some(simpan_foto(berkas).await?),
        None => None,
    };
    // Berkas lama hanya diganti bila ada foto baru; tanpa foto baru kolomnya tidak berubah.
    let foto_lama = if foto.is_some() { pasien.foto.clone() } else { None };
    let foto = foto.or_else(|| pasien.foto.clone());

    let [provinsi, kabupaten, kecamatan, desa] = wilayah_terapan(&pasien, &input).await?;
    let kodeprovide = match &input.kodeprovide {
        Sometimes::Present(Some(nilai)) if nilai == "-" => None,
        Sometimes::Present(nilai) => nilai.clone(),
        Sometimes::Missing => pasien.kodeprovide.clone(),
    };
    let (penjamin_2, penjamin_2_no) = penjamin(input.aktif_penjamin_2, &input.penjamin_2, &input.penjamin_2_info);
    let (penjamin_3, penjamin_3_no) = penjamin(input.aktif_penjamin_3, &input.penjamin_3, &input.penjamin_3_info);
    let wilayah = [provinsi.clone(), kabupaten.clone(), kecamatan.clone(), desa.clone()];
    let wajib = data_wajib(&pasien, &input, wilayah);
    let status = Verifikasi::menurut(domain::data_lengkap(&wajib));

    // Nilai yang tidak berubah dari nilai model tidak ditulis oleh builder.
    pasien
        .update()
        .fill(&input)
        .user_input(Some(pelaku.nama.clone()))
        .verifikasi(Some(status.nilai()))
        .provinsi_kode(provinsi)
        .kabupaten_kode(kabupaten)
        .kecamatan_kode(kecamatan)
        .desa_kode(desa)
        .kodeprovide(kodeprovide)
        .penjamin_2_asuransi_id(penjamin_2)
        .penjamin_2_no(penjamin_2_no)
        .penjamin_3_asuransi_id(penjamin_3)
        .penjamin_3_no(penjamin_3_no)
        .foto(foto)
        .await?;

    // Berkas lama dihapus setelah barisnya tersimpan.
    if let Some(lama) = foto_lama {
        storage::disk("pasien")?.delete(&lama).await?;
    }

    Ok(status)
}
