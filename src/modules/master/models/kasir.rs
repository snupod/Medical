//! Model master yang dikonsumsi halaman kasir dan form laboratorium: kategori tindakan,
//! tindakan, dan group lab. Dibaca lewat API publik `master::medis_kasir`.

use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

/// Kategori tindakan medis.
#[model]
pub struct KategoriTindakan {
    pub id: i64,
    pub nama: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Tindakan medis beserta tarifnya; `kategori_id` menunjuk kategorinya.
#[model]
pub struct Tindakan {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub kategori_id: Option<i64>,
    pub tarif_dokter: Decimal,
    pub tarif_perawat: Decimal,
    pub tarif_total: Decimal,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Group laboratorium: paket parameter yang dipilih sekali klik.
#[model(table = "master_group_labs")]
pub struct GroupLab {
    pub id: i64,
    pub nama: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Item group lab: satu parameter di dalam satu group, berurutan.
#[model(table = "master_group_tindakan_labs")]
pub struct GroupLabItem {
    pub id: i64,
    pub group_id: i64,
    pub parameter_id: i64,
    pub urutan: i16,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
