//! Endpoint `/api/*` yang diautentikasi dengan sesi (SPA Inertia), seperti `statefulApi`
//! aplikasi lama. Didaftarkan pada grup `web`, bukan grup `api`, sehingga sesi dan CSRF
//! tetap berjalan di sana (revisi R-03); endpoint server-to-server nanti memakai grup `api`
//! yang sejati atau kunci API.

use laravel::routing::Router;

use crate::modules;

pub fn routes(route: &mut Router) {
    modules::pengaturan::routes(route);
}
