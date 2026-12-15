//! Handler modul `rawat_inap`: admisi, mutasi, tempat tidur, rekonsiliasi, dan tarif kamar.
//! Path, prop, dan balasannya sama dengan aplikasi lama (`/rawat-inap/*`).

use jiff::civil::Date;
use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::Router;
use laravel::validation::Valid;

use crate::modules::akses::{User, can, pastikan_modul};

use super::aksi;
use super::domain::{self, CaraKeluar};
use super::kontrak::ObatRekonsiliasi;
use super::models::Admisi;

// ---- Admisi ----

pub async fn admisi(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render("module/rawat-inap/admisi/index", props_admisi().await?))
}

async fn props_admisi() -> laravel::Result<Props> {
    let isi = aksi::halaman_admisi().await?;
    let mut props: Props = props! {};
    for (kunci, nilai) in isi.as_object().expect("objek admisi") {
        props.insert(kunci.clone(), nilai.clone());
    }

    Ok(props)
}

/// Masukan admisi baru.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanAdmisi {
    #[validate(required, exists(crate::modules::pendaftaran::Pendaftaran::id))]
    pub pendaftaran_id: i64,
    #[validate(required, exists(super::models::TempatTidur::id))]
    pub tempat_tidur_id: i64,
    #[validate(exists(crate::modules::sdm_payroll::Dokter::id))]
    pub dokter_id: Option<i64>,
    #[validate(min_value(1), max_value(6))]
    pub kelas: Option<i64>,
    pub tanggal_masuk: Option<String>,
}

pub async fn simpan_admisi(
    pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanAdmisi>,
) -> laravel::Result<Redirect> {
    let pendaftaran = crate::modules::pendaftaran::Pendaftaran::find_or_fail(input.pendaftaran_id).await?;
    let tanggal_masuk = match &input.tanggal_masuk {
        Some(teks) => match teks.parse::<jiff::Timestamp>() {
            Ok(waktu) => Some(waktu),
            Err(_) => {
                return Ok(Redirect::back().with("error", "Tanggal masuk tidak sah."));
            }
        },
        None => None,
    };

    match aksi::masuk(
        &pendaftaran,
        input.tempat_tidur_id,
        input.dokter_id,
        input.kelas,
        tanggal_masuk,
        pengguna.id,
    )
    .await
    {
        Ok(admisi) => Ok(Redirect::back().with(
            "success",
            format!("Pasien ditempatkan di tempat tidur (admisi #{}).", admisi.id),
        )),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Masukan pemulangan pasien.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPulang {
    #[validate(required, max_length(30))]
    pub cara_keluar: String,
    #[validate(max_length(191))]
    pub kondisi_keluar: Option<String>,
    pub tanggal_keluar: Option<String>,
}

pub async fn pulangkan(
    pengguna: Authenticated<User>,
    admisi: Admisi,
    Valid(input): Valid<MasukanPulang>,
) -> laravel::Result<Redirect> {
    let Some(cara) = CaraKeluar::dari(&input.cara_keluar) else {
        return Ok(Redirect::back().with("error", "Cara keluar tidak dikenal."));
    };
    let tanggal_keluar = match &input.tanggal_keluar {
        Some(teks) => match teks.parse::<jiff::Timestamp>() {
            Ok(waktu) => Some(waktu),
            Err(_) => {
                return Ok(Redirect::back().with("error", "Tanggal keluar tidak sah."));
            }
        },
        None => None,
    };

    match aksi::pulangkan(admisi, cara, input.kondisi_keluar, tanggal_keluar, pengguna.id).await {
        Ok(_) => Ok(Redirect::back().with("success", "Pasien dipulangkan dan tempat tidur dibebaskan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn batal_pulang(_pengguna: Authenticated<User>, admisi: Admisi) -> laravel::Result<Redirect> {
    match aksi::batal_pulang(admisi).await {
        Ok(_) => Ok(Redirect::back().with("success", "Pemulangan dibatalkan; pasien kembali dirawat.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

// ---- Tempat tidur ----

pub async fn tempat_tidur(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "module/rawat-inap/tempat-tidur/index",
        props_tempat_tidur().await?,
    ))
}

async fn props_tempat_tidur() -> laravel::Result<Props> {
    let isi = aksi::halaman_tempat_tidur().await?;
    let mut props: Props = props! {};
    for (kunci, nilai) in isi.as_object().expect("objek tempat tidur") {
        props.insert(kunci.clone(), nilai.clone());
    }

    Ok(props)
}

/// Masukan kohirkan tempat tidur.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanKohirkan {
    #[validate(required, exists(super::models::PermintaanTempatTidur::id))]
    pub permintaan_id: i64,
    #[validate(required, exists(super::models::TempatTidur::id))]
    pub tempat_tidur_id: i64,
}

pub async fn kohirkan(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanKohirkan>,
) -> laravel::Result<Redirect> {
    match aksi::kohirkan(input.permintaan_id, input.tempat_tidur_id).await {
        Ok(_) => Ok(Redirect::back().with("success", "Tempat tidur ditugaskan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Masukan pelepasan tempat tidur.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanLepas {
    #[validate(required, exists(super::models::PermintaanTempatTidur::id))]
    pub permintaan_id: i64,
    #[validate(required, min_length(5), max_length(500))]
    pub alasan: String,
}

pub async fn lepas(_pengguna: Authenticated<User>, Valid(input): Valid<MasukanLepas>) -> laravel::Result<Redirect> {
    match aksi::lepas(input.permintaan_id, &input.alasan).await {
        Ok(_) => Ok(Redirect::back().with("success", "Tempat tidur dilepas dan menjadi kosong.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

// ---- Rencana klinis ----

/// Masukan rencana klinis dokter atas satu pendaftaran.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanRencana {
    #[validate(required, exists(crate::modules::pendaftaran::Pendaftaran::id))]
    pub pendaftaran_id: i64,
    #[validate(exists(crate::modules::pasien::Pasien::id))]
    pub pasien_id: Option<i64>,
    #[validate(exists(crate::modules::sdm_payroll::Dokter::id))]
    pub dokter_id: Option<i64>,
    #[validate(max_length(30))]
    pub jenis_ruang: Option<String>,
    #[validate(required)]
    pub tanggal: Date,
    #[validate(required)]
    pub indikasi: String,
}

pub async fn simpan_rencana(
    pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanRencana>,
) -> laravel::Result<Redirect> {
    let isi = aksi::IsiRencana {
        pendaftaran_id: input.pendaftaran_id,
        pasien_id: input.pasien_id,
        dokter_id: input.dokter_id,
        jenis_ruang: input.jenis_ruang,
        tanggal: input.tanggal,
        indikasi: input.indikasi,
    };

    match aksi::simpan_rencana(isi, pengguna.id).await {
        Ok(_) => Ok(Redirect::back().with("success", "Rencana klinis tersimpan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

// ---- Mutasi ----

pub async fn mutasi(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render("module/rawat-inap/mutasi/index", props_mutasi().await?))
}

async fn props_mutasi() -> laravel::Result<Props> {
    let isi = aksi::halaman_mutasi().await?;
    let mut props: Props = props! {};
    for (kunci, nilai) in isi.as_object().expect("objek mutasi") {
        props.insert(kunci.clone(), nilai.clone());
    }

    Ok(props)
}

/// Masukan mutasi ruang.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanMutasi {
    #[validate(exists(crate::modules::pendaftaran::Pendaftaran::id))]
    pub pendaftaran_id: Option<i64>,
    #[validate(exists(crate::modules::pasien::Pasien::id))]
    pub pasien_id: Option<i64>,
    #[validate(exists(super::models::Kamar::id))]
    pub kamar_asal_id: Option<i64>,
    #[validate(exists(super::models::Kamar::id))]
    pub kamar_tujuan_id: Option<i64>,
    #[validate(max_length(60))]
    pub kamar_asal: Option<String>,
    #[validate(max_length(60))]
    pub kamar_tujuan: Option<String>,
    #[validate(max_length(10))]
    pub kelas_asal: Option<String>,
    #[validate(max_length(10))]
    pub kelas_tujuan: Option<String>,
    #[validate(required)]
    pub tanggal: Date,
    #[validate(max_length(255))]
    pub alasan: Option<String>,
}

pub async fn simpan_mutasi(
    pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanMutasi>,
) -> laravel::Result<Redirect> {
    let isi = aksi::IsiMutasi {
        pendaftaran_id: input.pendaftaran_id,
        pasien_id: input.pasien_id,
        kamar_asal_id: input.kamar_asal_id,
        kamar_tujuan_id: input.kamar_tujuan_id,
        kamar_asal: input.kamar_asal,
        kamar_tujuan: input.kamar_tujuan,
        kelas_asal: input.kelas_asal,
        kelas_tujuan: input.kelas_tujuan,
        tanggal: input.tanggal,
        alasan: input.alasan,
    };

    match aksi::catat_mutasi(isi, pengguna.id).await {
        Ok(_) => Ok(Redirect::back().with("success", "Mutasi ruang tersimpan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

// ---- Tarif kamar ----

pub async fn tarif_kamar(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "module/rawat-inap/tarif-kamar/index",
        props_tarif().await?,
    ))
}

async fn props_tarif() -> laravel::Result<Props> {
    let isi = aksi::halaman_tarif().await?;
    let mut props: Props = props! {};
    for (kunci, nilai) in isi.as_object().expect("objek tarif") {
        props.insert(kunci.clone(), nilai.clone());
    }

    Ok(props)
}

/// Masukan tarif kamar.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanTarif {
    #[validate(exists(super::models::Ruangan::id))]
    pub ruang_id: Option<i64>,
    #[validate(max_length(30))]
    pub kode_kamar: Option<String>,
    #[validate(required, max_length(100))]
    pub nama_ruang: String,
    /// `1`, `2`, `3`, `VIP`, atau `VVIP`.
    #[validate(required, max_length(10))]
    pub kelas: String,
    #[validate(required, min_value(0))]
    pub tarif_per_hari: f64,
    pub aktif: Option<bool>,
}

pub async fn simpan_tarif(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanTarif>,
) -> laravel::Result<Redirect> {
    match aksi::simpan_tarif(isi_tarif(input)).await {
        Ok(_) => Ok(Redirect::back().with("success", "Tarif kamar tersimpan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn ubah_tarif(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<MasukanTarif>,
) -> laravel::Result<Redirect> {
    match aksi::ubah_tarif(id, isi_tarif(input)).await {
        Ok(_) => Ok(Redirect::back().with("success", "Tarif kamar diperbarui.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn hapus_tarif(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match aksi::hapus_tarif(id).await {
        Ok(_) => Ok(Redirect::back().with("success", "Tarif kamar dihapus.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

fn isi_tarif(input: MasukanTarif) -> aksi::IsiTarif {
    aksi::IsiTarif {
        ruang_id: input.ruang_id,
        kode_kamar: input.kode_kamar,
        nama_ruang: input.nama_ruang,
        kelas: input.kelas,
        tarif_per_hari: input.tarif_per_hari,
        aktif: input.aktif,
    }
}

// ---- Rekonsiliasi obat ----

/// Saringan `?pendaftaran_id=` pada halaman rekonsiliasi.
#[laravel::query]
#[derive(serde::Serialize)]
pub struct SaringanRekonsiliasi {
    pub pendaftaran_id: Option<i64>,
}

pub async fn rekonsiliasi(_pengguna: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<SaringanRekonsiliasi>().await?;

    Ok(inertia::render(
        "module/rawat-inap/rekonsiliasi/index",
        props_rekonsiliasi(saringan.pendaftaran_id).await?,
    ))
}

async fn props_rekonsiliasi(pilihan: Option<i64>) -> laravel::Result<Props> {
    let isi = aksi::halaman_rekonsiliasi(pilihan).await?;
    let mut props: Props = props! {};
    for (kunci, nilai) in isi.as_object().expect("objek rekonsiliasi") {
        props.insert(kunci.clone(), nilai.clone());
    }

    Ok(props)
}

/// Masukan rekonsiliasi satu titik.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanRekonsiliasi {
    #[validate(required, exists(crate::modules::pendaftaran::Pendaftaran::id))]
    pub pendaftaran_id: i64,
    /// `admisi`, `discharge`, atau `transfer`.
    #[validate(required, max_length(20))]
    pub titik: String,
    #[validate(required, min_items(1), max_items(200))]
    pub daftar: Vec<ItemRekonsiliasi>,
    #[validate(max_length(500))]
    pub catatan: Option<String>,
}

/// Satu baris obat pada rekonsiliasi.
#[laravel::input]
#[validate(anyone)]
pub struct ItemRekonsiliasi {
    #[validate(required, max_length(150))]
    pub name: String,
    #[validate(required, max_length(120))]
    pub dosis: String,
    #[validate(required, max_length(60))]
    pub rute: String,
}

pub async fn simpan_rekonsiliasi(
    pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanRekonsiliasi>,
) -> laravel::Result<Redirect> {
    let Some(titik) = domain::TitikRekonsiliasi::dari(&input.titik) else {
        return Ok(Redirect::back().with("error", "Titik rekonsiliasi tidak dikenal."));
    };

    let daftar: Vec<ObatRekonsiliasi> = input
        .daftar
        .iter()
        .map(|item| ObatRekonsiliasi {
            name: item.name.clone(),
            dosis: item.dosis.clone(),
            rute: item.rute.clone(),
        })
        .collect();

    match aksi::rekonsiliasi(
        input.pendaftaran_id,
        titik,
        &daftar,
        input.catatan.as_deref(),
        pengguna.id,
    )
    .await
    {
        Ok(_) => Ok(Redirect::back().with("success", format!("Rekonsiliasi pada titik {} tersimpan.", input.titik))),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

// ---- Master ruangan, kamar, tempat tidur ----

async fn props_dari(isi: serde_json::Value) -> Props {
    let mut props: Props = props! {};
    for (kunci, nilai) in isi.as_object().expect("objek master rawat inap") {
        props.insert(kunci.clone(), nilai.clone());
    }
    props
}

pub async fn ruangan(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "module/rawat-inap/ruangan/index",
        props_dari(aksi::halaman_ruangan().await?).await,
    ))
}

pub async fn kamar(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "module/rawat-inap/kamar/index",
        props_dari(aksi::halaman_kamar().await?).await,
    ))
}

pub async fn kelola_tempat_tidur(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "module/rawat-inap/tempat-tidur/kelola",
        props_dari(aksi::halaman_kelola_tempat_tidur().await?).await,
    ))
}

pub async fn simpan_ruangan(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<aksi::MasukanRuangan>,
) -> laravel::Result<Redirect> {
    match aksi::simpan_ruangan(input).await {
        Ok(_) => Ok(Redirect::back().with("success", "Ruangan tersimpan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn ubah_ruangan(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<aksi::MasukanRuangan>,
) -> laravel::Result<Redirect> {
    match aksi::ubah_ruangan(id, input).await {
        Ok(_) => Ok(Redirect::back().with("success", "Ruangan diperbarui.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn hapus_ruangan(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match aksi::hapus_ruangan(id).await {
        Ok(_) => Ok(Redirect::back().with("success", "Ruangan dihapus.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn simpan_kamar(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<aksi::MasukanKamar>,
) -> laravel::Result<Redirect> {
    match aksi::simpan_kamar(input).await {
        Ok(_) => Ok(Redirect::back().with("success", "Kamar tersimpan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn ubah_kamar(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<aksi::MasukanKamar>,
) -> laravel::Result<Redirect> {
    match aksi::ubah_kamar(id, input).await {
        Ok(_) => Ok(Redirect::back().with("success", "Kamar diperbarui.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn hapus_kamar(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match aksi::hapus_kamar(id).await {
        Ok(_) => Ok(Redirect::back().with("success", "Kamar dihapus.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn simpan_tempat_tidur(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<aksi::MasukanTempatTidur>,
) -> laravel::Result<Redirect> {
    match aksi::simpan_tempat_tidur(input).await {
        Ok(_) => Ok(Redirect::back().with("success", "Tempat tidur tersimpan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn ubah_tempat_tidur(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<aksi::MasukanTempatTidur>,
) -> laravel::Result<Redirect> {
    match aksi::ubah_tempat_tidur(id, input).await {
        Ok(_) => Ok(Redirect::back().with("success", "Tempat tidur diperbarui.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn hapus_tempat_tidur(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match aksi::hapus_tempat_tidur(id).await {
        Ok(_) => Ok(Redirect::back().with("success", "Tempat tidur dihapus.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Rute modul ini. Path dan izin mengikuti aplikasi lama; seluruhnya di belakang modul aktif
/// `rawat_inap` (`modul:rawat_inap` lama).
pub fn routes(route: &mut Router) {
    route
        .prefix("/rawat-inap")
        .middleware(Authenticate)
        .middleware(pastikan_modul("rawat_inap".to_owned()))
        .group(|route| {
            routes_master(route);
            routes_tempat_tidur(route);
            routes_admisi(route);
            routes_rencana(route);
            routes_rekonsiliasi(route);
            routes_mutasi(route);
            routes_tarif_kamar(route);
        });
}

/// Rute master ruangan, kamar, dan pengelolaan tempat tidur.
fn routes_master(route: &mut Router) {
    route
        .prefix("/ruangan")
        .middleware(can("rawat_inap.view".to_owned()))
        .group(|route| {
            route.get("/", ruangan);
        });
    route
        .prefix("/ruangan")
        .middleware(can("rawat_inap.planning".to_owned()))
        .group(|route| {
            route.post("/", simpan_ruangan);
            route.put("/{id}", ubah_ruangan);
            route.delete("/{id}", hapus_ruangan);
        });
    route
        .prefix("/kamar")
        .middleware(can("rawat_inap.view".to_owned()))
        .group(|route| {
            route.get("/", kamar);
        });
    route
        .prefix("/kamar")
        .middleware(can("rawat_inap.planning".to_owned()))
        .group(|route| {
            route.post("/", simpan_kamar);
            route.put("/{id}", ubah_kamar);
            route.delete("/{id}", hapus_kamar);
        });
    route
        .prefix("/tempat-tidur")
        .middleware(can("rawat_inap.view".to_owned()))
        .group(|route| {
            route.get("/kelola", kelola_tempat_tidur);
        });
    route
        .prefix("/tempat-tidur")
        .middleware(can("rawat_inap.planning".to_owned()))
        .group(|route| {
            route.post("/", simpan_tempat_tidur);
            route.put("/{id}", ubah_tempat_tidur);
            route.delete("/{id}", hapus_tempat_tidur);
        });
}

/// Rute tempat tidur di dalam grup rawat inap.
fn routes_tempat_tidur(route: &mut Router) {
    // Tempat tidur: papan kosong dan penugasan atomik.
    route
        .prefix("/tempat-tidur")
        .middleware(can("rawat_inap.view".to_owned()))
        .group(|route| {
            route.get("/", tempat_tidur);
        });
    route
        .prefix("/tempat-tidur")
        .middleware(can("rawat_inap.planning".to_owned()))
        .group(|route| {
            route.post("/kohirkan", kohirkan);
        });
    route
        .prefix("/tempat-tidur")
        .middleware(can("rawat_inap.mutasi".to_owned()))
        .group(|route| {
            route.post("/lepas", lepas);
        });
}

/// Rute admisi dan pemulangan di dalam grup rawat inap.
fn routes_admisi(route: &mut Router) {
    // Admisi + pemulangan rawat inap.
    route
        .prefix("/admisi")
        .middleware(can("rawat_inap.view".to_owned()))
        .group(|route| {
            route.get("/", admisi);
        });
    route
        .prefix("/admisi")
        .middleware(can("rawat_inap.admisi".to_owned()))
        .group(|route| {
            route.post("/", simpan_admisi);
            route.post("/{admisi}/pulang", pulangkan);
            route.post("/{admisi}/batal-pulang", batal_pulang);
        });
}

/// Rute rencana klinis di dalam grup rawat inap.
fn routes_rencana(route: &mut Router) {
    // Rencana klinis dokter: pembuatan mengikuti izin planning yang sama dengan master ruang.
    route
        .prefix("/rencana")
        .middleware(can("rawat_inap.planning".to_owned()))
        .group(|route| {
            route.post("/", simpan_rencana);
        });
}

/// Rute rekonsiliasi obat di dalam grup rawat inap.
fn routes_rekonsiliasi(route: &mut Router) {
    // Rekonsiliasi obat tiga titik.
    route
        .prefix("/rekonsiliasi")
        .middleware(can("rawat_inap.rekonsiliasi".to_owned()))
        .group(|route| {
            route.get("/", rekonsiliasi);
            route.post("/", simpan_rekonsiliasi);
        });
}

/// Rute mutasi ruang di dalam grup rawat inap.
fn routes_mutasi(route: &mut Router) {
    // Mutasi antar ruang.
    route
        .prefix("/mutasi")
        .middleware(can("rawat_inap.view".to_owned()))
        .group(|route| {
            route.get("/", mutasi);
        });
    route
        .prefix("/mutasi")
        .middleware(can("rawat_inap.mutasi".to_owned()))
        .group(|route| {
            route.post("/", simpan_mutasi);
        });
}

/// Rute tarif kamar di dalam grup rawat inap.
fn routes_tarif_kamar(route: &mut Router) {
    // Tarif kamar per kelas.
    route
        .prefix("/tarif-kamar")
        .middleware(can("rawat_inap.view".to_owned()))
        .group(|route| {
            route.get("/", tarif_kamar);
        });
    route
        .prefix("/tarif-kamar")
        .middleware(can("rawat_inap.kamar".to_owned()))
        .group(|route| {
            route.post("/", simpan_tarif);
            route.put("/{id}", ubah_tarif);
            route.delete("/{id}", hapus_tarif);
        });
}
