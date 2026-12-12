//! Test halaman pengaturan UI (#018): `GET /pengaturan` sebagai halaman Inertia.
//! Datanya tetap lewat proses JSON yang sudah ada; halaman ini hanya pintu masuk UI.

use app::modules::akses::{User, peran};
use app::modules::pengaturan::fasilitas;
use laravel::testing::prelude::*;

use app::testing::pegawai_dengan_peran;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Admin berizin `settings.view` membuka halaman; tanpa izin ditolak; tamu dialihkan ke login.
#[laravel::test(app = aplikasi_uji)]
async fn halaman_pengaturan_izin(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    let id_admin = pegawai_dengan_peran("Admin", "halaman-admin@example.com").await?;
    let admin = User::find(id_admin).await?.expect("pengguna admin");
    app.get("/pengaturan")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("pengaturan/index");

    let id_tolak = pegawai_dengan_peran("Radiografer", "halaman-tolak@example.com").await?;
    let tolak = User::find(id_tolak).await?.expect("pengguna tanpa izin");
    app.get("/pengaturan").acting_as(&tolak).await.assert_forbidden();

    app.get("/pengaturan").await.assert_redirect();

    Ok(())
}
