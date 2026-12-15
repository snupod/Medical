//! Kontrak Inertia dengan frontend lama: bentuk prop bersama harus sama dengan
//! `medisarva/app/Http/Middleware/HandleInertiaRequests.php`, yang dijaga test.
//!
//! Dua hal sengaja berbeda: kredensial BPJS (`set_bpjs`) tidak dibagikan ke peramban (R-02),
//! dan data yang datang dari database baru diambil saat halaman dirender, bukan saat permintaan
//! berakhir dengan redirect.

use serde::Serialize;

use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::modules::akses::{User, izin_pengguna};
use crate::modules::pengaturan::{JenisFasilitas, WebSetting, fasilitas_aktif, kode_modul_pada};

pub struct HandleInertiaRequests;

/// Identitas pengguna di prop `auth.user`.
#[derive(Serialize)]
struct AuthUser {
    id: i64,
    name: String,
    username: Option<String>,
    email: String,
    roles: Vec<String>,
}

/// Data prop `auth` yang dibagikan ke setiap halaman.
#[derive(Serialize, Default)]
struct AuthProps {
    user: Option<AuthUser>,
    permissions: Vec<String>,
}

/// Instalasi aktif pada prop `fasilitas`.
#[derive(Serialize)]
struct FasilitasProps {
    kode: String,
    nama: String,
    jenis: JenisFasilitas,
    jenis_label: &'static str,
    supports_inap: bool,
    modul: Vec<&'static str>,
}

/// Identitas aplikasi pada prop `web_setting`.
#[derive(Serialize)]
struct WebSettingProps {
    nama: Option<String>,
    kode_klinik: Option<String>,
    kode_group_klinik: Option<String>,
    alamat: Option<String>,
    profile_image: Option<String>,
    is_bpjs_active: bool,
    is_satusehat_active: bool,
    is_gudangutama_active: bool,
}

/// Prop `auth` menurut pengguna di sesi: identitas dan seluruh izinnya (sekali per permintaan).
async fn prop_auth(pengguna: Option<User>) -> laravel::Result<serde_json::Value> {
    let Some(pengguna) = pengguna else {
        return Ok(serde_json::to_value(AuthProps::default())?);
    };

    let izin = izin_pengguna(pengguna.id).await?;

    Ok(serde_json::to_value(AuthProps {
        user: Some(AuthUser {
            id: pengguna.id,
            name: pengguna.name,
            username: pengguna.username,
            email: pengguna.email,
            roles: izin.peran().to_vec(),
        }),
        permissions: izin.daftar().map(str::to_owned).collect(),
    })?)
}

/// Prop `fasilitas` menurut instalasi aktif, atau `null` bila belum ada fasilitas.
async fn prop_fasilitas() -> laravel::Result<serde_json::Value> {
    let Some(fasilitas) = fasilitas_aktif().await? else {
        return Ok(serde_json::Value::Null);
    };

    Ok(serde_json::to_value(FasilitasProps {
        kode: fasilitas.kode.clone(),
        nama: fasilitas.nama.clone(),
        jenis: fasilitas.jenis,
        jenis_label: fasilitas.jenis.label(),
        supports_inap: fasilitas.jenis.mendukung_inap(),
        modul: kode_modul_pada(&fasilitas),
    })?)
}

/// Prop `web_setting` dari satu baris `web_settings`, atau `null` bila belum diisi (R-12).
async fn prop_web_setting() -> laravel::Result<serde_json::Value> {
    let Some(pengaturan) = WebSetting::query().order_by(WebSetting::id).first().await? else {
        return Ok(serde_json::Value::Null);
    };

    Ok(serde_json::to_value(WebSettingProps {
        nama: pengaturan.nama,
        kode_klinik: pengaturan.kode_klinik,
        kode_group_klinik: pengaturan.kode_group_klinik,
        alamat: pengaturan.alamat,
        profile_image: pengaturan.profile_image,
        is_bpjs_active: pengaturan.is_bpjs_active,
        is_satusehat_active: pengaturan.is_satusehat_active,
        is_gudangutama_active: pengaturan.is_gudangutama_active,
    })?)
}

/// Pesan flash lama memakai kunci `success`, `error`, dan `nomor_antrian` di sesi; kunci
/// rincian antrean online (`no_rm` dst.) ikut diteruskan untuk tautan cetaknya. Kuncinya
/// selalu ada di prop, bernilai `null` bila tidak diisi.
fn prop_flash(session: Option<&Session>) -> serde_json::Value {
    let ambil = |kunci: &str| {
        session
            .and_then(|session| session.get::<serde_json::Value>(kunci))
            .unwrap_or(serde_json::Value::Null)
    };

    serde_json::json!({
        "success": ambil("success"),
        "error": ambil("error"),
        "nomor_antrian": ambil("nomor_antrian"),
        "no_rm": ambil("no_rm"),
        "tanggal_daftar": ambil("tanggal_daftar"),
        "poli_nama": ambil("poli_nama"),
        "dokter_nama": ambil("dokter_nama"),
    })
}

/// Prop `sidebarOpen`: terbuka, kecuali cookie `sidebar_state` yang ditulis JavaScript berisi
/// lain dari `true`.
fn sidebar_terbuka(kondisi: Option<&str>) -> bool {
    kondisi.is_none_or(|isi| isi == "true")
}

/// Satu cookie pilihan tampilan yang hanya diterima bila termasuk daftarnya.
fn cookie_pilihan(request: &Request, nama: &str, pilihan: &[&str], bawaan: &str) -> String {
    request
        .cookie(nama)
        .filter(|isi| pilihan.contains(&isi.as_str()))
        .unwrap_or_else(|| bawaan.to_owned())
}

/// Preferensi tampilan pengguna dari cookie (panel Sesuaikan), agar permanen
/// dan terbaca server sejak render pertama — bukan hanya localStorage.
fn prop_tampilan(request: &Request) -> serde_json::Value {
    let aksen = cookie_pilihan(
        request,
        "aksen",
        &["emerald", "biru", "ungu", "rose", "oranye", "slate", "teal"],
        "emerald",
    );
    serde_json::json!({
        "tema": cookie_pilihan(request, "tema", &["terang", "gelap", "sistem"], "terang"),
        "aksen": if aksen == "teal" { "emerald" } else { &aksen },
        "kepadatan": cookie_pilihan(request, "kepadatan", &["ringkas", "nyaman", "luas"], "nyaman"),
        "tataLetak": cookie_pilihan(
            request,
            "tataLetak",
            &["sidebar", "mini", "compact", "floating", "topnav", "hybrid"],
            "sidebar",
        ),
        "kontainer": cookie_pilihan(request, "kontainer", &["penuh", "terbatas"], "penuh"),
        "bahasa": cookie_pilihan(request, "bahasa", &["id", "en"], "id"),
        "grup": request
            .cookie("grup")
            .map(|isi| {
                isi.split('-')
                    .filter(|token| {
                        ["umum", "master", "dataumum", "navigasi", "datamaster", "dm-umum", "dm-medis", "dm-gudang", "dm-aplikasi"]
                            .contains(token)
                    })
                    .collect::<Vec<_>>()
                    .join("-")
            })
            .unwrap_or_default(),
    })
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let pengguna: Option<User> = request.user().await?;
        let session = request.session().ok();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => session.and_then(|session| session.get::<String>("status")),
            auth => inertia::lazy(async move || -> laravel::Result<serde_json::Value> {
                Ok(serde_json::to_value(prop_auth(pengguna).await?)?)
            }),
            fasilitas => inertia::lazy(async || -> laravel::Result<serde_json::Value> { prop_fasilitas().await }),
            web_setting => inertia::lazy(async || -> laravel::Result<serde_json::Value> {
                prop_web_setting().await
            }),
            flash => prop_flash(session),
            sidebarOpen => sidebar_terbuka(request.cookie("sidebar_state").as_deref()),
            tampilan => prop_tampilan(request),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        // Setelah logout, tombol kembali peramban tidak bisa memulihkan halaman yang pernah
        // dibuka dengan sesi yang sudah mati.
        config.encrypt_history(true)
    }
}
