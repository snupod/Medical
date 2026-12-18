//! Aksi gizi: pesanan makan pasien serta penimbangan balita posyandu dengan acuan median tumbuh.
//! Mengikuti `LayananPesanGizi`, `LayananGiziKesling` (bagian gizi), dan dua controller-nya.

use std::collections::BTreeMap;

use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::validation::invalid;
use serde::Serialize;

use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::waktu;
use crate::modules::pasien::Pasien;
use crate::modules::sdm_payroll::Staff;

use super::domain::{self, KategoriGizi};
use super::models::{GiziAcuan, GiziPenimbangan, MenuMakan, PesanMakan};

/// Banyaknya baris per halaman daftar, seperti aplikasi lama.
const BARIS_PER_HALAMAN: u64 = 25;

/// Galat aturan gizi; handler membalasnya dengan flash `error` seperti lama.
fn galat(pesan: impl Into<String>) -> Galat {
    Galat::baru(JenisGalat::AturanBisnis, pesan)
}

// ---------------------------------------------------------------------------
// Pesanan makan
// ---------------------------------------------------------------------------

/// Masukan pesanan makan; bentuknya sama dengan halaman lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPesan {
    #[validate(exists(Pasien::id))]
    pub pasien_id: Option<i64>,
    #[validate(max_length(150))]
    pub pasien: Option<String>,
    #[validate(max_length(120))]
    pub label: Option<String>,
    #[validate(exists(MenuMakan::id))]
    pub menu_id: Option<i64>,
    #[validate(min_value(1))]
    pub jumlah: Option<i64>,
    #[validate(required)]
    pub tanggal: jiff::civil::Date,
    pub catatan: Option<String>,
}

/// Baris pesanan makan pada halaman (`daftar.data[]`).
#[derive(Serialize)]
pub struct BarisPesan {
    pub id: i64,
    pub pasien_id: Option<i64>,
    pub pasien: Option<String>,
    pub nomor_register: Option<String>,
    pub tanggal: String,
    pub menu_id: Option<i64>,
    pub menu: Option<BarisMenu>,
    pub label: Option<String>,
    pub jumlah: i64,
    pub catatan: Option<String>,
}

/// Baris menu makan pada halaman.
#[derive(Serialize, Clone)]
pub struct BarisMenu {
    pub id: i64,
    pub nama: String,
    pub hari: String,
    pub jenis: String,
    pub harga: f64,
}

/// Halaman pesanan gizi: menu per hari, pesanan hari ini, dan daftar pasien untuk pemilih.
pub async fn halaman_pesan() -> laravel::Result<HalamanPesan> {
    let menus: Vec<MenuMakan> = MenuMakan::query().order_by(MenuMakan::nama).get().await?;
    let hari_ini =
        waktu::tanggal(laravel::now().timestamp()).map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    let daftar = PesanMakan::query()
        .filter(PesanMakan::tanggal.eq(hari_ini))
        .order_by(PesanMakan::id)
        .paginate(BARIS_PER_HALAMAN)
        .await?;
    let mut id_menu: Vec<i64> = daftar.items().iter().filter_map(|p| p.menu_id).collect();
    id_menu.sort_unstable();
    id_menu.dedup();
    let id_pasien: Vec<i64> = daftar.items().iter().filter_map(|p| p.pasien_id).collect();
    let menus: BTreeMap<i64, BarisMenu> = menus
        .iter()
        .map(|m| {
            (
                m.id,
                BarisMenu {
                    id: m.id,
                    nama: m.nama.clone(),
                    hari: m.hari.clone(),
                    jenis: m.jenis.clone(),
                    harga: m.harga.to_f64().unwrap_or(0.0),
                },
            )
        })
        .collect();
    let pasien: BTreeMap<i64, PasienRingkas> = pasien_pilihan(&id_pasien).await?;
    let daftar = daftar.map(|p| BarisPesan {
        id: p.id,
        pasien_id: p.pasien_id,
        pasien: p.pasien.clone(),
        nomor_register: p.nomor_register.clone(),
        tanggal: p.tanggal.to_string(),
        menu_id: p.menu_id,
        menu: p.menu_id.and_then(|id| menus.get(&id).cloned()),
        label: p.label.clone(),
        jumlah: p.jumlah,
        catatan: p.catatan.clone(),
    });

    Ok(HalamanPesan {
        menus: menus.into_values().collect(),
        haris: domain::HARIS.to_vec(),
        daftar,
        pilihan_pasien: pasien.into_values().collect(),
    })
}

/// Halaman pesanan gizi beserta seluruh pilihannya.
#[derive(Serialize)]
pub struct HalamanPesan {
    pub menus: Vec<BarisMenu>,
    pub haris: Vec<&'static str>,
    pub daftar: Paginator<BarisPesan>,
    pub pilihan_pasien: Vec<PasienRingkas>,
}

/// Ringkasan pasien untuk pemilih di halaman.
#[derive(Serialize, Clone)]
pub struct PasienRingkas {
    pub id: i64,
    pub nama: String,
    pub no_rm: String,
}

/// Daftar pasien untuk pemilih, terbatas 200 baris teratas menurut nama seperti lama.
pub async fn pasien_pilihan(id_khusus: &[i64]) -> laravel::Result<BTreeMap<i64, PasienRingkas>> {
    let mut peta: BTreeMap<i64, PasienRingkas> = Pasien::query()
        .order_by(Pasien::nama)
        .limit(200)
        .get()
        .await?
        .into_iter()
        .map(|p| {
            (
                p.id,
                PasienRingkas {
                    id: p.id,
                    nama: p.nama.clone(),
                    no_rm: p.no_rm.clone(),
                },
            )
        })
        .collect();
    let mut khusus: Vec<i64> = id_khusus.to_vec();
    khusus.retain(|id| !peta.contains_key(id));
    if !khusus.is_empty() {
        peta.extend(
            Pasien::query()
                .filter(Pasien::id.is_in(khusus))
                .get()
                .await?
                .into_iter()
                .map(|p| {
                    (
                        p.id,
                        PasienRingkas {
                            id: p.id,
                            nama: p.nama.clone(),
                            no_rm: p.no_rm.clone(),
                        },
                    )
                }),
        );
    }

    Ok(peta)
}

/// Catat pesanan makan: nama pasien diisi dari data pasien bila dipilih, dan menu hari itu
/// diambil bila pesanan belum menentukan menunya.
pub async fn pesan(input: MasukanPesan, oleh: i64) -> laravel::Result<()> {
    let mut nama_pasien = input.pasien.clone();
    if let Some(id) = input.pasien_id {
        let pasien = Pasien::find(id)
            .await?
            .ok_or_else(|| laravel::Error::msg("pasien tidak ada"))?;
        nama_pasien = Some(pasien.nama.clone());
    } else {
        // Pesanan tanpa data pasien lokal memakai nama manualnya.
        nama_pasien = nama_pasien.filter(|nama| !nama.trim().is_empty());
    }

    let mut menu_id = input.menu_id;
    if menu_id.is_none() {
        menu_id = MenuMakan::query()
            .filter(MenuMakan::hari.eq(domain::nama_hari(input.tanggal)))
            .order_by(MenuMakan::id)
            .value(MenuMakan::id)
            .await?;
    }

    create!(PesanMakan {
        user_id: Some(oleh),
        nomor_register: None,
        pasien_id: input.pasien_id,
        pasien: nama_pasien,
        tanggal: input.tanggal,
        menu_id,
        label: input.label.clone(),
        jumlah: input.jumlah.unwrap_or(1),
        catatan: input.catatan.clone(),
    })
    .await?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Penimbangan balita
// ---------------------------------------------------------------------------

/// Masukan penimbangan; bentuknya sama dengan halaman lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanTimbang {
    #[validate(required, exists(Pasien::id))]
    pub pasien_id: i64,
    #[validate(required)]
    pub tanggal: jiff::civil::Date,
    #[validate(required, min_value(0), max_value(60))]
    pub umur_bulan: i32,
    #[validate(required, one_of(["L", "P"]))]
    pub jk: String,
    #[validate(required)]
    pub bb: f64,
    pub tb: Option<f64>,
    #[validate(max_length(100))]
    pub petugas: Option<String>,
    #[validate(exists(Staff::id))]
    pub petugas_id: Option<i64>,
}

/// Masukan acuan median satu bulan usia.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanAcuan {
    #[validate(required, min_value(0), max_value(60))]
    pub bulan: i32,
    #[validate(required)]
    pub bb_median_l: f64,
    #[validate(required)]
    pub bb_median_p: f64,
    #[validate(required)]
    pub tb_median_l: f64,
    #[validate(required)]
    pub tb_median_p: f64,
}

/// Baris penimbangan pada halaman (`daftar.data[]`).
#[derive(Serialize)]
pub struct BarisPenimbangan {
    pub id: i64,
    pub pasien_id: Option<i64>,
    pub nama_pasien: Option<String>,
    pub no_rm: Option<String>,
    pub tanggal: String,
    pub umur_bulan: i32,
    pub jk: String,
    pub bb: f64,
    pub tb: Option<f64>,
    pub status_bb_u: Option<String>,
    pub status_tb_u: Option<String>,
    pub status_bb_tb: Option<String>,
    pub petugas: Option<String>,
}

/// Halaman penimbangan: daftar terbaru, acuan, dan daftar petugas.
pub async fn halaman_timbang() -> laravel::Result<HalamanTimbang> {
    let daftar = GiziPenimbangan::query()
        .order_by(GiziPenimbangan::id.desc())
        .paginate(BARIS_PER_HALAMAN)
        .await?;
    let acuans: Vec<GiziAcuan> = GiziAcuan::query().order_by(GiziAcuan::bulan).get().await?;
    let petugas: Vec<BarisPetugas> = Staff::query()
        .order_by(Staff::nama)
        .limit(200)
        .get()
        .await?
        .into_iter()
        .map(|s| BarisPetugas { id: s.id, nama: s.nama })
        .collect();

    Ok(HalamanTimbang {
        daftar: daftar.map(|p| BarisPenimbangan {
            id: p.id,
            pasien_id: p.pasien_id,
            nama_pasien: p.nama_pasien.clone(),
            no_rm: p.no_rm.clone(),
            tanggal: p.tanggal.to_string(),
            umur_bulan: p.umur_bulan,
            jk: p.jk.clone(),
            bb: p.bb,
            tb: p.tb,
            status_bb_u: p.status_bb_u.clone(),
            status_tb_u: p.status_tb_u.clone(),
            status_bb_tb: p.status_bb_tb.clone(),
            petugas: p.petugas.clone(),
        }),
        acuans: acuans
            .iter()
            .map(|a| BarisAcuan {
                id: a.id,
                bulan: a.bulan,
                bb_median_l: a.bb_median_l,
                bb_median_p: a.bb_median_p,
                tb_median_l: a.tb_median_l,
                tb_median_p: a.tb_median_p,
            })
            .collect(),
        petugas,
    })
}

/// Halaman penimbangan beserta seluruh pilihannya.
#[derive(Serialize)]
pub struct HalamanTimbang {
    pub daftar: Paginator<BarisPenimbangan>,
    pub acuans: Vec<BarisAcuan>,
    pub petugas: Vec<BarisPetugas>,
}

/// Baris acuan pada halaman.
#[derive(Serialize)]
pub struct BarisAcuan {
    pub id: i64,
    pub bulan: i32,
    pub bb_median_l: f64,
    pub bb_median_p: f64,
    pub tb_median_l: f64,
    pub tb_median_p: f64,
}

/// Baris petugas pada halaman.
#[derive(Serialize)]
pub struct BarisPetugas {
    pub id: i64,
    pub nama: String,
}

/// Catat penimbangan balita; status gizinya dihitung terhadap acuan median.
pub async fn timbang(input: MasukanTimbang) -> laravel::Result<()> {
    if input.bb <= 0.0 {
        invalid!(bb => "Berat badan penimbangan harus lebih dari nol.");
    }
    if input.tb.is_some_and(|tb| tb <= 0.0) {
        invalid!(tb => "Tinggi badan penimbangan harus lebih dari nol.");
    }

    let pasien = Pasien::find(input.pasien_id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pasien tidak ada"))?;
    let acuan = acuan_untuk(input.umur_bulan).await?;
    let (status_bb_u, status_tb_u, status_bb_tb) = status_gizi(&input, &acuan);
    let (petugas, petugas_id) = petugas_penimbangan(&input).await?;

    create!(GiziPenimbangan {
        pasien_id: Some(pasien.id),
        nama_pasien: Some(pasien.nama.clone()),
        no_rm: Some(pasien.no_rm.clone()),
        tanggal: input.tanggal,
        umur_bulan: input.umur_bulan,
        jk: input.jk.clone(),
        bb: input.bb,
        tb: input.tb,
        status_bb_u: Some(status_bb_u.value().to_owned()),
        status_tb_u: status_tb_u.map(KategoriGizi::value).map(str::to_owned),
        status_bb_tb: Some(status_bb_tb.value().to_owned()),
        petugas,
        petugas_id,
    })
    .await?;

    Ok(())
}

/// Status gizi penimbangan terhadap acuan median sesuai jenis kelamin: status BB/U, TB/U
/// (bila tinggi badan terisi positif), dan gabungan BB/TB.
fn status_gizi(input: &MasukanTimbang, acuan: &GiziAcuan) -> (KategoriGizi, Option<KategoriGizi>, KategoriGizi) {
    let perempuan = input.jk == "P";
    let bb_median = if perempuan {
        acuan.bb_median_p
    } else {
        acuan.bb_median_l
    };
    let tb_median = if perempuan {
        acuan.tb_median_p
    } else {
        acuan.tb_median_l
    };
    let rasio_bb = if bb_median > 0.0 { input.bb / bb_median } else { 0.0 };
    let status_bb_u = domain::kategori_gizi(rasio_bb);
    let mut status_tb_u = None;
    let mut status_bb_tb = status_bb_u;
    if let Some(tb) = input.tb.filter(|tb| *tb > 0.0) {
        let rasio_tb = if tb_median > 0.0 { tb / tb_median } else { 0.0 };
        status_tb_u = Some(domain::kategori_gizi(rasio_tb));
        status_bb_tb = domain::kategori_gizi(rasio_bb.min(rasio_tb));
    }

    (status_bb_u, status_tb_u, status_bb_tb)
}

/// Nama petugas tetap sinkron dengan master bila idnya dipilih.
async fn petugas_penimbangan(input: &MasukanTimbang) -> laravel::Result<(Option<String>, Option<i64>)> {
    let mut petugas = input.petugas.clone().filter(|nama| !nama.trim().is_empty());
    let mut petugas_id = input.petugas_id;
    if let Some(id) = petugas_id {
        petugas = Some(
            Staff::find(id)
                .await?
                .ok_or_else(|| laravel::Error::msg("petugas tidak ada"))?
                .nama,
        );
    } else {
        petugas_id = None;
    }

    Ok((petugas, petugas_id))
}

/// Acuan median untuk umur tertentu: yang persis sama, atau yang paling dekat umurnya.
async fn acuan_untuk(umur: i32) -> laravel::Result<GiziAcuan> {
    if let Some(acuan) = GiziAcuan::query().filter(GiziAcuan::bulan.eq(umur)).first().await? {
        return Ok(acuan);
    }

    let mut kandidat: Vec<GiziAcuan> = GiziAcuan::query().order_by(GiziAcuan::bulan).get().await?;
    kandidat.sort_by_key(|acuan| (acuan.bulan - umur).abs());

    kandidat
        .into_iter()
        .next()
        .ok_or_else(|| ke_framework(galat("Acuan gizi belum tersedia untuk umur tersebut.")))
}

/// Simpan atau perbarui acuan median satu bulan usia.
pub async fn kelola_acuan(input: MasukanAcuan) -> laravel::Result<()> {
    match GiziAcuan::query()
        .filter(GiziAcuan::bulan.eq(input.bulan))
        .first()
        .await?
    {
        Some(mut acuan) => {
            update!(acuan {
                bb_median_l: input.bb_median_l,
                bb_median_p: input.bb_median_p,
                tb_median_l: input.tb_median_l,
                tb_median_p: input.tb_median_p,
            })
            .await?;
        }
        None => {
            create!(GiziAcuan {
                bulan: input.bulan,
                bb_median_l: input.bb_median_l,
                bb_median_p: input.bb_median_p,
                tb_median_l: input.tb_median_l,
                tb_median_p: input.tb_median_p,
            })
            .await?;
        }
    }

    Ok(())
}

/// Kegagalan inti menjadi galat framework dengan status HTTP sesuai kategorinya.
fn ke_framework(galat: Galat) -> laravel::Error {
    crate::adaptor::galat::ke_galat_framework(galat)
}
