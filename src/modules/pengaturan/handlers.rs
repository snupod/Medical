//! Handler pengaturan: menerjemahkan HTTP menjadi panggilan aksi. Path dan balasannya sama
//! dengan `routes/api.php` aplikasi lama (`/api/web-settings/*`), dijaga test.

use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::routing::Router;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::modules::akses::{User, can};

use super::WebSetting;
use super::actions::{self, Bpjs, GudangUtama, Identitas, Sehat};

/// Masukan alih tombol, sesuai validasi `updateToggle` aplikasi lama; kode yang tidak
/// dikenal ditolak di aksi (bug `toggleTindakanAll` yang menyebabkan 500, revisi R-15).
#[laravel::input]
#[validate(anyone)]
pub struct Alih {
    #[validate(required)]
    pub toggle_type: String,
    #[validate(required)]
    pub value: bool,
}

/// Simpan identitas aplikasi; bila ada berkas logo terunggah, ia disimpan lewat proses
/// `pengaturan_gambar_profil` pada permintaan yang sama.
pub async fn perbarui_identitas(
    pengguna: Authenticated<User>,
    input: ValidRequest<Identitas>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (input, request) = input.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    let mut pengaturan = actions::simpan_identitas(pengguna.id, &input).await?;

    if let Some(berkas) = &input.profile_image {
        let nama = actions::simpan_gambar_profil(pengguna.id, berkas, bahasa).await?;
        pengaturan.profile_image = Some(nama);
    }

    Ok(Json(json!({
        "success": true,
        "message": bahasa.pilih("Pengaturan berhasil diperbarui!", "Settings updated successfully!"),
        "data": prop_identitas(&pengaturan),
    })))
}

/// Alihkan tombol layanan luar.
pub async fn alihkan(
    pengguna: Authenticated<User>,
    input: ValidRequest<Alih>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (input, request) = input.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    let keadaan = actions::alihkan_toggle(pengguna.id, &input.toggle_type, input.value, bahasa).await?;

    Ok(Json(json!({
        "success": true,
        "message": bahasa.pilih("Pengaturan berhasil diperbarui!", "Settings updated successfully!"),
        "data": keadaan,
    })))
}

/// Keadaan ketiga tombol alih.
pub async fn keadaan(pengguna: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let keadaan = actions::keadaan_toggle(pengguna.id).await?;

    Ok(Json(json!({
        "success": true,
        "data": keadaan,
    })))
}

/// Identitas aplikasi sebagai JSON, tanpa mengekspos modelnya langsung.
fn prop_identitas(pengaturan: &WebSetting) -> serde_json::Value {
    json!({
        "id": pengaturan.id,
        "nama": pengaturan.nama,
        "alamat": pengaturan.alamat,
        "profile_image": pengaturan.profile_image,
        "kode_klinik": pengaturan.kode_klinik,
        "kode_group_klinik": pengaturan.kode_group_klinik,
        "no_telp": pengaturan.no_telp,
        "video_youtube": pengaturan.video_youtube,
        "is_bpjs_active": pengaturan.is_bpjs_active,
        "is_satusehat_active": pengaturan.is_satusehat_active,
        "is_gudangutama_active": pengaturan.is_gudangutama_active,
        "token_monitor": pengaturan.token_monitor,
    })
}

/// Kredensial seluruh layanan luar untuk dialog pengaturan (dijaga `settings.view`);
/// bentuk `data` sama dengan `show` aplikasi lama.
pub async fn kredensial(pengguna: Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let (pengaturan, bpjs, sehat, luar) = actions::baca_kredensial(pengguna.id).await?;

    Ok(Json(json!({
        "success": true,
        "data": {
            "setting": pengaturan.as_ref().map(prop_identitas),
            "set_bpjs": bpjs.as_ref().map(|b| json!({
                "id": b.id,
                "KPFK": b.kpfk,
                "CONSID": b.consid,
                "USERNAME": b.username,
                "PASSWORD": b.password,
                "SECRET_KEY": b.secret_key,
                "USER_KEY": b.user_key,
                "user_mjkn": b.user_mjkn,
                "password_mjkn": b.password_mjkn,
                "kedeputian_wilayah": b.kedeputian_wilayah,
                "kantor_cabang": b.kantor_cabang,
            })),
            "set_sehat": sehat.as_ref().map(|s| json!({
                "id": s.id,
                "org_id": s.org_id,
                "client_id": s.client_id,
                "client_secret": s.client_secret,
            })),
            "external_databases": luar.iter().map(|d| json!({
                "id": d.id,
                "name": d.name,
                "host": d.host,
                "database": d.database,
                "username": d.username,
                "port": d.port,
                "active": d.active,
            })).collect::<Vec<_>>(),
        },
    })))
}

/// Simpan kredensial BPJS.
pub async fn simpan_bpjs(
    pengguna: Authenticated<User>,
    input: ValidRequest<Bpjs>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (input, request) = input.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    let tersimpan = actions::simpan_bpjs(pengguna.id, &input).await?;

    Ok(Json(json!({
        "success": true,
        "message": bahasa.pilih("Setting BPJS berhasil diperbarui.", "BPJS settings updated successfully."),
        "data": { "id": tersimpan.id },
    })))
}

/// Simpan kredensial Satu Sehat.
pub async fn simpan_sehat(
    pengguna: Authenticated<User>,
    input: ValidRequest<Sehat>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (input, request) = input.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    let tersimpan = actions::simpan_sehat(pengguna.id, &input).await?;

    Ok(Json(json!({
        "success": true,
        "message": bahasa.pilih("Setting Satu Sehat berhasil diperbarui.", "Satu Sehat settings updated successfully."),
        "data": { "id": tersimpan.id },
    })))
}

/// Pilih database eksternal gudang utama yang aktif.
pub async fn pilih_gudang(
    pengguna: Authenticated<User>,
    input: ValidRequest<GudangUtama>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (input, request) = input.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    actions::pilih_gudang_utama(pengguna.id, &input.gudang_utama_id).await?;

    Ok(Json(json!({
        "success": true,
        "message": bahasa.pilih("Gudang utama berhasil dipilih.", "Main warehouse selected successfully."),
    })))
}

/// Matikan seluruh database eksternal gudang utama.
pub async fn atur_ulang_gudang(
    pengguna: Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    actions::atur_ulang_gudang_utama(pengguna.id).await?;

    Ok(Json(json!({
        "success": true,
        "message": bahasa.pilih("Reset gudang utama berhasil.", "Main warehouse reset successfully."),
    })))
}

/// Buat ulang token monitor publik; token lama langsung tidak berlaku (izin di aksi).
pub async fn buat_token_monitor(
    pengguna: Authenticated<User>,
    request: Request,
) -> laravel::Result<Json<serde_json::Value>> {
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    let token = actions::buat_token_monitor(pengguna.id).await?;

    Ok(Json(json!({
        "success": true,
        "message": bahasa.pilih(
            "Token monitor berhasil dibuat ulang!",
            "Monitor token regenerated successfully!"
        ),
        "data": { "token_monitor": token },
    })))
}

/// Halaman pengaturan; dijaga autentikasi dan izin `settings.view`.
pub async fn halaman(_pengguna: Authenticated<User>) -> Page {
    inertia::render("pengaturan/index", props! {})
}

/// Rute `/api/web-settings/*` milik modul ini; didaftarkan pada grup `web` (sesi + CSRF)
/// seperti `statefulApi` aplikasi lama (revisi R-03).
pub fn routes(route: &mut Router) {
    // Halaman pengaturan UI baru (#018); datanya dibaca dari endpoint JSON di bawah.
    route
        .get("/pengaturan", halaman)
        .middleware(Authenticate)
        .middleware(can("settings.view".to_owned()));

    route
        .prefix("/api/web-settings")
        .middleware(Authenticate)
        .group(|route| {
            route.post("/update", perbarui_identitas);
            route.post("/toggle", alihkan);
            route.get("/toggle-states", keadaan);
            route.get("/show", kredensial);
            route.post("/set-bpjs", simpan_bpjs);
            route.post("/set-satusehat", simpan_sehat);
            route.post("/set-active-gudang", pilih_gudang);
            route.post("/token-monitor", buat_token_monitor);
            route.post("/reset-active-gudang", atur_ulang_gudang);
        });
}
