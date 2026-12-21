use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::*;
use laravel::{Application, inertia};

use crate::http::middleware::HandleInertiaRequests;
use crate::modules::akses::PenggunaLogin;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            // Penyedia kustom: field `login` boleh berisi email atau username, seperti aplikasi lama.
            auth.session::<PenggunaLogin>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .web(routes::api::routes)
                .health("/health");
        })
        .with_middleware(|middleware, _| {
            // nginx lokal adalah satu-satunya proxy langsung: tanpa ini aplikasi melihat
            // 127.0.0.1 sebagai IP klien dan mengira permintaan selalu http.
            middleware.trust_proxies(["127.0.0.1"]);

            // Cookie yang ditulis JavaScript peramban (state sidebar + preferensi tampilan
            // di panel Sesuaikan) tidak boleh terenkripsi, agar terbaca server apa adanya;
            // pola yang sama dengan `encryptCookies(except: ['sidebar_state'])` aplikasi lama.
            middleware.replace(EncryptCookies::except([
                "sidebar_state",
                "tema",
                "aksen",
                "kepadatan",
                "tataLetak",
                "kontainer",
            ]));

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
                web.append(crate::http::middleware::demo::setelah_keluar);
            });
        })
        .with_errors(|errors, _| {
            // Frontend lama menunggu status 419 saat sesi kedaluwarsa: interceptor axios memuat
            // ulang token lalu mengulang permintaan, listener Inertia mengarahkan ke `/login`
            // (resources/js/app.tsx aplikasi lama). Framework 0.3 menandai galat CSRF dengan
            // 403 TokenMismatch, jadi status 419 dipulihkan di sini agar kontraknya tetap.
            errors.render(|_: &TokenMismatch, request, _| {
                let isi = if request.wants_json() {
                    Json(serde_json::json!({ "message": "CSRF token mismatch." }))
                        .with_status(419)
                        .into_response()
                } else {
                    Response::new(
                        "<html><body><div class=\"laravel-error\"><div class=\"center\">\
                         <strong>419</strong><span>Page Expired</span></div></div></body></html>",
                    )
                    .with_header("content-type", "text/html; charset=utf-8")
                    .with_status(419)
                };

                Some(isi)
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
