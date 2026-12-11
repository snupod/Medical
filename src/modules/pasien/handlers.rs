//! Handler pasien: menerjemahkan HTTP menjadi panggilan aksi. Path, prop, dan balasannya sama
//! dengan aplikasi lama (`pasien.*` di `routes/web.php`, `/api/pasien/*` di `routes/api.php`).

use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::kernel::pelaku::Pelaku;
use crate::modules::akses::{User, can};
use crate::modules::master::wilayah;

use super::actions::{self, Baru, Saringan};
use super::persetujuan::{self, MasukanData, MasukanPdf};
use super::riwayat;
use super::verifikasi::{self, MasukanVerifikasi};

/// Halaman daftar pasien dengan saringan `?search=`, `?verifikasi=`, dan `?per_page=`.
pub async fn daftar(request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<Saringan>().await?;
    let pasiens = actions::halaman(&saringan).await?;
    let statistik = actions::statistik().await?;

    let mut props: Props = props! {};
    for (nama, nilai) in actions::pilihan().await?.as_object().expect("objek pilihan") {
        props.insert(nama.clone(), nilai.clone());
    }
    for (nama, nilai) in serde_json::to_value(statistik)
        .expect("statistik terserialisasi")
        .as_object()
        .expect("objek statistik")
    {
        props.insert(nama.clone(), nilai.clone());
    }
    props.insert(
        "pasiensData".to_owned(),
        serde_json::to_value(&pasiens).expect("halaman terserialisasi"),
    );
    props.insert(
        "filters".to_owned(),
        json!({
            "search": saringan.search.clone().unwrap_or_default(),
            "verifikasi": saringan.verifikasi.clone().unwrap_or_default(),
            "per_page": saringan.per_page.unwrap_or(actions::BARIS_PER_HALAMAN),
        }),
    );

    Ok(inertia::render("module/pasien/pasien", props))
}

/// Daftarkan pasien baru, atau perbarui yang sudah ada; pesannya sama untuk keduanya seperti lama.
pub async fn simpan(pengguna: Authenticated<User>, Valid(input): Valid<Baru>) -> laravel::Result<Redirect> {
    actions::daftar_baru(&Pelaku::from(&*pengguna), input).await?;

    Ok(Redirect::back().with("success", "Pasien berhasil didaftarkan atau diperbarui!"))
}

/// Lengkapi data pasien; pesannya menyebut apakah data sudah terverifikasi.
pub async fn verifikasi(
    pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanVerifikasi>,
) -> laravel::Result<Redirect> {
    let status = verifikasi::verifikasi(&Pelaku::from(&*pengguna), input).await?;
    let pesan = if status == super::domain::Verifikasi::Lengkap {
        "Data pasien berhasil dilengkapi dan terverifikasi!"
    } else {
        "Data pasien berhasil diperbarui, namun masih perlu dilengkapi!"
    };

    Ok(Redirect::back().with("success", pesan))
}

/// Tombol "Singkron Pasien": dulu menghapus cache statistik dan data induk. Keduanya kini selalu
/// mutakhir (R-19), jadi permintaan ini hanya kembali menyegarkan halaman.
pub async fn singkron() -> Redirect {
    Redirect::back().with("success", "Data pasien berhasil disingkronisasi!")
}

/// Halaman riwayat pasien; nomor rekam medis yang tidak ditemukan kembali ke daftar dengan pesan.
pub async fn riwayat(Params(no_rm): Params<String>) -> laravel::Result<Response> {
    let Some(isi) = riwayat::riwayat(&no_rm).await? else {
        return Ok(Redirect::to("/pasien")
            .with("error", "Pasien tidak ditemukan")
            .into_response());
    };
    let mut props: Props = props! {};
    props.insert(
        "pasien".to_owned(),
        serde_json::to_value(&isi.pasien).expect("pasien terserialisasi"),
    );
    props.insert(
        "entries".to_owned(),
        serde_json::to_value(&isi.entries).expect("entri terserialisasi"),
    );

    Ok(inertia::render("module/pasien/riwayat-pasien", props).into_response())
}

/// Kabupaten/kota dalam provinsi bernomor `id`.
pub async fn kabupaten(Params(id): Params<i64>) -> laravel::Result<Json<Vec<Value>>> {
    Ok(Json(wilayah::kabupaten(id).await?))
}

/// Kecamatan dalam kabupaten/kota bernomor `id`.
pub async fn kecamatan(Params(id): Params<i64>) -> laravel::Result<Json<Vec<Value>>> {
    Ok(Json(wilayah::kecamatan(id).await?))
}

/// Desa/kelurahan dalam kecamatan bernomor `id`.
pub async fn desa(Params(id): Params<i64>) -> laravel::Result<Json<Vec<Value>>> {
    Ok(Json(wilayah::desa(id).await?))
}

/// Data pasien dan klinik untuk PDF persetujuan.
pub async fn data_persetujuan(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanData>,
) -> laravel::Result<Json<Value>> {
    let data = persetujuan::data(input.pasien_id).await?;

    Ok(Json(json!({ "success": true, "data": data })))
}

/// Simpan PDF persetujuan yang dibuat frontend; berkas yang ditolak menjawab 422 seperti lama.
pub async fn simpan_pdf(_pengguna: Authenticated<User>, Valid(input): Valid<MasukanPdf>) -> laravel::Result<Response> {
    let balasan = match persetujuan::simpan_pdf(&input.pdf_file, &input.filename).await? {
        Ok(jalur) => {
            Json(json!({ "success": true, "message": "PDF berhasil disimpan", "path": jalur })).into_response()
        }
        Err(pesan) => Json(json!({ "success": false, "message": pesan }))
            .with_status(422)
            .into_response(),
    };

    Ok(balasan)
}

/// Tandai pasien sudah menandatangani persetujuan umum.
pub async fn tandai(_pengguna: Authenticated<User>, Valid(input): Valid<MasukanData>) -> laravel::Result<Json<Value>> {
    persetujuan::tandai(&Pelaku::from(&*_pengguna), input.pasien_id).await?;

    Ok(Json(
        json!({ "success": true, "message": "Status tanda tangan berhasil diperbarui" }),
    ))
}

/// Rute modul ini. Izinnya mengikuti `can:` pada rute aplikasi lama; daftar dan dropdown wilayah
/// cukup dengan login.
pub fn routes(route: &mut Router) {
    route.prefix("/pasien").middleware(Authenticate).group(|route| {
        route.get("/", daftar);
        route.get("/singkron", singkron);
        route.get("/riwayat/{no_rm}", riwayat);
        route.get("/kabupaten/{id}", kabupaten);
        route.get("/kecamatan/{id}", kecamatan);
        route.get("/desa/{id}", desa);
    });

    route
        .prefix("/pasien")
        .middleware(Authenticate)
        .middleware(can("pasien.create".to_owned()))
        .group(|route| {
            route.post("/store", simpan);
        });

    route
        .prefix("/pasien")
        .middleware(Authenticate)
        .middleware(can("pasien.update".to_owned()))
        .group(|route| {
            route.post("/verifikasi", verifikasi);
        });

    // Rute `/api/*` yang diautentikasi dengan sesi (R-03).
    route
        .prefix("/api/pasien")
        .middleware(Authenticate)
        .middleware(can("pasien.view".to_owned()))
        .group(|route| {
            route.post("/get-patient-data-pdf", data_persetujuan);
        });

    route
        .prefix("/api/pasien")
        .middleware(Authenticate)
        .middleware(can("pasien.update".to_owned()))
        .group(|route| {
            route.post("/save-pdf-to-server", simpan_pdf);
            route.post("/update-gen-const", tandai);
        });
}
