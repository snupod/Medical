//! Enam layanan operasional: ruang khusus, CSSD, bank darah, jenazah, ambulance, dan laundry.
//! Masing-masing daftar, tambah, ubah, hapus dengan pesan yang sama seperti lama.

use jiff::civil::Date;
use laravel::model::create;

use serde_json::Value;

use crate::kernel::galat::{Galat, JenisGalat};

use super::models::{Ambulance, BankDarah, CssdPaket, Jenazah, Laundry, LayananKhusus};

/// Saringan daftar yang sama bentuknya untuk keenam layanan: satu kata kunci `q`.
#[laravel::query]
pub struct Saringan {
    pub q: Option<String>,
}

/// Masukan ruang layanan khusus.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanRuang {
    #[validate(required, one_of(["ICU", "HCU", "NICU", "HD"]))]
    pub jenis: String,
    pub ruang_id: Option<i64>,
    #[validate(required, max_length(100))]
    pub nama_ruang: String,
    pub kapasitas: Option<i32>,
    pub terisi: Option<i32>,
    pub aktif: Option<bool>,
}

/// Daftar ruang layanan khusus berpaginasi beserta saringan katanya.
pub async fn halaman_ruang(saringan: &Saringan) -> laravel::Result<Vec<LayananKhusus>> {
    let kata = saringan.q.clone().unwrap_or_default();
    let mut cari = LayananKhusus::query()
        .order_by(LayananKhusus::jenis)
        .order_by(LayananKhusus::nama_ruang)
        .limit(500);
    if !kata.is_empty() {
        cari = cari.filter(
            LayananKhusus::jenis.like(format!("%{kata}%")) | LayananKhusus::nama_ruang.like(format!("%{kata}%")),
        );
    }
    cari.get().await
}

/// Tambah ruang layanan khusus; jenis dan nama ruangnya unik bersama.
pub async fn tambah_ruang(masukan: &MasukanRuang) -> laravel::Result<()> {
    let nama = masukan.nama_ruang.trim().to_owned();
    let bentrok = LayananKhusus::query()
        .filter(LayananKhusus::jenis.eq(&masukan.jenis) & LayananKhusus::nama_ruang.eq(&nama))
        .exists()
        .await?;
    if bentrok {
        return Err(galat_field(
            "nama_ruang",
            "Ruang tersebut sudah terdaftar pada jenis ini.",
        ));
    }
    create!(LayananKhusus {
        ruang_id: masukan.ruang_id,
        jenis: masukan.jenis.clone(),
        nama_ruang: nama,
        kapasitas: masukan.kapasitas.unwrap_or(0),
        terisi: masukan.terisi.unwrap_or(0),
        aktif: masukan.aktif.unwrap_or(true),
    })
    .await?;
    Ok(())
}

/// Perbarui satu ruang layanan khusus.
pub async fn ubah_ruang(id: i64, masukan: &MasukanRuang) -> laravel::Result<()> {
    let mut ruang = LayananKhusus::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Ruang tidak ditemukan."))?;
    let nama = masukan.nama_ruang.trim().to_owned();
    let bentrok = LayananKhusus::query()
        .filter(
            LayananKhusus::jenis.eq(&masukan.jenis) & LayananKhusus::nama_ruang.eq(&nama) & LayananKhusus::id.ne(id),
        )
        .exists()
        .await?;
    if bentrok {
        return Err(galat_field(
            "nama_ruang",
            "Ruang tersebut sudah terdaftar pada jenis ini.",
        ));
    }
    laravel::model::update!(ruang {
        ruang_id: masukan.ruang_id,
        jenis: masukan.jenis.clone(),
        nama_ruang: nama,
        kapasitas: masukan.kapasitas.unwrap_or(ruang.kapasitas),
        terisi: masukan.terisi.unwrap_or(ruang.terisi),
        aktif: masukan.aktif.unwrap_or(ruang.aktif),
    })
    .await?;
    Ok(())
}

/// Hapus satu ruang layanan khusus.
pub async fn hapus_ruang(id: i64) -> laravel::Result<()> {
    let ruang = LayananKhusus::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Ruang tidak ditemukan."))?;
    ruang.delete().await?;
    Ok(())
}

/// Masukan paket CSSD.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanCssd {
    #[validate(required, max_length(120))]
    pub nama_paket: String,
    #[validate(max_length(40))]
    pub jenis: Option<String>,
    #[validate(one_of(["kotor", "cuci", "steril", "distribusi", "rusak"]))]
    pub status: Option<String>,
    pub tanggal_status: Option<Date>,
    pub catatan: Option<String>,
}

/// Daftar paket CSSD berpaginasi beserta saringan katanya.
pub async fn halaman_cssd(saringan: &Saringan) -> laravel::Result<Vec<CssdPaket>> {
    let kata = saringan.q.clone().unwrap_or_default();
    let mut cari = CssdPaket::query().order_by(CssdPaket::id.desc()).limit(500);
    if !kata.is_empty() {
        cari =
            cari.filter(CssdPaket::nama_paket.like(format!("%{kata}%")) | CssdPaket::jenis.like(format!("%{kata}%")));
    }
    cari.get().await
}

/// Tambah paket CSSD.
pub async fn tambah_cssd(masukan: &MasukanCssd) -> laravel::Result<()> {
    create!(CssdPaket {
        nama_paket: masukan.nama_paket.clone(),
        jenis: masukan.jenis.clone(),
        status: masukan.status.clone().unwrap_or_else(|| "kotor".to_owned()),
        tanggal_status: masukan.tanggal_status,
        catatan: masukan.catatan.clone(),
    })
    .await?;
    Ok(())
}

/// Perbarui satu paket CSSD.
pub async fn ubah_cssd(id: i64, masukan: &MasukanCssd) -> laravel::Result<()> {
    let mut paket = CssdPaket::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Paket tidak ditemukan."))?;
    let status_lama = paket.status.clone();
    laravel::model::update!(paket {
        nama_paket: masukan.nama_paket.clone(),
        jenis: masukan.jenis.clone(),
        status: masukan.status.clone().unwrap_or(status_lama),
        tanggal_status: masukan.tanggal_status,
        catatan: masukan.catatan.clone(),
    })
    .await?;
    Ok(())
}

/// Hapus satu paket CSSD.
pub async fn hapus_cssd(id: i64) -> laravel::Result<()> {
    let paket = CssdPaket::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Paket tidak ditemukan."))?;
    paket.delete().await?;
    Ok(())
}

/// Masukan stok bank darah.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanDarah {
    #[validate(required, one_of(["A", "B", "AB", "O"]))]
    pub golongan: String,
    #[validate(required, one_of(["+", "-"]))]
    pub rhesus: String,
    #[validate(required, max_length(40))]
    pub komponen: String,
    pub jumlah_kantong: Option<i32>,
    pub kedaluwarsa: Option<Date>,
}

/// Daftar stok bank darah beserta saringan golongan/komponennya.
pub async fn halaman_darah(saringan: &Saringan) -> laravel::Result<Vec<BankDarah>> {
    let kata = saringan.q.clone().unwrap_or_default();
    let mut cari = BankDarah::query()
        .order_by(BankDarah::golongan)
        .order_by(BankDarah::komponen)
        .limit(500);
    if !kata.is_empty() {
        cari =
            cari.filter(BankDarah::golongan.like(format!("%{kata}%")) | BankDarah::komponen.like(format!("%{kata}%")));
    }
    cari.get().await
}

/// Tambah stok bank darah.
pub async fn tambah_darah(masukan: &MasukanDarah) -> laravel::Result<()> {
    create!(BankDarah {
        golongan: masukan.golongan.clone(),
        rhesus: masukan.rhesus.clone(),
        komponen: masukan.komponen.clone(),
        jumlah_kantong: masukan.jumlah_kantong.unwrap_or(0),
        kedaluwarsa: masukan.kedaluwarsa,
    })
    .await?;
    Ok(())
}

/// Perbarui satu stok bank darah.
pub async fn ubah_darah(id: i64, masukan: &MasukanDarah) -> laravel::Result<()> {
    let mut stok = BankDarah::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Stok tidak ditemukan."))?;
    laravel::model::update!(stok {
        golongan: masukan.golongan.clone(),
        rhesus: masukan.rhesus.clone(),
        komponen: masukan.komponen.clone(),
        jumlah_kantong: masukan.jumlah_kantong.unwrap_or(stok.jumlah_kantong),
        kedaluwarsa: masukan.kedaluwarsa,
    })
    .await?;
    Ok(())
}

/// Hapus satu stok bank darah.
pub async fn hapus_darah(id: i64) -> laravel::Result<()> {
    let stok = BankDarah::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Stok tidak ditemukan."))?;
    stok.delete().await?;
    Ok(())
}

/// Masukan penitipan jenazah.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanJenazah {
    pub pasien_id: Option<i64>,
    pub ruang_id: Option<i64>,
    #[validate(required, max_length(150))]
    pub nama: String,
    #[validate(max_length(20))]
    pub no_rm: Option<String>,
    #[validate(required)]
    pub tanggal_masuk: Date,
    pub tanggal_keluar: Option<Date>,
    pub status: Option<String>,
    #[validate(max_length(150))]
    pub penanggung_jawab: Option<String>,
}

/// Daftar penitipan jenazah beserta saringan katanya.
pub async fn halaman_jenazah(saringan: &Saringan) -> laravel::Result<Vec<Value>> {
    let kata = saringan.q.clone().unwrap_or_default();
    let mut cari = Jenazah::query().order_by(Jenazah::tanggal_masuk.desc()).limit(500);
    if !kata.is_empty() {
        cari = cari.filter(Jenazah::nama.like(format!("%{kata}%")) | Jenazah::no_rm.like(format!("%{kata}%")));
    }
    let baris = cari.get().await?;
    let id: Vec<i64> = baris.iter().filter_map(|j| j.pasien_id).collect();
    let pasien = super::layanan::pasien_snapshot(&id).await?;
    Ok(baris
        .iter()
        .map(|j| {
            serde_json::json!({
                "id": j.id, "nama": j.nama, "no_rm": j.no_rm, "status": j.status,
                "tanggal_masuk": j.tanggal_masuk.to_string(),
                "tanggal_keluar": j.tanggal_keluar.map(|t| t.to_string()),
                "penanggung_jawab": j.penanggung_jawab,
                "pasien": j.pasien_id.and_then(|id| pasien.get(&id).cloned()),
            })
        })
        .collect())
}

/// Tambah penitipan jenazah; identitas dari master pasien bila dipilih.
pub async fn tambah_jenazah(masukan: &MasukanJenazah) -> laravel::Result<()> {
    let (nama, no_rm) = identitas_jenazah(masukan).await?;
    create!(Jenazah {
        pasien_id: masukan.pasien_id,
        ruang_id: masukan.ruang_id,
        nama,
        no_rm,
        tanggal_masuk: tengah_malam(masukan.tanggal_masuk)?,
        tanggal_keluar: None,
        status: masukan.status.clone().unwrap_or_else(|| "dititip".to_owned()),
        penanggung_jawab: masukan.penanggung_jawab.clone(),
    })
    .await?;
    Ok(())
}

/// Perbarui satu penitipan jenazah.
pub async fn ubah_jenazah(id: i64, masukan: &MasukanJenazah) -> laravel::Result<()> {
    let mut jenazah = Jenazah::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Penitipan tidak ditemukan."))?;
    let (nama, no_rm) = identitas_jenazah(masukan).await?;
    let status_lama = jenazah.status.clone();
    laravel::model::update!(jenazah {
        pasien_id: masukan.pasien_id,
        ruang_id: masukan.ruang_id,
        nama,
        no_rm,
        tanggal_masuk: tengah_malam(masukan.tanggal_masuk)?,
        status: masukan.status.clone().unwrap_or(status_lama),
        penanggung_jawab: masukan.penanggung_jawab.clone(),
    })
    .await?;
    Ok(())
}

/// Hapus satu penitipan jenazah.
pub async fn hapus_jenazah(id: i64) -> laravel::Result<()> {
    let jenazah = Jenazah::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Penitipan tidak ditemukan."))?;
    jenazah.delete().await?;
    Ok(())
}

/// Serah terima jenazah: catat waktu keluar dan status akhirnya.
pub async fn keluarkan_jenazah(id: i64, status: &str) -> laravel::Result<()> {
    let mut jenazah = Jenazah::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Penitipan tidak ditemukan."))?;
    laravel::model::update!(jenazah {
        status: status.to_owned(),
        tanggal_keluar: Some(crate::adaptor::waktu::sekarang()),
    })
    .await?;
    Ok(())
}

/// Masukan armada ambulance.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanAmbulance {
    pub supir_id: Option<i64>,
    #[validate(required, max_length(15))]
    pub nopol: String,
    #[validate(max_length(120))]
    pub supir: Option<String>,
    pub status: Option<String>,
    pub tarif_per_km: Option<f64>,
}

/// Daftar armada ambulance beserta saringan katanya.
pub async fn halaman_ambulance(saringan: &Saringan) -> laravel::Result<Vec<Value>> {
    let kata = saringan.q.clone().unwrap_or_default();
    let mut cari = Ambulance::query().order_by(Ambulance::nopol).limit(500);
    if !kata.is_empty() {
        cari = cari.filter(Ambulance::nopol.like(format!("%{kata}%")) | Ambulance::supir.like(format!("%{kata}%")));
    }
    let baris = cari.get().await?;
    Ok(baris
        .iter()
        .map(|a| {
            serde_json::json!({
                "id": a.id, "supir_id": a.supir_id, "nopol": a.nopol, "supir": a.supir,
                "status": a.status, "tarif_per_km": a.tarif_per_km.to_f64().unwrap_or(0.0),
            })
        })
        .collect())
}

/// Tambah armada ambulance; nopolnya unik dan supirnya mengikuti master pegawai.
pub async fn tambah_ambulance(masukan: &MasukanAmbulance) -> laravel::Result<()> {
    let (supir, supir_id) = identitas_supir(masukan).await?;
    if Ambulance::query()
        .filter(Ambulance::nopol.eq(&masukan.nopol))
        .exists()
        .await?
    {
        return Err(galat_field("nopol", "Nomor polisi sudah terdaftar."));
    }
    create!(Ambulance {
        supir_id,
        nopol: masukan.nopol.clone(),
        supir,
        status: masukan.status.clone().unwrap_or_else(|| "siaga".to_owned()),
        tarif_per_km: masukan
            .tarif_per_km
            .map(|v| laravel::numeric::Decimal::try_from(v).unwrap_or_default())
            .unwrap_or_default(),
    })
    .await?;
    Ok(())
}

/// Perbarui satu armada ambulance.
pub async fn ubah_ambulance(id: i64, masukan: &MasukanAmbulance) -> laravel::Result<()> {
    let mut ambulance = Ambulance::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Armada tidak ditemukan."))?;
    let (supir, supir_id) = identitas_supir(masukan).await?;
    let bentrok = Ambulance::query()
        .filter(Ambulance::nopol.eq(&masukan.nopol) & Ambulance::id.ne(id))
        .exists()
        .await?;
    if bentrok {
        return Err(galat_field("nopol", "Nomor polisi sudah terdaftar."));
    }
    let status_lama = ambulance.status.clone();
    let tarif_lama = ambulance.tarif_per_km.clone();
    laravel::model::update!(ambulance {
        supir_id,
        nopol: masukan.nopol.clone(),
        supir,
        status: masukan.status.clone().unwrap_or(status_lama),
        tarif_per_km: masukan
            .tarif_per_km
            .map(|v| laravel::numeric::Decimal::try_from(v).unwrap_or_default())
            .unwrap_or(tarif_lama),
    })
    .await?;
    Ok(())
}

/// Hapus satu armada ambulance.
pub async fn hapus_ambulance(id: i64) -> laravel::Result<()> {
    let ambulance = Ambulance::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Armada tidak ditemukan."))?;
    ambulance.delete().await?;
    Ok(())
}

/// Masukan catatan laundry.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanLaundry {
    #[validate(required, max_length(80))]
    pub jenis_linen: String,
    #[validate(min_value(0))]
    pub qty_kotor: Option<i32>,
    #[validate(min_value(0))]
    pub qty_bersih: Option<i32>,
    #[validate(required)]
    pub tanggal: Date,
    pub catatan: Option<String>,
}

/// Daftar catatan laundry beserta saringan katanya.
pub async fn halaman_laundry(saringan: &Saringan) -> laravel::Result<Vec<Laundry>> {
    let kata = saringan.q.clone().unwrap_or_default();
    let mut cari = Laundry::query().order_by(Laundry::tanggal.desc()).limit(500);
    if !kata.is_empty() {
        let like = Laundry::jenis_linen.like(format!("%{kata}%"));
        cari = match kata.parse::<jiff::civil::Date>() {
            Ok(tanggal) => cari.filter(like | Laundry::tanggal.eq(tanggal)),
            Err(_) => cari.filter(like),
        };
    }
    cari.get().await
}

/// Tambah catatan laundry.
pub async fn tambah_laundry(masukan: &MasukanLaundry) -> laravel::Result<()> {
    create!(Laundry {
        jenis_linen: masukan.jenis_linen.clone(),
        qty_kotor: masukan.qty_kotor.unwrap_or(0),
        qty_bersih: masukan.qty_bersih.unwrap_or(0),
        tanggal: masukan.tanggal,
        catatan: masukan.catatan.clone(),
    })
    .await?;
    Ok(())
}

/// Perbarui satu catatan laundry.
pub async fn ubah_laundry(id: i64, masukan: &MasukanLaundry) -> laravel::Result<()> {
    let mut catatan = Laundry::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Catatan tidak ditemukan."))?;
    laravel::model::update!(catatan {
        jenis_linen: masukan.jenis_linen.clone(),
        qty_kotor: masukan.qty_kotor.unwrap_or(catatan.qty_kotor),
        qty_bersih: masukan.qty_bersih.unwrap_or(catatan.qty_bersih),
        tanggal: masukan.tanggal,
        catatan: masukan.catatan.clone(),
    })
    .await?;
    Ok(())
}

/// Hapus satu catatan laundry.
pub async fn hapus_laundry(id: i64) -> laravel::Result<()> {
    let catatan = Laundry::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("Catatan tidak ditemukan."))?;
    catatan.delete().await?;
    Ok(())
}

/// Identitas jenazah: nama dan no. RM dari pasien bila dipilih, selain itu dari form.
async fn identitas_jenazah(masukan: &MasukanJenazah) -> laravel::Result<(String, Option<String>)> {
    match masukan.pasien_id {
        Some(id) => {
            let pasien = crate::modules::pasien::Pasien::find(id)
                .await?
                .ok_or_else(|| laravel::Error::msg("Pasien tidak ditemukan."))?;
            Ok((pasien.nama, Some(pasien.no_rm)))
        }
        None => Ok((masukan.nama.clone(), masukan.no_rm.clone())),
    }
}

/// Nama supir dari pegawai bila dipilih; tanpa pegawai mengikuti form.
async fn identitas_supir(masukan: &MasukanAmbulance) -> laravel::Result<(Option<String>, Option<i64>)> {
    match masukan.supir_id {
        Some(id) => {
            let pegawai = crate::modules::sdm_payroll::Staff::find(id)
                .await?
                .ok_or_else(|| laravel::Error::msg("Pegawai tidak ditemukan."))?;
            Ok((Some(pegawai.nama), Some(id)))
        }
        None => Ok((masukan.supir.clone(), None)),
    }
}

/// Galat pada satu field; menjawab seperti `back()->withErrors` lama.
fn galat_field(field: &str, pesan: &str) -> laravel::Error {
    Galat::baru(JenisGalat::TidakValid, format!("{field}: {pesan}")).into()
}

/// Tanggal pilihan form menjadi waktu tengah malam UTC pada kolom tanggal-waktu.
pub fn tengah_malam(tanggal: Date) -> laravel::Result<laravel::time::Timestamp> {
    Ok(tanggal
        .to_datetime(jiff::civil::time(0, 0, 0, 0))
        .in_tz("UTC")
        .map_err(|e| laravel::Error::msg(e.to_string()))?
        .timestamp())
}

/// Nama pasien dan no. RM per id; dipakai snapshot daftar jenazah dan ICU/HD.
pub async fn pasien_snapshot(id: &[i64]) -> laravel::Result<std::collections::BTreeMap<i64, serde_json::Value>> {
    if id.is_empty() {
        return Ok(Default::default());
    }
    let baris = crate::modules::pasien::Pasien::query()
        .filter(crate::modules::pasien::Pasien::id.is_in(id.to_vec()))
        .get()
        .await?;
    Ok(baris
        .into_iter()
        .map(|p| {
            (
                p.id,
                serde_json::json!({ "id": p.id, "nama": p.nama, "no_rm": p.no_rm }),
            )
        })
        .collect())
}
