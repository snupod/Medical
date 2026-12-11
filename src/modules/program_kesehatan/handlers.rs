//! Handler program kesehatan: grup `prog/kia`, `prog/kb`, `prog/imunisasi`, `prog/kesling`,
//! `prog/surveilans`, `prog/spm`, dan `prog/pispk` di `routes/web.php`.

use laravel::auth::Authenticate;
use laravel::http::Query;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::Valid;
use serde_json::json;

use crate::modules::akses::{User, can, pastikan_modul};

use super::{imunisasi, kesling, kia_kb, pispk, spm, surveilans};

/// Rute modul ini; urutan dan izinnya sama dengan aplikasi lama.
pub fn routes(route: &mut Router) {
    routes_kia(route);
    routes_kb(route);
    routes_imunisasi(route);
    routes_kesling(route);
    routes_surveilans(route);
    routes_spm(route);
    routes_pispk(route);
}

/// Rute KIA.
fn routes_kia(route: &mut Router) {
    route
        .prefix("/prog/kia")
        .middleware(Authenticate)
        .middleware(pastikan_modul("kia".to_owned()))
        .middleware(can("kia.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_kia);
        });
    route
        .prefix("/prog/kia")
        .middleware(Authenticate)
        .middleware(pastikan_modul("kia".to_owned()))
        .middleware(can("kia.create".to_owned()))
        .group(|route| {
            route.post("/", simpan_ibu);
            route.post("/{kia_id}/kunjungan", simpan_kunjungan);
        });
}

/// Rute KB.
fn routes_kb(route: &mut Router) {
    route
        .prefix("/prog/kb")
        .middleware(Authenticate)
        .middleware(pastikan_modul("kb".to_owned()))
        .middleware(can("kb.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_kb);
        });
    route
        .prefix("/prog/kb")
        .middleware(Authenticate)
        .middleware(pastikan_modul("kb".to_owned()))
        .middleware(can("kb.create".to_owned()))
        .group(|route| {
            route.post("/", simpan_kb);
            route.post("/{kb_id}/kontrol", kontrol_kb);
        });
}

/// Rute imunisasi.
fn routes_imunisasi(route: &mut Router) {
    route
        .prefix("/prog/imunisasi")
        .middleware(Authenticate)
        .middleware(pastikan_modul("imunisasi".to_owned()))
        .middleware(can("imunisasi.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_imunisasi);
        });
    route
        .prefix("/prog/imunisasi")
        .middleware(Authenticate)
        .middleware(pastikan_modul("imunisasi".to_owned()))
        .middleware(can("imunisasi.create".to_owned()))
        .group(|route| {
            route.post("/", simpan_imunisasi);
        });
    route
        .prefix("/prog/imunisasi")
        .middleware(Authenticate)
        .middleware(pastikan_modul("imunisasi".to_owned()))
        .middleware(can("imunisasi.jadwal".to_owned()))
        .group(|route| {
            route.post("/jadwal", simpan_jadwal);
        });
}

/// Rute kesling.
fn routes_kesling(route: &mut Router) {
    route
        .prefix("/prog/kesling")
        .middleware(Authenticate)
        .middleware(pastikan_modul("kesling".to_owned()))
        .middleware(can("kesling.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_kesling);
        });
    route
        .prefix("/prog/kesling")
        .middleware(Authenticate)
        .middleware(pastikan_modul("kesling".to_owned()))
        .middleware(can("kesling.create".to_owned()))
        .group(|route| {
            route.post("/", simpan_kesling);
        });
}

/// Rute surveilans.
fn routes_surveilans(route: &mut Router) {
    route
        .prefix("/prog/surveilans")
        .middleware(Authenticate)
        .middleware(pastikan_modul("surveilans".to_owned()))
        .middleware(can("surveilans.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_surveilans);
            route.get("/alert", halaman_surveilans);
        });
    route
        .prefix("/prog/surveilans")
        .middleware(Authenticate)
        .middleware(pastikan_modul("surveilans".to_owned()))
        .middleware(can("surveilans.create".to_owned()))
        .group(|route| {
            route.post("/", simpan_lapor);
            route.post("/penyakit", simpan_penyakit);
            route.post("/lapor", simpan_lapor);
        });
}

/// Rute SPM.
fn routes_spm(route: &mut Router) {
    route
        .prefix("/prog/spm")
        .middleware(Authenticate)
        .middleware(pastikan_modul("spm".to_owned()))
        .middleware(can("spm.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_spm);
        });
    route
        .prefix("/prog/spm")
        .middleware(Authenticate)
        .middleware(pastikan_modul("spm".to_owned()))
        .middleware(can("spm.susun".to_owned()))
        .group(|route| {
            route.post("/", simpan_spm);
        });
}

/// Rute PIS-PK.
fn routes_pispk(route: &mut Router) {
    route
        .prefix("/prog/pispk")
        .middleware(Authenticate)
        .middleware(pastikan_modul("pis_pk".to_owned()))
        .middleware(can("pis_pk.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_pispk);
        });
    route
        .prefix("/prog/pispk")
        .middleware(Authenticate)
        .middleware(pastikan_modul("pis_pk".to_owned()))
        .middleware(can("pis_pk.create".to_owned()))
        .group(|route| {
            route.post("/", simpan_keluarga);
            route.post("/keluarga", simpan_keluarga);
            route.post("/indikator", simpan_indikator);
        });
    route
        .prefix("/prog/pispk")
        .middleware(Authenticate)
        .middleware(pastikan_modul("pis_pk".to_owned()))
        .middleware(can("pis_pk.hitung".to_owned()))
        .group(|route| {
            route.post("/hitung", hitung_pispk);
        });
}

/// Halaman register KIA.
pub async fn halaman_kia(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<kia_kb::SaringanKia>,
) -> laravel::Result<Page> {
    let (daftar, filter) = kia_kb::halaman_kia(&saringan).await?;
    Ok(inertia::render(
        "module/prog/kia/index",
        props! { "daftar" => daftar, "filter" => filter },
    ))
}

pub async fn simpan_ibu(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<kia_kb::MasukanIbu>,
) -> laravel::Result<Redirect> {
    match kia_kb::daftar_ibu(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Ibu berhasil didaftarkan ke KIA.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn simpan_kunjungan(
    _pengguna: Authenticated<User>,
    Params(kia_id): Params<i64>,
    Valid(masukan): Valid<kia_kb::MasukanKunjungan>,
) -> laravel::Result<Redirect> {
    match kia_kb::catat_kunjungan(kia_id, &masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Kunjungan KIA berhasil dicatat.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Halaman peserta KB.
pub async fn halaman_kb(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<kia_kb::SaringanKb>,
) -> laravel::Result<Page> {
    let (daftar, filter) = kia_kb::halaman_kb(&saringan).await?;
    Ok(inertia::render(
        "module/prog/kb/index",
        props! { "daftar" => daftar, "filter" => filter },
    ))
}

pub async fn simpan_kb(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<kia_kb::MasukanKb>,
) -> laravel::Result<Redirect> {
    match kia_kb::daftar_kb(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Peserta KB berhasil didaftarkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn kontrol_kb(
    _pengguna: Authenticated<User>,
    Params(kb_id): Params<i64>,
    Valid(masukan): Valid<MasukanTanggal>,
) -> laravel::Result<Redirect> {
    match kia_kb::kontrol_ulang(kb_id, masukan.tanggal).await {
        Ok(()) => Ok(Redirect::back().with("success", "Kontrol ulang KB berhasil dijadwalkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Masukan tanggal tunggal untuk kontrol KB.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanTanggal {
    #[validate(required)]
    pub tanggal: jiff::civil::Date,
}

/// Halaman imunisasi.
pub async fn halaman_imunisasi(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (riwayat, jadwals, petugas) = imunisasi::halaman().await?;
    Ok(inertia::render(
        "module/prog/imunisasi/index",
        props! { "riwayat" => riwayat, "jadwals" => jadwals, "petugas" => petugas },
    ))
}

pub async fn simpan_imunisasi(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<imunisasi::MasukanRiwayat>,
) -> laravel::Result<Redirect> {
    match imunisasi::catat_riwayat(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Riwayat imunisasi berhasil dicatat.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn simpan_jadwal(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<imunisasi::MasukanJadwal>,
) -> laravel::Result<Redirect> {
    match imunisasi::tambah_jadwal(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Jadwal imunisasi berhasil ditambahkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Halaman pemeriksaan kesling.
pub async fn halaman_kesling(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (daftar, petugas) = kesling::halaman().await?;
    Ok(inertia::render(
        "module/prog/kesling/index",
        props! { "daftar" => daftar, "petugas" => petugas },
    ))
}

pub async fn simpan_kesling(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<kesling::Masukan>,
) -> laravel::Result<Redirect> {
    match kesling::catat(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Pemeriksaan kesling berhasil dicatat.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Halaman surveilans STP; rute `/alert` menampilkan yang sama dengan filter periode.
pub async fn halaman_surveilans(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<surveilans::Saringan>,
) -> laravel::Result<Page> {
    let (penyakits, laporan, alerts, filter) = surveilans::halaman(&saringan).await?;
    Ok(inertia::render(
        "module/prog/surveilans/index",
        props! { "penyakits" => penyakits, "laporan" => laporan, "alerts" => alerts, "filter" => filter },
    ))
}

pub async fn simpan_penyakit(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<surveilans::MasukanPenyakit>,
) -> laravel::Result<Redirect> {
    match surveilans::tambah_penyakit(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Penyakit surveilans berhasil ditambahkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn simpan_lapor(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<surveilans::MasukanLapor>,
) -> laravel::Result<Redirect> {
    match surveilans::lapor_mingguan(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Laporan mingguan berhasil dicatat.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Halaman capaian SPM.
pub async fn halaman_spm(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<spm::Saringan>,
) -> laravel::Result<Page> {
    let (daftar, ringkasan, periode) = spm::halaman(&saringan).await?;
    let mut props: Props = props! { "daftar" => daftar, "periode" => periode };
    props.insert("ringkasan".to_owned(), json!(ringkasan));
    Ok(inertia::render("module/prog/spm/index", props))
}

pub async fn simpan_spm(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<spm::Masukan>,
) -> laravel::Result<Redirect> {
    match spm::susun(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Capaian SPM berhasil disusun.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Halaman keluarga PIS-PK.
pub async fn halaman_pispk(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (daftar, kode_indikator) = pispk::halaman().await?;
    let mut props: Props = props! { "daftar" => daftar };
    props.insert("kodeIndikator".to_owned(), json!(kode_indikator));
    Ok(inertia::render("module/prog/pispk/index", props))
}

pub async fn simpan_keluarga(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<pispk::MasukanKeluarga>,
) -> laravel::Result<Redirect> {
    match pispk::simpan_keluarga(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Keluarga PIS-PK berhasil disimpan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn simpan_indikator(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<pispk::MasukanIndikator>,
) -> laravel::Result<Redirect> {
    match pispk::set_indikator(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Indikator PIS-PK berhasil disimpan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn hitung_pispk(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<pispk::MasukanHitung>,
) -> laravel::Result<Redirect> {
    match pispk::hitung(masukan.keluarga_id).await {
        Ok(pesan) => Ok(Redirect::back().with("success", pesan)),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}
