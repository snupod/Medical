//! Handler modul `laporan`: rute `/sirs`, izin sama seperti aplikasi lama (`sirs.view`,
//! `sirs.susun`, `sirs.kirim`), di belakang middleware modul aktif `modul:sirs`.

use laravel::auth::Authenticate;
use laravel::http::Download;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::Valid;

use crate::adaptor::galat::ke_galat_framework;
use crate::kernel::galat::Galat;
use crate::modules::akses::{User, can, pastikan_modul};

use super::actions;
use super::domain;
use super::models::{LaporanSirs, SirsIndikator};

/// Halaman antrean SIRS: daftar laporan dan indikator terakhir. Halaman RL 4a dan 4b membaca
/// SOAP dan kunjungan milik modul pelayanan dan pendaftaran — diterapkan bersama API publik
/// modul pemiliknya (tertunda).
pub async fn halaman(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (daftar, indikator) = actions::halaman().await?;
    let mut props: Props = props! {};
    props.insert(
        "daftar".to_owned(),
        serde_json::to_value(&daftar).expect("laporan terserialisasi"),
    );
    props.insert(
        "indikatorTerakhir".to_owned(),
        serde_json::to_value(&indikator).expect("indikator terserialisasi"),
    );
    props.insert("rl4a".to_owned(), serde_json::Value::Null);
    props.insert("rl4b".to_owned(), serde_json::Value::Null);

    Ok(inertia::render("module/sirs/index", props))
}

/// Susun laporan SIRS satu jenis + periode.
pub async fn susun(
    pengguna: Authenticated<User>,
    Valid(input): Valid<actions::MasukanSusun>,
) -> laravel::Result<Redirect> {
    actions::susun(Some(pengguna.id), input).await.map_err(kirim_galat)?;

    Ok(Redirect::back().with("success", "Laporan SIRS disusun."))
}

/// Hitung ulang indikator hunian satu tanggal; pesannya seperti aplikasi lama.
pub async fn hitung(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<actions::MasukanIndikator>,
) -> laravel::Result<Redirect> {
    let indikator: SirsIndikator = actions::hitung_indikator(input).await.map_err(kirim_galat)?;

    Ok(Redirect::back().with(
        "success",
        format!(
            "Indikator {}: BOR {}%, ALOS {}, TOI {}, BTO {}.",
            indikator.tanggal,
            indikator
                .bor
                .and_then(|b| b.to_f64())
                .map(|v| format!("{v}"))
                .unwrap_or_else(|| "0".to_owned()),
            indikator
                .alos
                .and_then(|b| b.to_f64())
                .map(|v| format!("{v}"))
                .unwrap_or_else(|| "0".to_owned()),
            indikator
                .toi
                .and_then(|b| b.to_f64())
                .map(|v| format!("{v}"))
                .unwrap_or_else(|| "0".to_owned()),
            indikator
                .bto
                .and_then(|b| b.to_f64())
                .map(|v| format!("{v}"))
                .unwrap_or_else(|| "0".to_owned()),
        ),
    ))
}

/// Antrekan laporan kirim; statusnya dijawab pada pesan.
pub async fn kirim(pengguna: Authenticated<User>, Params(laporan_id): Params<i64>) -> laravel::Result<Redirect> {
    let pelaku = crate::kernel::pelaku::Pelaku::from(&*pengguna);
    let laporan: LaporanSirs = actions::baca(laporan_id).await.map_err(kirim_galat)?;
    let hasil = actions::kirim(Some(&pelaku), laporan).await.map_err(kirim_galat)?;

    Ok(Redirect::back().with("success", format!("Laporan berstatus {}.", hasil.status)))
}

/// Unduh satu laporan SIRS sebagai berkas CSV.
pub async fn ekspor(_pengguna: Authenticated<User>, Params(laporan_id): Params<i64>) -> laravel::Result<Download> {
    let (nama, isi) = actions::ekspor(laporan_id).await.map_err(kirim_galat)?;

    Ok(Download::new(nama, isi))
}

/// Galat inti menjadi galat flash.
fn kirim_galat(galat: Galat) -> laravel::Error {
    ke_galat_framework(galat)
}

/// Rute modul laporan.
/// Saring katalog RL: formulir yang dilihat.
#[laravel::query]
#[derive(serde::Serialize)]
pub struct SaringRl {
    pub form: Option<String>,
}

/// Halaman laporan: katalog formulir RL 1-5 dan alat susun antrean RL4 Kemkes.
pub async fn halaman_laporan(_pengguna: Authenticated<User>, Query(saring): Query<SaringRl>) -> laravel::Result<Page> {
    let bentuk = saring
        .form
        .as_deref()
        .filter(|f| domain::JENIS_SIRS.contains(f))
        .unwrap_or("RL1")
        .to_owned();
    let katalog = actions::katalog(&bentuk).await?;

    Ok(inertia::render(
        "module/laporan/index",
        props! {
            "katalog" => serde_json::to_value(&katalog).expect("katalog terserialisasi"),
            "bentuk" => serde_json::json!(bentuk),
            "daftarBentuk" => serde_json::json!(domain::JENIS_SIRS),
        },
    ))
}

pub fn routes(route: &mut Router) {
    // Halaman katalog RL 1-5 dan susun antrean RL4 Kemkes.
    route
        .prefix("/laporan")
        .middleware(Authenticate)
        .middleware(pastikan_modul("sirs".to_owned()))
        .middleware(can("sirs.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_laporan);
        });

    route
        .prefix("/sirs")
        .middleware(Authenticate)
        .middleware(pastikan_modul("sirs".to_owned()))
        .middleware(can("sirs.view".to_owned()))
        .group(|route| {
            route.get("/", halaman);
            route.get("/{laporan}/ekspor", ekspor);
        });

    route
        .prefix("/sirs")
        .middleware(Authenticate)
        .middleware(pastikan_modul("sirs".to_owned()))
        .middleware(can("sirs.susun".to_owned()))
        .group(|route| {
            route.post("/", susun);
            route.post("/hitung", hitung);
        });

    route
        .prefix("/sirs")
        .middleware(Authenticate)
        .middleware(pastikan_modul("sirs".to_owned()))
        .middleware(can("sirs.kirim".to_owned()))
        .group(|route| {
            route.post("/{laporan}/kirim", kirim);
        });
}
