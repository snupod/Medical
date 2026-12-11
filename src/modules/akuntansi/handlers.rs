//! Handler akuntansi: menerjemahkan HTTP menjadi panggilan aksi. Path dan balasannya sama
//! dengan aplikasi lama (`/akuntansi/jurnal` GET + POST). Izinnya `laporan.pendapatan`:
//! gate lama menulis `reporting.pendapatan`, nama yang tak pernah ada di daftar izin
//! terseed (`PeranIzin::DOMAIN` hanya mengenal domain `laporan`), sehingga tak terjangkau.

use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::Router;
use laravel::validation::Valid;

use crate::modules::akses::{User, can};

use super::jurnal;

/// Halaman daftar jurnal dengan pilihan COA.
pub async fn halaman(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (daftar, coas) = jurnal::halaman().await?;
    let mut props: Props = props! {};
    props.insert(
        "daftar".to_owned(),
        serde_json::to_value(&daftar).expect("jurnal terserialisasi"),
    );
    props.insert(
        "coas".to_owned(),
        serde_json::to_value(&coas).expect("coa terserialisasi"),
    );

    Ok(inertia::render("module/akuntansi/jurnal/index", props))
}

/// Simpan jurnal umum; galat aturan menjawab pesan galat seperti lama.
pub async fn simpan(_pengguna: Authenticated<User>, Valid(input): Valid<jurnal::Masukan>) -> laravel::Result<Redirect> {
    jurnal::simpan(input).await?;
    Ok(Redirect::back().with("success", "Jurnal umum tersimpan dan seimbang."))
}

/// Rute modul ini.
pub fn routes(route: &mut Router) {
    route
        .prefix("/akuntansi")
        .middleware(Authenticate)
        .middleware(can("laporan.pendapatan".to_owned()))
        .group(|route| {
            route.get("/jurnal", halaman);
            route.post("/jurnal", simpan);
        });
}
