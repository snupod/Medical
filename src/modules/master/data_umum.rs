//! Pola CRUD data umum: daftar, tambah, ubah, hapus untuk tabel satu kolom `nama`.
//! Satu trait membuat sebelas tabel berbagi handler yang sama, seperti satu pola controller
//! aplikasi lama (`Agama_Controller` dan kawan-kawannya).

use laravel::auth::Authenticate;
use laravel::db::values;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::{Valid, invalid};

use crate::modules::akses::{User, can};

use super::domain;
use super::models::{Agama, Bahasa, Bangsa, Bank, Goldar, Kelamin, Pekerjaan, Pendidikan, Penjamin, Pernikahan, Suku};

/// Satu baris data umum di prop daftar: `id` dan `nama`, bentuk yang dibaca frontend lama.
#[derive(serde::Serialize)]
pub struct Baris {
    pub id: i64,
    pub nama: String,
}

/// Kontrak satu tabel data umum; diimplementasi per model lewat `data_umum_impl!`.
pub trait DataUmum {
    /// Nama layak untuk pesan flash, misalnya `Agama`.
    const LABEL: &'static str;
    /// Nama komponen halaman Inertia, misalnya `module/master/umum/agama/index`.
    const HALAMAN: &'static str;
    /// Nama prop daftar yang dibaca halaman lama, misalnya `agamas`.
    const PROP: &'static str;

    async fn daftar() -> laravel::Result<Vec<Baris>>;
    async fn terdapat(nama: &str) -> laravel::Result<bool>;
    async fn simpan(nama: &str) -> laravel::Result<()>;
    async fn ubah(id: i64, nama: &str) -> laravel::Result<()>;
    async fn hapus(id: i64) -> laravel::Result<()>;
}

/// Daftar seluruh baris untuk halaman induknya, diurut nama.
pub async fn daftar<D: DataUmum>() -> laravel::Result<Page> {
    let baris = D::daftar().await?;

    Ok(inertia::render(D::HALAMAN, props_daftar(D::PROP, &baris)))
}

/// Tambah satu baris; nama yang sudah ada (tanpa membedakan huruf besar-kecil) ditolak
/// dengan galat di field `nama`.
pub async fn simpan<D: DataUmum>(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<NamaBaru>,
) -> laravel::Result<Redirect> {
    let nama = domain::seragamkan(&masukan.nama);

    if D::terdapat(&nama).await? {
        invalid!(nama => format!("Data {} sudah ada.", D::LABEL));
    }

    D::simpan(&nama).await?;

    Ok(Redirect::back().with("success", format!("Data {} berhasil ditambahkan", D::LABEL)))
}

/// Ubah nama satu baris; seperti aplikasi lama, keunikan nama tidak diperiksa ulang di sini.
pub async fn ubah<D: DataUmum>(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(masukan): Valid<NamaBaru>,
) -> laravel::Result<Redirect> {
    D::ubah(id, &domain::seragamkan(&masukan.nama)).await?;

    Ok(Redirect::back().with("success", format!("Data {} berhasil diupdate", D::LABEL)))
}

/// Hapus satu baris.
pub async fn hapus<D: DataUmum>(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    D::hapus(id).await?;

    Ok(Redirect::back().with("success", format!("Data {} berhasil dihapus", D::LABEL)))
}

/// Masukan nama data umum; field body-nya `nama`.
#[laravel::input]
#[validate(anyone)]
pub struct NamaBaru {
    #[validate(required, max_length(255))]
    pub nama: String,
}

/// Prop daftar dengan nama yang dibaca halaman lama (misalnya `agamas`).
fn props_daftar<T: serde::Serialize>(nama: &str, baris: &[T]) -> Props {
    let mut props = props! {};
    props.insert(
        nama.to_owned(),
        serde_json::to_value(baris).expect("daftar terserialisasi"),
    );
    props
}

/// Sambungkan empat rute CRUD satu tabel data umum di dalam grup prefix-nya.
macro_rules! rute_data_umum {
    ($route:expr, $model:ident, $path:expr) => {
        $route.get(concat!("/", $path), daftar::<$model>);
        $route.post(concat!("/", $path), simpan::<$model>);
        $route.put(concat!("/", $path, "/{id}"), ubah::<$model>);
        $route.delete(concat!("/", $path, "/{id}"), hapus::<$model>);
    };
}

/// Rute `/datamaster/umum/*` milik modul ini, dijaga autentikasi dan izin
/// `master_data.view` seperti grup `datamaster` aplikasi lama.
pub fn routes(route: &mut Router) {
    route
        .prefix("/datamaster/umum")
        .middleware(Authenticate)
        .middleware(can("master_data.view".to_owned()))
        .group(|route| {
            rute_data_umum!(route, Agama, "agama");
            rute_data_umum!(route, Kelamin, "kelamin");
            rute_data_umum!(route, Suku, "suku");
            rute_data_umum!(route, Bahasa, "bahasa");
            rute_data_umum!(route, Bangsa, "bangsa");
            rute_data_umum!(route, Bank, "bank");
            rute_data_umum!(route, Pekerjaan, "pekerjaan");
            rute_data_umum!(route, Pernikahan, "pernikahan");
            rute_data_umum!(route, Penjamin, "penjamin");

            // Pola khusus: kolomnya lebih dari satu `nama`.
            route.get("/golongan-darah", daftar_goldar);
            route.post("/golongan-darah", simpan_goldar);
            route.put("/golongan-darah/{id}", ubah_goldar);
            route.delete("/golongan-darah/{id}", hapus_goldar);

            route.get("/pendidikan", daftar_pendidikan);
            route.post("/pendidikan", simpan_pendidikan);
            route.put("/pendidikan/{id}", ubah_pendidikan);
            route.delete("/pendidikan/{id}", hapus_pendidikan);
        });
}

/// Satu baris golongan darah di prop daftar.
#[derive(serde::Serialize)]
pub struct BarisGoldar {
    pub id: i64,
    pub nama: String,
    pub rhesus: String,
}

/// Satu baris pendidikan di prop daftar.
#[derive(serde::Serialize)]
pub struct BarisPendidikan {
    pub id: i64,
    pub nama: String,
    pub singkatan: Option<String>,
    pub level: Option<String>,
}

/// Masukan golongan darah: keunikan pada kombinasi nama dan rhesus.
#[laravel::input]
#[validate(anyone)]
pub struct GolonganDarah {
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(required, max_length(255))]
    pub rhesus: String,
}

/// Masukan pendidikan: `singkatan` dan `level` opsional.
#[laravel::input]
#[validate(anyone)]
pub struct PendidikanBaru {
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(max_length(50))]
    pub singkatan: Option<String>,
    #[validate(max_length(100))]
    pub level: Option<String>,
}

/// Daftar golongan darah.
pub async fn daftar_goldar() -> laravel::Result<Page> {
    let baris = Goldar::query()
        .order_by(Goldar::nama)
        .get()
        .await?
        .into_iter()
        .map(|g| BarisGoldar {
            id: g.id,
            nama: g.nama,
            rhesus: g.rhesus,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "module/master/umum/golongan-darah/index",
        props_daftar("goldars", &baris),
    ))
}

/// Tambah golongan darah; kombinasi nama dan rhesus yang sudah ada ditolak.
pub async fn simpan_goldar(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<GolonganDarah>,
) -> laravel::Result<Redirect> {
    let (nama, rhesus) = (domain::seragamkan(&masukan.nama), masukan.rhesus.clone());

    if Goldar::query()
        .filter(Goldar::nama.eq(&nama))
        .filter(Goldar::rhesus.eq(&rhesus))
        .first()
        .await?
        .is_some()
    {
        invalid!(nama => "Kombinasi Golongan Darah dan Rhesus sudah ada.");
    }

    laravel::model::create!(Goldar { nama, rhesus }).await?;

    Ok(Redirect::back().with("success", "Golongan Darah berhasil ditambahkan"))
}

/// Ubah golongan darah; kombinasi milik baris lain ditolak.
pub async fn ubah_goldar(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(masukan): Valid<GolonganDarah>,
) -> laravel::Result<Redirect> {
    let (nama, rhesus) = (domain::seragamkan(&masukan.nama), masukan.rhesus.clone());

    let mut baris = Goldar::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    let ganda = Goldar::query()
        .filter(Goldar::nama.eq(&nama))
        .filter(Goldar::rhesus.eq(&rhesus))
        .filter(Goldar::id.ne(id))
        .first()
        .await?
        .is_some();

    if ganda {
        invalid!(nama => "Kombinasi Golongan Darah dan Rhesus sudah ada.");
    }

    baris.update_values(values! { nama: nama, rhesus: rhesus }).await?;

    Ok(Redirect::back().with("success", "Golongan Darah berhasil diupdate"))
}

/// Hapus golongan darah.
pub async fn hapus_goldar(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    Goldar::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(Redirect::back().with("success", "Golongan Darah berhasil dihapus"))
}

/// Daftar pendidikan.
pub async fn daftar_pendidikan() -> laravel::Result<Page> {
    let baris = Pendidikan::query()
        .order_by(Pendidikan::nama)
        .get()
        .await?
        .into_iter()
        .map(|p| BarisPendidikan {
            id: p.id,
            nama: p.nama,
            singkatan: p.singkatan,
            level: p.level,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "module/master/umum/pendidikan/index",
        props_daftar("pendidikans", &baris),
    ))
}

/// Tambah pendidikan; seperti aplikasi lama, keunikan tidak diperiksa.
pub async fn simpan_pendidikan(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<PendidikanBaru>,
) -> laravel::Result<Redirect> {
    laravel::model::create!(Pendidikan {
        nama: domain::seragamkan(&masukan.nama),
        singkatan: masukan.singkatan.clone(),
        level: masukan.level.clone(),
    })
    .await?;

    Ok(Redirect::back().with("success", "Pendidikan berhasil ditambahkan."))
}

/// Ubah pendidikan.
pub async fn ubah_pendidikan(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(masukan): Valid<PendidikanBaru>,
) -> laravel::Result<Redirect> {
    let mut baris = Pendidikan::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    baris
        .update_values(values! {
            "nama": Some(domain::seragamkan(&masukan.nama)),
            "singkatan": masukan.singkatan.clone(),
            "level": masukan.level.clone(),
        })
        .await?;

    Ok(Redirect::back().with("success", "Pendidikan berhasil diperbarui."))
}

/// Hapus pendidikan.
pub async fn hapus_pendidikan(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    Pendidikan::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(Redirect::back().with("success", "Pendidikan berhasil dihapus."))
}
