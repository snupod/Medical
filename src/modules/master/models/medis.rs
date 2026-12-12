//! Model master medis yang dibaca modul lain: ICD-10/9-CM, komponen GCS, alergi, sarana
//! rujukan, dan master radiologi. Dibaca lewat API publik `master::medis`.

use laravel::model::model;
use laravel::time::Timestamp;

/// Master ICD-10: diagnosa beserta penanda perlu rujuknya.
#[model(table = "icd10s")]
pub struct Icd10 {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    /// YA | TIDAK, seperti nilai aplikasi lama.
    pub perlu_rujuk: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Master ICD-9-CM: tindakan.
#[model(table = "icd9s")]
pub struct Icd9 {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu pilihan komponen GCS (mata, verbal, atau motorik) beserta skornya.
#[model(table = "gcs_eyes")]
pub struct GcsEye {
    pub id: i64,
    pub nama: String,
    pub skor: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu pilihan komponen verbal GCS.
#[model(table = "gcs_verbals")]
pub struct GcsVerbal {
    pub id: i64,
    pub nama: String,
    pub skor: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu pilihan komponen motorik GCS.
#[model(table = "gcs_motoriks")]
pub struct GcsMotorik {
    pub id: i64,
    pub nama: String,
    pub skor: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu tingkat kesadaran GCS beserta kodenya.
#[model(table = "gcs_kesadarans")]
pub struct GcsKesadaran {
    pub id: i64,
    pub nama: String,
    pub skor: String,
    pub kode: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Master alergi: kode, jenis, dan namanya.
#[model]
pub struct Alergi {
    pub id: i64,
    pub kode: String,
    pub jenis_alergi: String,
    pub nama: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Master sarana rujukan: nama dan kodenyanya.
#[model]
pub struct Sarana {
    pub id: i64,
    pub nama: String,
    pub kode: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Master jenis radiologi.
#[model(table = "radiologi_jenis")]
pub struct RadiologiJenis {
    pub id: i64,
    pub nama: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Master pemeriksaan radiologi menurut jenisnya.
#[model(table = "radiologi_pemeriksaans")]
pub struct RadiologiPemeriksaan {
    pub id: i64,
    pub nama: String,
    pub id_jenis: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Master jenis diet untuk dropdown diet SOAP.
#[model]
pub struct JenisDiet {
    pub id: i64,
    pub nama: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Master makanan untuk dropdown anjuran dan pantangan diet SOAP.
#[model]
pub struct Makanan {
    pub id: i64,
    pub nama: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Master HTT pemeriksaan untuk dropdown pemeriksaan SOAP; subpemeriksaannya pilihan turunannya.
#[model(table = "htt_pemeriksaans")]
pub struct HttPemeriksaan {
    pub id: i64,
    pub nama_pemeriksaan: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu subpemeriksaan dari satu HTT pemeriksaan.
#[model(table = "htt_subpemeriksaans")]
pub struct HttSubpemeriksaan {
    pub id: i64,
    pub nama: String,
    pub htt_pemeriksaan_id: i64,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Master penggunaan obat untuk dropdown resep SOAP.
#[model]
pub struct PenggunaanObat {
    pub id: i64,
    pub nama: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
