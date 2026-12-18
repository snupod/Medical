//! Aksi pengelolaan master parameter laboratorium beserta rentang rujukannya, mengikuti
//! `MasterParameterLab_Controller` dan dua `Simpan*Request` aplikasi lama.

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::pagination::Paginator;
use laravel::validation::invalid;
use serde::Serialize;

use crate::modules::akses::periksa_izin;

use super::lab::BARIS_PER_HALAMAN;
use super::models::{LabHasil, LabParameter, LabRentangRujukan};

// ---------------------------------------------------------------------------
// Parameter
// ---------------------------------------------------------------------------

/// Masukan form master parameter; bentuknya sama dengan halaman lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanParameter {
    #[validate(required, max_length(50))]
    pub kode: String,
    #[validate(required, max_length(150))]
    pub nama: String,
    #[validate(max_length(30))]
    pub satuan: Option<String>,
    #[validate(max_length(30))]
    pub loinc: Option<String>,
    #[validate(max_length(100))]
    pub metode: Option<String>,
    #[validate(required)]
    pub numerik: bool,
    #[validate(required)]
    pub aktif: bool,
    #[validate(min_value(0), max_value(9999))]
    pub urutan: Option<i16>,
}

/// Saringan halaman master parameter: `?cari=`.
#[laravel::query]
#[derive(Serialize)]
pub struct Saringan {
    pub cari: Option<String>,
}

/// Baris parameter beserta rentang rujukannya pada halaman master.
#[derive(Serialize)]
pub struct BarisParameter {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub satuan: Option<String>,
    pub loinc: Option<String>,
    pub metode: Option<String>,
    pub numerik: bool,
    pub aktif: bool,
    pub urutan: i16,
    pub rentangs: Vec<BarisRentang>,
}

/// Baris rentang rujukan pada halaman master.
#[derive(Serialize)]
pub struct BarisRentang {
    pub id: i64,
    pub lab_parameter_id: i64,
    pub jenis_kelamin: Option<String>,
    pub usia_min_bulan: Option<i16>,
    pub usia_max_bulan: Option<i16>,
    pub nilai_min: Option<f64>,
    pub nilai_max: Option<f64>,
    pub nilai_min_kritis: Option<f64>,
    pub nilai_max_kritis: Option<f64>,
    pub catatan: Option<String>,
    pub aktif: bool,
    pub terverifikasi: bool,
}

/// Halaman master parameter: berpaginasi, tersaring `?cari=`, rentangnya terurut id.
pub async fn halaman(saringan: &Saringan) -> laravel::Result<Paginator<BarisParameter>> {
    let mut daftar = LabParameter::query()
        .order_by(LabParameter::urutan)
        .order_by(LabParameter::nama);
    if let Some(cari) = &saringan.cari {
        let pola = format!("%{cari}%");
        daftar = daftar.filter(db::any([
            LabParameter::nama.like(pola.clone()),
            LabParameter::kode.like(pola.clone()),
            LabParameter::loinc.like(pola),
        ]));
    }

    let halaman = daftar.paginate(BARIS_PER_HALAMAN).await?;
    let id_parameter: Vec<i64> = halaman.items().iter().map(|p| p.id).collect();
    let rentangs: Vec<LabRentangRujukan> = if id_parameter.is_empty() {
        Vec::new()
    } else {
        LabRentangRujukan::query()
            .filter(LabRentangRujukan::lab_parameter_id.is_in(&id_parameter))
            .order_by(LabRentangRujukan::id)
            .get()
            .await?
    };

    Ok(halaman.map(|p| baris_parameter(&p, &rentangs)))
}

/// Satu baris parameter beserta rentang rujukannya pada halaman master.
fn baris_parameter(p: &LabParameter, rentangs: &[LabRentangRujukan]) -> BarisParameter {
    BarisParameter {
        id: p.id,
        kode: p.kode.clone(),
        nama: p.nama.clone(),
        satuan: p.satuan.clone(),
        loinc: p.loinc.clone(),
        metode: p.metode.clone(),
        numerik: p.numerik,
        aktif: p.aktif,
        urutan: p.urutan,
        rentangs: rentangs
            .iter()
            .filter(|r| r.lab_parameter_id == p.id)
            .map(|r| BarisRentang {
                id: r.id,
                lab_parameter_id: r.lab_parameter_id,
                jenis_kelamin: r.jenis_kelamin.clone(),
                usia_min_bulan: r.usia_min_bulan,
                usia_max_bulan: r.usia_max_bulan,
                nilai_min: angka(&r.nilai_min),
                nilai_max: angka(&r.nilai_max),
                nilai_min_kritis: angka(&r.nilai_min_kritis),
                nilai_max_kritis: angka(&r.nilai_max_kritis),
                catatan: r.catatan.clone(),
                aktif: r.aktif,
                terverifikasi: r.terverifikasi,
            })
            .collect(),
    }
}

/// Halaman parameter untuk petugas: seluruh parameter aktif dan nonaktif dengan rentangnya,
/// tanpa paginasi seperti halaman lama.
pub async fn parameter() -> laravel::Result<Vec<BarisParameter>> {
    let parameters = LabParameter::query().order_by(LabParameter::urutan).get().await?;
    let rentangs: Vec<LabRentangRujukan> = LabRentangRujukan::query().order_by(LabRentangRujukan::id).get().await?;

    Ok(parameters
        .iter()
        .map(|p| BarisParameter {
            id: p.id,
            kode: p.kode.clone(),
            nama: p.nama.clone(),
            satuan: p.satuan.clone(),
            loinc: p.loinc.clone(),
            metode: p.metode.clone(),
            numerik: p.numerik,
            aktif: p.aktif,
            urutan: p.urutan,
            rentangs: rentangs
                .iter()
                .filter(|r| r.lab_parameter_id == p.id)
                .map(|r| BarisRentang {
                    id: r.id,
                    lab_parameter_id: r.lab_parameter_id,
                    jenis_kelamin: r.jenis_kelamin.clone(),
                    usia_min_bulan: r.usia_min_bulan,
                    usia_max_bulan: r.usia_max_bulan,
                    nilai_min: angka(&r.nilai_min),
                    nilai_max: angka(&r.nilai_max),
                    nilai_min_kritis: angka(&r.nilai_min_kritis),
                    nilai_max_kritis: angka(&r.nilai_max_kritis),
                    catatan: r.catatan.clone(),
                    aktif: r.aktif,
                    terverifikasi: r.terverifikasi,
                })
                .collect(),
        })
        .collect())
}

/// Siapkan masukan parameter: kode kapital, nama kapital di awal, dan aturan satuan numerik.
fn siapkan(input: &MasukanParameter) -> laravel::Result<(String, String, Option<String>)> {
    let kode = input.kode.trim().to_uppercase();
    let mut nama = input.nama.trim().to_string();
    if let Some(huruf) = nama.get_mut(0..1) {
        huruf.make_ascii_uppercase();
    }
    let satuan = input
        .satuan
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    if input.numerik && satuan.is_none() {
        invalid!(satuan => "Parameter numerik wajib memiliki satuan.");
    }

    Ok((kode, nama, satuan))
}

/// Simpan parameter baru; kodenya harus belum dipakai.
pub async fn simpan_parameter(input: MasukanParameter) -> laravel::Result<()> {
    let (kode, nama, satuan) = siapkan(&input)?;
    if LabParameter::query()
        .filter(LabParameter::kode.eq(kode.as_str()))
        .exists()
        .await?
    {
        invalid!(kode => "Kode parameter sudah dipakai parameter lain.");
    }

    create!(LabParameter {
        kode,
        nama,
        satuan,
        loinc: input.loinc.clone(),
        metode: input.metode.clone(),
        numerik: input.numerik,
        aktif: input.aktif,
        urutan: input.urutan.unwrap_or(0),
    })
    .await?;

    Ok(())
}

/// Ubah parameter yang sudah ada; kodenya harus belum dipakai parameter lain.
pub async fn ubah_parameter(parameter: LabParameter, input: MasukanParameter) -> laravel::Result<()> {
    let (kode, nama, satuan) = siapkan(&input)?;
    if let Some(lain) = LabParameter::query()
        .filter(LabParameter::kode.eq(kode.as_str()))
        .first()
        .await?
        && lain.id != parameter.id
    {
        invalid!(kode => "Kode parameter sudah dipakai parameter lain.");
    }

    let mut parameter = parameter;
    update!(parameter {
        kode,
        nama,
        satuan,
        loinc: input.loinc.clone(),
        metode: input.metode.clone(),
        numerik: input.numerik,
        aktif: input.aktif,
        urutan: input.urutan.unwrap_or(0),
    })
    .await?;

    Ok(())
}

/// Hapus parameter; bila masih dirujuk rentang atau hasil, nonaktifkan saja supaya rekam medis
/// lama tetap dapat dibaca.
pub async fn hapus_parameter(parameter: LabParameter) -> laravel::Result<String> {
    let mut parameter = parameter;
    if LabRentangRujukan::query()
        .filter(LabRentangRujukan::lab_parameter_id.eq(parameter.id))
        .exists()
        .await?
    {
        update!(parameter { aktif: false }).await?;

        return Ok("Parameter dinonaktifkan karena masih memiliki rentang rujukan.".to_owned());
    }
    if LabHasil::query()
        .filter(LabHasil::lab_parameter_id.eq(parameter.id))
        .exists()
        .await?
    {
        update!(parameter { aktif: false }).await?;

        return Ok("Parameter dinonaktifkan karena sudah memiliki hasil laboratorium.".to_owned());
    }

    parameter.delete().await?;

    Ok("Parameter laboratorium berhasil dihapus.".to_owned())
}

// ---------------------------------------------------------------------------
// Rentang rujukan
// ---------------------------------------------------------------------------

/// Masukan form rentang rujukan; bentuknya sama dengan halaman lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanRentang {
    #[validate(required, exists(LabParameter::id))]
    pub lab_parameter_id: i64,
    #[validate(one_of(["L", "P"]))]
    pub jenis_kelamin: Option<String>,
    #[validate(min_value(0), max_value(1440))]
    pub usia_min_bulan: Option<i16>,
    #[validate(min_value(0), max_value(1440))]
    pub usia_max_bulan: Option<i16>,
    pub nilai_min: Option<f64>,
    pub nilai_max: Option<f64>,
    pub nilai_min_kritis: Option<f64>,
    pub nilai_max_kritis: Option<f64>,
    #[validate(max_length(500))]
    pub catatan: Option<String>,
    #[validate(required)]
    pub aktif: bool,
}

/// Konversi nominal masukan (f64) ke desimal kolom.
fn desimal(angka: Option<f64>) -> Option<Decimal> {
    angka.map(|v| Decimal::try_from(v).unwrap_or_default())
}

/// Baca nominal desimal kolom sebagai f64 untuk DTO.
fn angka(nilai: &Option<Decimal>) -> Option<f64> {
    nilai.as_ref().and_then(|v| v.to_f64())
}

/// Konsistensi antis rentang: batas maksimal tidak boleh di bawah minimal, dan ambang kritis
/// tidak boleh berada di dalam rentang normal.
fn sah_antis(input: &MasukanRentang) -> laravel::Result<()> {
    if input
        .usia_max_bulan
        .is_some_and(|max| input.usia_min_bulan.is_some_and(|min| max < min))
    {
        invalid!(usia_max_bulan => "Batas usia maksimal tidak boleh lebih kecil dari batas minimal.");
    }
    if input
        .nilai_max
        .is_some_and(|max| input.nilai_min.is_some_and(|min| max < min))
    {
        invalid!(nilai_max => "Nilai normal maksimal tidak boleh lebih kecil dari nilai normal minimal.");
    }
    if input
        .nilai_min_kritis
        .is_some_and(|kritis| input.nilai_min.is_some_and(|min| kritis >= min))
    {
        invalid!(nilai_min_kritis => "Ambang kritis bawah harus berada di bawah nilai normal minimal.");
    }
    if input
        .nilai_max_kritis
        .is_some_and(|kritis| input.nilai_max.is_some_and(|max| kritis <= max))
    {
        invalid!(nilai_max_kritis => "Ambang kritis atas harus berada di atas nilai normal maksimal.");
    }

    Ok(())
}

/// Simpan rentang rujukan baru untuk satu parameter.
pub async fn simpan_rentang(input: MasukanRentang) -> laravel::Result<()> {
    sah_antis(&input)?;

    create!(LabRentangRujukan {
        lab_parameter_id: input.lab_parameter_id,
        jenis_kelamin: input.jenis_kelamin.clone(),
        usia_min_bulan: input.usia_min_bulan,
        usia_max_bulan: input.usia_max_bulan,
        nilai_min: desimal(input.nilai_min),
        nilai_max: desimal(input.nilai_max),
        nilai_min_kritis: desimal(input.nilai_min_kritis),
        nilai_max_kritis: desimal(input.nilai_max_kritis),
        catatan: input.catatan.clone(),
        aktif: input.aktif,
    })
    .await?;

    Ok(())
}

/// Ubah rentang rujukan; parameter pemiliknya tetap.
pub async fn ubah_rentang(rentang: LabRentangRujukan, input: MasukanRentang) -> laravel::Result<()> {
    sah_antis(&input)?;

    let mut rentang = rentang;
    update!(rentang {
        jenis_kelamin: input.jenis_kelamin.clone(),
        usia_min_bulan: input.usia_min_bulan,
        usia_max_bulan: input.usia_max_bulan,
        nilai_min: desimal(input.nilai_min),
        nilai_max: desimal(input.nilai_max),
        nilai_min_kritis: desimal(input.nilai_min_kritis),
        nilai_max_kritis: desimal(input.nilai_max_kritis),
        catatan: input.catatan.clone(),
        aktif: input.aktif,
    })
    .await?;

    Ok(())
}

/// Hapus rentang rujukan; bila sudah pernah dipakai menilai hasil, nonaktifkan saja.
pub async fn hapus_rentang(rentang: LabRentangRujukan) -> laravel::Result<String> {
    let terpakai = LabHasil::query()
        .filter(LabHasil::lab_parameter_id.eq(rentang.lab_parameter_id))
        .filter(LabHasil::tanggal_hasil.is_not_null())
        .exists()
        .await?;
    let mut rentang = rentang;
    if terpakai {
        update!(rentang { aktif: false }).await?;

        return Ok("Rentang dinonaktifkan karena sudah dipakai menilai hasil.".to_owned());
    }

    rentang.delete().await?;

    Ok("Rentang rujukan berhasil dihapus.".to_owned())
}

/// Tandai rentang sudah ditelaah kepala laboratorium sehingga kini dipakai menilai hasil.
pub async fn verifikasi_rentang(rentang: LabRentangRujukan, oleh: i64) -> laravel::Result<()> {
    let mut rentang = rentang;
    update!(rentang {
        terverifikasi: true,
        terverifikasi_oleh: Some(oleh),
        terverifikasi_pada: Some(laravel::now()),
    })
    .await?;

    Ok(())
}

/// Cabut penanda verifikasi, misalnya karena metode alat berubah.
pub async fn cabut_verifikasi_rentang(rentang: LabRentangRujukan) -> laravel::Result<()> {
    let mut rentang = rentang;
    update!(rentang {
        terverifikasi: false,
        terverifikasi_oleh: None,
        terverifikasi_pada: None,
    })
    .await?;

    Ok(())
}

/// Apakah pengguna boleh mengelola master parameter; dipakai prop `canManage`.
pub async fn dapat_mengelola(id_pengguna: i64) -> bool {
    periksa_izin(id_pengguna, "lab.parameter_manage").await.is_ok()
}

/// Apakah pengguna boleh memverifikasi rentang; dipakai prop `dapatVerifikasi`.
pub async fn dapat_verifikasi(id_pengguna: i64) -> bool {
    periksa_izin(id_pengguna, "lab.rentang_verify").await.is_ok()
}
