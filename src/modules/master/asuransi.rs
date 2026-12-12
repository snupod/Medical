//! CRUD asuransi: banyak kolom, relasi opsional ke bank, dan daftar dengan eager load.
//! Mengikuti `Asuransi_Controller` aplikasi lama.

use laravel::auth::Authenticate;
use laravel::db::values;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::{ValidRequest, invalid};
use serde::Serialize;

use crate::modules::akses::{User, can};

use super::domain;
use super::models::{Asuransi, Bank};

/// Satu baris asuransi di prop daftar.
#[derive(Serialize)]
pub struct BarisAsuransi {
    pub id: i64,
    pub nama: String,
    pub jenis_asuransi: String,
    pub bank: Option<String>,
    pub no_rekening: Option<String>,
}

/// Masukan asuransi; bidang wajib mengikuti validasi `store` aplikasi lama.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(required)]
    pub jenis_asuransi: String,
    #[validate(required)]
    pub verif_pasien: String,
    #[validate(required)]
    pub filter_obat: String,
    /// Tanggal teks `YYYY-MM-DD` di lama; kini kolom tanggal (lihat `PERUBAHAN`).
    #[validate(required)]
    pub tanggal_mulai: String,
    #[validate(required)]
    pub tanggal_akhir: String,
    pub kode: Option<String>,
    pub alamat_asuransi: Option<String>,
    pub no_telp_asuransi: Option<String>,
    pub faksimil: Option<String>,
    pub pic: Option<String>,
    pub no_telp_pic: Option<String>,
    pub jabatan_pic: Option<String>,
    pub bank: Option<String>,
    pub no_rekening: Option<String>,
    /// Id bank yang dirujuk; harus benar-benar ada bila dikirim.
    pub bank_id: Option<i64>,
}

/// Tanggal teks menjadi tanggal; kesalahan bentuknya menjadi pesan galat validasi.
fn tanggal(teks: &str, bahasa: crate::kernel::bahasa::Bahasa) -> Result<jiff::civil::Date, String> {
    teks.parse::<jiff::civil::Date>().map_err(|_| match bahasa {
        crate::kernel::bahasa::Bahasa::Id => format!("`{teks}` bukan tanggal."),
        crate::kernel::bahasa::Bahasa::En => format!("`{teks}` is not a valid date."),
    })
}

/// Daftar asuransi beserta banknya, dan daftar bank untuk pemilihannya; dua kueri.
pub async fn daftar() -> laravel::Result<Page> {
    let asuransis = Asuransi::query().order_by(Asuransi::nama).get().await?;
    let ids: Vec<i64> = asuransis.iter().filter_map(|a| a.bank_id).collect();
    let banks: Vec<Bank> = Bank::query()
        .filter(Bank::id.is_in(&ids))
        .order_by(Bank::nama)
        .get()
        .await?;

    let asuransis: Vec<BarisAsuransi> = asuransis
        .into_iter()
        .map(|a| BarisAsuransi {
            bank: a
                .bank_id
                .and_then(|id| banks.iter().find(|b| b.id == id).map(|b| b.nama.clone())),
            id: a.id,
            nama: a.nama,
            jenis_asuransi: a.jenis_asuransi,
            no_rekening: a.no_rekening,
        })
        .collect();

    let mut props: Props = props! {};
    props.insert(
        "asuransis".to_owned(),
        serde_json::to_value(&asuransis).expect("terserialisasi"),
    );
    props.insert(
        "banks".to_owned(),
        serde_json::to_value(&banks).expect("terserialisasi"),
    );
    Ok(inertia::render("module/master/umum/asuransi/index", props))
}

/// Tambah asuransi; nama yang sudah ada ditolak.
pub async fn simpan(_pengguna: Authenticated<User>, masukan: ValidRequest<Masukan>) -> laravel::Result<Redirect> {
    let (masukan, request) = masukan.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    let mulai = match tanggal(&masukan.tanggal_mulai, bahasa) {
        Ok(t) => t,
        Err(pesan) => invalid!(tanggal_mulai => pesan),
    };
    let akhir = match tanggal(&masukan.tanggal_akhir, bahasa) {
        Ok(t) => t,
        Err(pesan) => invalid!(tanggal_akhir => pesan),
    };
    let nama = domain::seragamkan(&masukan.nama);

    if Asuransi::query()
        .filter(Asuransi::nama.eq(&nama))
        .first()
        .await?
        .is_some()
    {
        invalid!(nama => bahasa.pilih("Data Asuransi sudah ada.", "This Insurance data already exists."));
    }

    laravel::model::create!(Asuransi {
        nama,
        kode: masukan.kode.clone(),
        jenis_asuransi: masukan.jenis_asuransi.clone(),
        verif_pasien: masukan.verif_pasien.clone(),
        filter_obat: masukan.filter_obat.clone(),
        tanggal_mulai: mulai,
        tanggal_akhir: akhir,
        alamat_asuransi: masukan.alamat_asuransi.clone(),
        no_telp_asuransi: masukan.no_telp_asuransi.clone(),
        faksimil: masukan.faksimil.clone(),
        pic: masukan.pic.clone(),
        no_telp_pic: masukan.no_telp_pic.clone(),
        jabatan_pic: masukan.jabatan_pic.clone(),
        bank: masukan.bank.clone(),
        no_rekening: masukan.no_rekening.clone(),
        bank_id: masukan.bank_id,
    })
    .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih(
            "Data Asuransi berhasil ditambahkan",
            "Insurance data added successfully",
        ),
    ))
}

/// Ubah asuransi; seperti aplikasi lama, keunikan nama tidak diperiksa ulang di sini.
pub async fn ubah(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    masukan: ValidRequest<Masukan>,
) -> laravel::Result<Redirect> {
    let (masukan, request) = masukan.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    let mut baris = Asuransi::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    let mulai = match tanggal(&masukan.tanggal_mulai, bahasa) {
        Ok(t) => t,
        Err(pesan) => invalid!(tanggal_mulai => pesan),
    };
    let akhir = match tanggal(&masukan.tanggal_akhir, bahasa) {
        Ok(t) => t,
        Err(pesan) => invalid!(tanggal_akhir => pesan),
    };

    baris
        .update_values(values! {
            "nama": Some(domain::seragamkan(&masukan.nama)),
            "kode": masukan.kode.clone(),
            "jenis_asuransi": masukan.jenis_asuransi.clone(),
            "verif_pasien": masukan.verif_pasien.clone(),
            "filter_obat": masukan.filter_obat.clone(),
            "tanggal_mulai": mulai,
            "tanggal_akhir": akhir,
            "alamat_asuransi": masukan.alamat_asuransi.clone(),
            "no_telp_asuransi": masukan.no_telp_asuransi.clone(),
            "faksimil": masukan.faksimil.clone(),
            "pic": masukan.pic.clone(),
            "no_telp_pic": masukan.no_telp_pic.clone(),
            "jabatan_pic": masukan.jabatan_pic.clone(),
            "bank": masukan.bank.clone(),
            "no_rekening": masukan.no_rekening.clone(),
            "bank_id": masukan.bank_id,
        })
        .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih("Data Asuransi berhasil diupdate", "Insurance data updated successfully"),
    ))
}

/// Hapus asuransi.
pub async fn hapus(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    Asuransi::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih("Data Asuransi berhasil dihapus", "Insurance data deleted successfully"),
    ))
}

/// Rute `/datamaster/umum/asuransi`, dijaga autentikasi dan izin `master_data.view`.
pub fn routes(route: &mut Router) {
    route
        .prefix("/datamaster/umum/asuransi")
        .middleware(Authenticate)
        .middleware(can("master_data.view".to_owned()))
        .group(|route| {
            route.get("/", daftar);
            route.post("/", simpan);
            route.put("/{id}", ubah);
            route.delete("/{id}", hapus);
        });
}
