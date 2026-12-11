//! CRUD poli (data medis): daftar berpaginasi dengan pencarian; mengikuti
//! `Poli_Controller` aplikasi lama. Sinkronisasi dari BPJS PCare menyusul bersama modul
//! `bridging`.

use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::{Valid, invalid};

use crate::modules::akses::{User, can};

use super::models::Poli;

/// Kata kunci pencarian `?search=`.
#[laravel::query]
pub struct Pencarian {
    pub search: Option<String>,
}

/// Masukan poli; `kode` unik (di database).
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(required, max_length(50))]
    pub kode: String,
    #[validate(required, max_length(100))]
    pub jenis: String,
}

/// Daftar poli berpaginasi 10 per halaman, difilter kata kunci bila ada.
pub async fn daftar(request: Request) -> laravel::Result<Page> {
    let kata = request.query::<Pencarian>().await?.search.unwrap_or_default();
    let mut daftar_poli = Poli::query().order_by(Poli::nama);

    if !kata.is_empty() {
        let pola = format!("%{kata}%");
        daftar_poli = daftar_poli.filter(laravel::db::any([
            Poli::nama.like(pola.clone()),
            Poli::kode.like(pola.clone()),
            Poli::jenis.like(pola),
        ]));
    }

    let polis = daftar_poli.paginate(10).await?;

    let mut props: Props = props! {};
    props.insert(
        "polis".to_owned(),
        serde_json::to_value(&polis).expect("terserialisasi"),
    );
    props.insert("filters".to_owned(), serde_json::json!({ "search": kata }));
    Ok(inertia::render("module/master/medis/poli/index", props))
}

/// Tambah poli; kode yang sudah ada ditolak (unik).
pub async fn simpan(_pengguna: Authenticated<User>, Valid(masukan): Valid<Masukan>) -> laravel::Result<Redirect> {
    laravel::model::create!(Poli {
        nama: masukan.nama.clone(),
        kode: masukan.kode.clone(),
        jenis: masukan.jenis.clone(),
    })
    .await?;

    Ok(Redirect::back().with("success", "Poli berhasil ditambahkan"))
}

/// Ubah poli; kode tetap unik kecuali miliknya sendiri.
pub async fn ubah(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(masukan): Valid<Masukan>,
) -> laravel::Result<Redirect> {
    let mut baris = Poli::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    let ganda = Poli::query()
        .filter(Poli::kode.eq(&masukan.kode))
        .filter(Poli::id.ne(id))
        .first()
        .await?
        .is_some();
    if ganda {
        invalid!(kode => "Kode Poli sudah dipakai.");
    }

    baris
        .update_values(laravel::db::values! {
            "nama": Some(masukan.nama.clone()),
            "kode": Some(masukan.kode.clone()),
            "jenis": Some(masukan.jenis.clone()),
        })
        .await?;

    Ok(Redirect::back().with("success", "Poli berhasil diubah"))
}

/// Hapus poli.
pub async fn hapus(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    Poli::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(Redirect::back().with("success", "Poli berhasil dihapus"))
}

/// Rute `/datamaster/medis/poli`, dijaga autentikasi dan izin `master_data.view`.
pub fn routes(route: &mut Router) {
    route
        .prefix("/datamaster/medis/poli")
        .middleware(Authenticate)
        .middleware(can("master_data.view".to_owned()))
        .group(|route| {
            route.get("/", daftar);
            route.post("/", simpan);
            route.put("/{id}", ubah);
            route.delete("/{id}", hapus);
        });
}
