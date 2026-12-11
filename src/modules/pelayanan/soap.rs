//! Bentuk masukan dan potongan bersama SOAP dokter dan SOAP bidan. Perbedaan tabelnya dikerjakan
//! masing-masing di `soap_dokter.rs` dan `soap_bidan.rs`.

use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use super::domain;
use super::models::SoPerawat;

/// Masukan pemeriksaan SOAP; bentuknya sama dengan yang dikirim halaman lama.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required)]
    pub nomor_rm: String,
    #[validate(required)]
    pub nama: String,
    #[validate(required)]
    pub no_rawat: String,
    pub seks: Option<String>,
    pub penjamin: Option<String>,
    pub tanggal_lahir: Option<String>,
    pub umur: Option<String>,
    pub sistol: Option<String>,
    pub distol: Option<String>,
    pub tensi: Option<String>,
    pub suhu: Option<String>,
    pub nadi: Option<String>,
    pub rr: Option<String>,
    pub tinggi: Option<String>,
    pub berat: Option<String>,
    pub spo2: Option<String>,
    pub lingkar_perut: Option<String>,
    pub nilai_bmi: Option<String>,
    pub status_bmi: Option<String>,
    pub jenis_alergi: Option<String>,
    pub alergi: Option<String>,
    pub eye: Option<i32>,
    pub verbal: Option<i32>,
    pub motorik: Option<i32>,
    pub htt: Option<String>,
    pub anamnesa: Option<String>,
    pub assesmen: Option<String>,
    pub expertise: Option<String>,
    pub evaluasi: Option<String>,
    pub plan: Option<String>,
    pub table_data: Option<String>,
    /// Konteks kepatuhan harga kunjungan (lama `penjamin_id`/`kelas_rawat`).
    pub penjamin_id: Option<i64>,
    pub kelas_rawat: Option<i32>,
    #[serde(default)]
    pub diet_jenis: Vec<String>,
    #[serde(default)]
    pub diet_anjuran: Vec<String>,
    #[serde(default)]
    pub diet_pantangan: Vec<String>,
    #[serde(default)]
    pub diet_list: Vec<ItemDiet>,
    #[serde(default)]
    pub tindakan_kode: Vec<String>,
    #[serde(default)]
    pub tindakan_nama: Vec<String>,
    #[serde(default)]
    pub tindakan_kategori: Vec<String>,
    #[serde(default)]
    pub tindakan_pelaksana: Vec<String>,
    #[serde(default)]
    pub tindakan_harga: Vec<String>,
    #[serde(default)]
    pub icd10_code: Vec<String>,
    #[serde(default)]
    pub icd10_name: Vec<String>,
    #[serde(default)]
    pub icd10_priority: Vec<String>,
    #[serde(default)]
    pub icd9_code: Vec<String>,
    #[serde(default)]
    pub icd9_name: Vec<String>,
    /// JSON larik baris resep dari halaman.
    pub resep_data: Option<String>,
    /// JSON larik gigi odontogram dari halaman.
    pub tooth_elements: Option<String>,
}

/// Satu baris diet dari `diet_list` (bentuk pembaruan halaman).
#[laravel::input]
#[derive(Clone)]
pub struct ItemDiet {
    pub jenis_diet: Option<String>,
    pub jenis_diet_makanan: Option<String>,
    pub jenis_diet_makanan_tidak: Option<String>,
}

/// Satu baris resep yang sudah diurai dari `resep_data`.
#[derive(Deserialize, Clone, Serialize)]
pub struct BarisObat {
    #[serde(default)]
    pub penanda: Option<String>,
    #[serde(default)]
    pub racikan_id: Option<i64>,
    #[serde(default)]
    pub nama_racikan: Option<String>,
    #[serde(default)]
    pub nama_obat: Option<String>,
    #[serde(default)]
    pub jumlah_diberikan: Option<String>,
    #[serde(default)]
    pub instruksi: Option<String>,
    #[serde(default)]
    pub signa: Option<String>,
    #[serde(default)]
    pub signa_deskriptif: Option<String>,
    #[serde(default)]
    pub signa_frekuensi_obat: Option<String>,
    #[serde(default)]
    pub signa_frekuensi_hari: Option<String>,
    #[serde(default)]
    pub signa_dosis: Option<String>,
    #[serde(default)]
    pub signa_durasi: Option<String>,
    #[serde(default)]
    pub signa_durasi_satuan: Option<String>,
    #[serde(default)]
    pub satuan_gudang: Option<String>,
    #[serde(default)]
    pub satuan_signa: Option<String>,
    #[serde(default)]
    pub penggunaan: Option<String>,
    #[serde(default)]
    pub dtd: Option<String>,
    #[serde(default)]
    pub dtd_mode: Option<String>,
    #[serde(default)]
    pub dtd_satuan: Option<String>,
}

/// Isi SOAP yang sudah dinormalisasi, bersama potongan anak-anaknya.
pub struct IsiSoap {
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: Option<String>,
    pub penjamin: Option<String>,
    pub tanggal_lahir: Option<Date>,
    pub umur: Option<String>,
    pub table_data: Option<String>,
    pub sistol: Option<String>,
    pub distol: Option<String>,
    pub tensi: Option<String>,
    pub suhu: Option<String>,
    pub nadi: Option<String>,
    pub rr: Option<String>,
    pub tinggi: Option<String>,
    pub berat: Option<String>,
    pub spo2: Option<String>,
    pub lingkar_perut: Option<String>,
    pub nilai_bmi: Option<String>,
    pub status_bmi: Option<String>,
    pub jenis_alergi: Option<String>,
    pub alergi: Option<String>,
    pub eye: Option<i32>,
    pub verbal: Option<i32>,
    pub motorik: Option<i32>,
    pub htt: Option<String>,
    pub anamnesa: Option<String>,
    pub assesmen: Option<String>,
    pub expertise: Option<String>,
    pub evaluasi: Option<String>,
    pub plan: Option<String>,
    /// '1' bila resep kosong (apotek bisa lewat), '0' bila menunggu apotek.
    pub status_apotek: String,
    pub diet: Vec<ItemDiet>,
    pub tindakan: Vec<BarisTindakan>,
    pub icd10: Option<(Option<String>, Option<String>, Option<String>)>,
    pub icd9: Option<(Option<String>, Option<String>)>,
    pub obat: Vec<BarisObat>,
    pub odontogram: Vec<BarisGigi>,
}

/// Satu baris tindakan yang sudah dipasangkan dari larik masukan.
pub struct BarisTindakan {
    pub kode: String,
    pub nama: String,
    pub kategori: String,
    pub pelaksana: String,
    pub harga: String,
}

/// Satu gigi odontogram yang sudah diurai.
#[derive(Deserialize)]
pub struct BarisGigi {
    #[serde(default, rename = "toothNumber", alias = "tooth_number")]
    pub tooth_number: Option<String>,
    #[serde(default)]
    pub diagnosis: Option<String>,
    #[serde(default, rename = "diagnosisName", alias = "diagnosis_name")]
    pub diagnosis_name: Option<String>,
    #[serde(default)]
    pub procedure: Option<String>,
    #[serde(default, rename = "procedureName", alias = "procedure_name")]
    pub procedure_name: Option<String>,
}

/// Nilai turunan masukan SOAP: hasil hitungan/uraian sebelum disusun menjadi `IsiSoap`.
struct NilaiTurunan {
    tanggal_lahir: Option<Date>,
    umur: Option<String>,
    tensi: Option<String>,
    status_apotek: String,
    diet: Vec<ItemDiet>,
    obat: Vec<BarisObat>,
}

/// Normalisasi masukan SOAP: tensi dari pasangan, umur dari tanggal lahir, status apotek dari
/// ada tidaknya resep, lalu pasangkan larik tindakan.
pub fn normalisasi(input: &Masukan) -> IsiSoap {
    susun_isi_soap(input, nilai_turunan(input))
}

/// Nilai turunan masukan: tanggal lahir dan umur, tensi, status apotek dari resep, dan diet.
fn nilai_turunan(input: &Masukan) -> NilaiTurunan {
    let tanggal_lahir = input
        .tanggal_lahir
        .as_deref()
        .and_then(|teks| teks.trim().parse::<Date>().ok());
    let umur = tanggal_lahir
        .map(|lahir| domain::umur_lengkap(Some(lahir), laravel::now().date()))
        .or_else(|| input.umur.clone());
    let tensi = domain::tensi_dari_pasangan(input.tensi.as_deref(), input.sistol.as_deref(), input.distol.as_deref())
        .or_else(|| input.tensi.clone());
    let obat = input.resep_data.as_deref().map(urai_resep).unwrap_or_default();
    let status_apotek = if obat.is_empty() {
        "1".to_owned()
    } else {
        "0".to_owned()
    };
    let diet = if input.diet_list.is_empty() {
        diet_dari_larik(input)
    } else {
        input.diet_list.clone()
    };

    NilaiTurunan {
        tanggal_lahir,
        umur,
        tensi,
        status_apotek,
        diet,
        obat,
    }
}

/// Susun `IsiSoap` dari masukan mentah dan nilai turunannya.
fn susun_isi_soap(input: &Masukan, turunan: NilaiTurunan) -> IsiSoap {
    IsiSoap {
        nomor_rm: input.nomor_rm.clone(),
        nama: input.nama.clone(),
        no_rawat: input.no_rawat.clone(),
        seks: input.seks.clone(),
        penjamin: input.penjamin.clone(),
        tanggal_lahir: turunan.tanggal_lahir,
        umur: turunan.umur,
        table_data: input.table_data.clone(),
        sistol: input.sistol.clone(),
        distol: input.distol.clone(),
        tensi: turunan.tensi,
        suhu: input.suhu.clone(),
        nadi: input.nadi.clone(),
        rr: input.rr.clone(),
        tinggi: input.tinggi.clone(),
        berat: input.berat.clone(),
        spo2: input.spo2.clone(),
        lingkar_perut: input.lingkar_perut.clone(),
        nilai_bmi: input.nilai_bmi.clone(),
        status_bmi: input.status_bmi.clone(),
        jenis_alergi: input.jenis_alergi.clone(),
        alergi: input.alergi.clone(),
        eye: input.eye,
        verbal: input.verbal,
        motorik: input.motorik,
        htt: input.htt.clone(),
        anamnesa: input.anamnesa.clone(),
        assesmen: input.assesmen.clone(),
        expertise: input.expertise.clone(),
        evaluasi: input.evaluasi.clone(),
        plan: input.plan.clone(),
        status_apotek: turunan.status_apotek,
        diet: turunan.diet,
        tindakan: pasangkan_tindakan(input),
        icd10: pasangkan_icd10(input),
        icd9: pasangkan_icd9(input),
        obat: turunan.obat,
        odontogram: input.tooth_elements.as_deref().map(urai_gigi).unwrap_or_default(),
    }
}

/// Larik diet dari `diet_jenis`/`diet_anjuran`/`diet_pantangan` (bentuk simpan halaman).
fn diet_dari_larik(input: &Masukan) -> Vec<ItemDiet> {
    input
        .diet_jenis
        .iter()
        .enumerate()
        .filter(|(_, jenis)| !jenis.is_empty())
        .map(|(i, jenis)| ItemDiet {
            jenis_diet: Some(jenis.clone()),
            jenis_diet_makanan: input.diet_anjuran.get(i).cloned(),
            jenis_diet_makanan_tidak: input.diet_pantangan.get(i).cloned(),
        })
        .collect()
}

/// Pasangkan larik tindakan menurut indeks, seperti halaman lama.
fn pasangkan_tindakan(input: &Masukan) -> Vec<BarisTindakan> {
    input
        .tindakan_nama
        .iter()
        .enumerate()
        .map(|(i, nama)| BarisTindakan {
            kode: input.tindakan_kode.get(i).cloned().unwrap_or_default(),
            nama: nama.clone(),
            kategori: input.tindakan_kategori.get(i).cloned().unwrap_or_default(),
            pelaksana: input.tindakan_pelaksana.get(i).cloned().unwrap_or_default(),
            harga: input.tindakan_harga.get(i).cloned().unwrap_or_else(|| "0".to_owned()),
        })
        .collect()
}

/// Pasangan (kode, nama, prioritas) ICD-10 pertama.
fn pasangkan_icd10(input: &Masukan) -> Option<(Option<String>, Option<String>, Option<String>)> {
    input.icd10_code.first().map(|kode| {
        (
            Some(kode.clone()),
            input.icd10_name.first().cloned(),
            input.icd10_priority.first().cloned(),
        )
    })
}

/// Pasangan (kode, nama) ICD-9 pertama.
fn pasangkan_icd9(input: &Masukan) -> Option<(Option<String>, Option<String>)> {
    input
        .icd9_code
        .first()
        .map(|kode| (Some(kode.clone()), input.icd9_name.first().cloned()))
}

/// Urai JSON resep menjadi larik baris obat; resep yang tidak sah menjadi kosong.
fn urai_resep(resep: &str) -> Vec<BarisObat> {
    serde_json::from_str(resep).unwrap_or_default()
}

/// Urai JSON gigi odontogram; isi yang tidak sah menjadi kosong.
fn urai_gigi(gigi: &str) -> Vec<BarisGigi> {
    serde_json::from_str(gigi).unwrap_or_default()
}

/// Baris obat yang layak disimpan: harus menyebut nama obatnya.
pub fn obat_bernama(obat: &[BarisObat]) -> Vec<BarisObat> {
    obat.iter()
        .filter(|o| o.nama_obat.as_deref().is_some_and(|n| !n.trim().is_empty()))
        .cloned()
        .collect()
}

/// Jejak kepatuhan harga satu baris tindakan SOAP (lama `PenarikTarif::jejakBarisSoap`). Resolusi
/// matriks SK menunggu tabel tarif master termigrasi; sampai saat itu setiap baris dianggap
/// manual (harga tidak diperiksa ulang terhadap matriks).
pub fn jejak_baris_soap() -> (Option<String>, Option<String>, Option<Date>) {
    (Some("manual".to_owned()), None, None)
}

/// SO perawat `no_rawat` untuk ditampilkan pada halaman dokter/bidan.
pub async fn so_perawat(no_rawat: &str) -> laravel::Result<Option<SoPerawat>> {
    SoPerawat::query()
        .filter(SoPerawat::no_rawat.eq(no_rawat))
        .first()
        .await
}
