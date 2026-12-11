//! Aksi aset (`Aset_Controller` aplikasi lama): daftar aset, penerimaan, perpindahan
//! lokasi, dan opname fisik; depresiasinya dihitung di [`super::domain`].

use jiff::civil::Date;
use laravel::db::values;
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::numeric::Decimal;
use serde_json::json;

use super::domain::KONDISI_ASET;
use super::models::{Aset, AsetOpname, AsetPindah};

/// Masukan penerimaan aset.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanAset {
    #[validate(required, max_length(30))]
    pub nomor: String,
    #[validate(required, max_length(150))]
    pub nama: String,
    #[validate(required, max_length(60))]
    pub kategori: String,
    #[validate(min_value(0))]
    pub harga_beli: Option<f64>,
    pub umur_tahun: Option<i64>,
    pub tanggal_terima: Option<Date>,
    #[validate(max_length(120))]
    pub lokasi: Option<String>,
    pub kondisi: Option<String>,
}

/// Masukan perpindahan aset.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPindah {
    #[validate(required, max_length(120))]
    pub lokasi_baru: String,
    pub tanggal: Option<Date>,
    pub catatan: Option<String>,
}

/// Masukan opname fisik aset.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanOpnameAset {
    pub petugas_id: Option<i64>,
    pub tanggal: Option<Date>,
    pub fisik_ada: Option<bool>,
    pub kondisi: Option<String>,
    #[validate(max_length(120))]
    pub petugas: Option<String>,
    pub catatan: Option<String>,
}

/// Halaman aset: daftar aset, riwayat pindah, opname, dan pilihan petugas.
pub async fn halaman() -> laravel::Result<Page> {
    let daftar = Aset::query().order_by(Aset::id.desc()).paginate(25).await?;
    let pindah: Vec<AsetPindah> = AsetPindah::query()
        .order_by(AsetPindah::id.desc())
        .limit(50)
        .get()
        .await?;
    let opname: Vec<AsetOpname> = AsetOpname::query()
        .order_by(AsetOpname::id.desc())
        .limit(50)
        .get()
        .await?;
    let petugas: Vec<crate::modules::sdm_payroll::Staff> = crate::modules::sdm_payroll::Staff::query()
        .order_by(crate::modules::sdm_payroll::Staff::nama)
        .limit(200)
        .get()
        .await?;
    let petugas_ringkas: Vec<serde_json::Value> = petugas
        .into_iter()
        .map(|s| json!({ "id": s.id, "nama": s.nama }))
        .collect();

    Ok(inertia::render(
        "module/aset/index",
        json!({
            "daftar": serde_json::to_value(&daftar).expect("aset terserialisasi"),
            "asetsPindah": serde_json::to_value(&pindah).expect("pindah terserialisasi"),
            "opnames": serde_json::to_value(&opname).expect("opname terserialisasi"),
            "petugas": petugas_ringkas,
        }),
    ))
}

/// Tambah aset baru.
pub async fn tambah(masukan: MasukanAset) -> laravel::Result<()> {
    if let Some(kondisi) = masukan.kondisi.as_deref() {
        pastikan_kondisi(kondisi)?;
    }

    create!(Aset {
        nomor: masukan.nomor,
        nama: masukan.nama,
        kategori: masukan.kategori,
        harga_beli: Decimal::try_from(masukan.harga_beli.unwrap_or(0.0)).unwrap_or_default(),
        umur_tahun: masukan.umur_tahun,
        tanggal_terima: masukan.tanggal_terima,
        lokasi: masukan.lokasi,
        kondisi: masukan.kondisi.clone().unwrap_or_else(|| "baik".to_owned()),
    })
    .await?;

    Ok(())
}

/// Pindahkan lokasi aset dan catat riwayatnya; tanpa tanggal, hari ini dipakai.
pub async fn pindahkan(id: i64, masukan: MasukanPindah) -> laravel::Result<()> {
    let mut aset = Aset::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    let tanggal = masukan.tanggal.unwrap_or_else(super::pengaturan_gudang::hari_ini);

    create!(AsetPindah {
        aset_id: aset.id,
        lokasi_baru: masukan.lokasi_baru.clone(),
        tanggal,
        catatan: masukan.catatan.clone(),
    })
    .await?;
    aset.update_values(values! { lokasi: Some(masukan.lokasi_baru) })
        .await?;

    Ok(())
}

/// Catat opname fisik aset; kondisi aset diselaraskan, fisik tiada berarti hilang.
pub async fn opname(id: i64, masukan: MasukanOpnameAset) -> laravel::Result<()> {
    let mut aset = Aset::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    let fisik_ada = masukan.fisik_ada.unwrap_or(true);
    let kondisi = if fisik_ada {
        masukan.kondisi.clone().unwrap_or_else(|| "baik".to_owned())
    } else {
        "hilang".to_owned()
    };
    pastikan_kondisi(&kondisi)?;

    let tanggal = masukan.tanggal.unwrap_or_else(super::pengaturan_gudang::hari_ini);
    let petugas = masukan.petugas.clone().or(petugas_pegawai(masukan.petugas_id).await?);

    create!(AsetOpname {
        aset_id: aset.id,
        tanggal,
        fisik_ada,
        kondisi: kondisi.clone(),
        petugas,
        petugas_id: masukan.petugas_id,
        catatan: masukan.catatan,
    })
    .await?;
    aset.update_values(values! { kondisi: kondisi }).await?;

    Ok(())
}

/// Kondisi harus salah satu yang dikenal, seperti `in:...` aplikasi lama.
fn pastikan_kondisi(kondisi: &str) -> Result<(), laravel::Error> {
    if KONDISI_ASET.contains(&kondisi) {
        Ok(())
    } else {
        Err(super::pengaturan_gudang::ke_galat_aturan(format!(
            "Kondisi {kondisi} tidak dikenal."
        )))
    }
}

/// Nama petugas dari pegawainya bila dipilih.
async fn petugas_pegawai(petugas_id: Option<i64>) -> laravel::Result<Option<String>> {
    let Some(id) = petugas_id else { return Ok(None) };

    Ok(crate::modules::sdm_payroll::Staff::find(id).await?.map(|s| s.nama))
}
