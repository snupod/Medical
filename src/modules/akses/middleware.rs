//! Middleware modul `akses`: `can(izin)`, `pastikan_modul(kode)`, dan `kunci_api_gudang`.
//!
//! `can` menggantikan `Gate::before` dan middleware `can:` aplikasi lama. `pastikan_modul`
//! menggantikan pemeriksaan modul aktif per rute; daftar modul aktif diterima lewat kontrak
//! [`PenyediaModul`] yang disediakan modul `pengaturan`, bukan dari modul itu langsung.
//! `kunci_api_gudang` menggantikan `ValidateGudangUtamaApiKey`.

use laravel::auth::Auth;
use laravel::http::{Json, Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::config::gudang::GudangUtama;
use crate::kernel::kontrak::PenyediaModul;

use super::{User, periksa_izin};

/// Izinkan bila pengguna berizin `nama` (`domain.aksi`); jika tidak, 403. Pengguna tamu juga
/// ditolak, sama seperti `can:` aplikasi lama yang selalu di belakang `auth`.
#[middleware]
pub async fn can(auth: Auth<User>, request: Request, next: Next, nama: String) -> laravel::Result<Response> {
    let Some(pengguna) = auth.user().await? else {
        return Err(laravel::abort(403));
    };

    periksa_izin(pengguna.id, &nama).await?;

    Ok(next.run(request).await)
}

/// Izinkan bila modul `kode` aktif pada fasilitas ini; jika tidak, 404 (halaman tidak
/// ditawarkan pada instalasi ini).
#[middleware]
pub async fn pastikan_modul(request: Request, next: Next, kode: String) -> laravel::Result<Response> {
    let penyedia = laravel::resolve::<dyn PenyediaModul>().await?;
    let aktif = penyedia.modul_aktif().await?;

    if !aktif.contains(&kode) {
        return Err(laravel::abort(404));
    }

    Ok(next.run(request).await)
}

/// Lindungi endpoint yang dipakai instalasi gudang utama: kunci API dikirim lewat header
/// `Authorization: Bearer`, `X-Gudang-API-Key`, atau `X-API-Key` dan dibandingkan dengan
/// `GUDANG_API_KEY` tanpa membebankan waktunya. Bila kuncinya belum dikonfigurasi, endpoint
/// ditutup dengan 500 agar tidak bisa diakses diam-diam.
#[middleware]
pub async fn kunci_api_gudang(request: Request, next: Next) -> laravel::Result<Response> {
    let diharapkan = laravel::config().section::<GudangUtama>().api_key.clone();
    let Some(kunci) = diharapkan.as_deref().filter(|kunci| !kunci.is_empty()) else {
        return Ok(galat(
            500,
            "Server configuration error",
            "API key gudang utama belum dikonfigurasi",
        ));
    };

    let Some(dikirim) = kunci_dikirim(&request) else {
        return Ok(galat(
            401,
            "Unauthorized",
            "API key required untuk mengakses endpoint gudang utama",
        ));
    };

    if !sama_konstan(kunci, &dikirim) {
        return Ok(galat(401, "Unauthorized", "Invalid API key"));
    }

    Ok(next.run(request).await)
}

/// Kunci API yang dikirim pemanggil, dari header `Authorization: Bearer`, `X-Gudang-API-Key`,
/// atau `X-API-Key`.
fn kunci_dikirim(request: &Request) -> Option<String> {
    let bearer = request
        .header("authorization")
        .and_then(|header| header.split_once(' '))
        .filter(|(jenis, _)| jenis.eq_ignore_ascii_case("bearer"))
        .map(|(_, nilai)| nilai.trim());

    bearer
        .or(request.header("x-gudang-api-key"))
        .or(request.header("x-api-key"))
        .map(str::trim)
        .filter(|kunci| !kunci.is_empty())
        .map(str::to_owned)
}

/// Bandingkan dua kunci dalam waktu yang sama berapa pun posisi bedanya.
fn sama_konstan(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |beda, (x, y)| beda | (x ^ y)) == 0
}

/// Balasan galat berbentuk JSON yang sama dengan aplikasi lama.
fn galat(status: u16, kategori: &str, pesan: &str) -> Response {
    Json(serde_json::json!({
        "success": false,
        "error": kategori,
        "message": pesan,
    }))
    .with_status(status)
    .into_response()
}
