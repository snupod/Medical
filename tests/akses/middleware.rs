//! Test middleware `can(izin)` dan `pastikan_modul(kode)`, dan proses `akses_otorisasi`:
//! membatasi permintaan menurut izin pengguna dan modul yang aktif.

use app::modules::akses::{Role, User, peran};
use app::modules::pengaturan::{JenisFasilitas, fasilitas};
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;

use super::dukungan::pegawai_dengan_peran;

/// Rute uji yang dilindungi kedua middleware; didaftarkan lewat `with_routing` pada aplikasi
/// uji di bawah.
mod rute_uji {
    use laravel::prelude::*;

    use app::modules::akses::{User, can, pastikan_modul};

    pub fn routes(route: &mut Router) {
        route
            .get("/uji/can", |pengguna: Authenticated<User>| async move {
                format!("izin-ok-{}", pengguna.id)
            })
            .middleware(can("kasir.transaksi".to_owned()));

        route
            .get("/uji/modul", || async { "modul-ok" })
            .middleware(pastikan_modul("rawat_inap".to_owned()));
    }
}

/// Aplikasi uji dengan rute ber-middleware di atas aplikasi bawaan.
fn aplikasi_uji() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(rute_uji::routes);
        })
        .create()
}

/// Aplikasi uji untuk instalasi praktik mandiri.
fn aplikasi_mandiri() -> Application {
    app::testing::configure()
        .with_env("KODE_FASILITAS", "MANDIRI")
        .with_routing(|routing, _| {
            routing.web(rute_uji::routes);
        })
        .create()
}

/// Rute berizin diizinkan untuk pengguna yang berizin, ditolak 403 untuk yang tidak.
#[laravel::test(app = aplikasi_uji)]
async fn alur_akses_otorisasi(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    let berizin = pegawai_dengan_peran(&["Kasir"]).await?;
    let tidak_berizin = pegawai_dengan_peran(&["Radiografer"]).await?;

    let pengguna = User::find(berizin).await?.expect("pengguna berizin");
    assert_eq!(app.get("/uji/can").acting_as(&pengguna).await.status(), 200);

    let pengguna = User::find(tidak_berizin).await?.expect("pengguna tanpa izin");
    assert_eq!(app.get("/uji/can").acting_as(&pengguna).await.status(), 403);
    Ok(())
}

/// Pengguna tamu ditolak 403 oleh `can`, sama seperti `can:` di belakang `auth`.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_akses_otorisasi_tamu(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    assert_eq!(app.get("/uji/can").await.status(), 403);
    Ok(())
}

/// Rute modul diizinkan bila modulnya aktif pada fasilitas ini.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_akses_otorisasi_modul_aktif(app: Application) -> laravel::Result<()> {
    fasilitas().await?;

    // Rumah sakit mengaktifkan modul `rawat_inap`.
    assert_eq!(app.get("/uji/modul").await.status(), 200);
    Ok(())
}

/// Modul yang tidak aktif pada jenis fasilitas ini ditolak 404.
#[laravel::test(app = aplikasi_mandiri)]
async fn gagal_akses_otorisasi_modul_tidak_aktif(app: Application) -> laravel::Result<()> {
    fasilitas().await?;

    // Modul `rawat_inap` hanya aktif di rumah sakit; praktik mandiri tidak menawarkannya.
    assert!(!JenisFasilitas::Mandiri.mendukung_inap());
    assert_eq!(app.get("/uji/modul").await.status(), 404);
    Ok(())
}

/// Perubahan izin terbaca pada permintaan berikutnya: izin tidak ditembolok lintas permintaan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_akses_otorisasi_izin_berubah(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    let id = pegawai_dengan_peran(&["Radiografer"]).await?;
    let pengguna = User::find(id).await?.expect("pengguna");
    assert_eq!(app.get("/uji/can").acting_as(&pengguna).await.status(), 403);

    // Tambahkan peran Kasir pada posisi kerjanya; permintaan baru memuat izin baru.
    let posker: i64 = db::query!("SELECT status_pegawaian FROM staff WHERE user_id = {id}")
        .scalar()
        .await?
        .expect("pegawai punya posisi kerja");
    let kasir = Role::query()
        .filter(Role::name.eq("Kasir"))
        .first()
        .await?
        .expect("peran Kasir");
    db::table("posker_role")
        .insert(values! { posker_id: posker, role_id: kasir.id })
        .await?;

    let pengguna = User::find(id).await?.expect("pengguna");
    assert_eq!(app.get("/uji/can").acting_as(&pengguna).await.status(), 200);
    Ok(())
}

/// Izin tetap diperiksa ulang tiap permintaan; tidak ada jalur peringatan pada otorisasi.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_akses_otorisasi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    let id = pegawai_dengan_peran(&["Kasir"]).await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    // Dua permintaan beruntun hasilnya sama: izin tidak menyisakan peringatan.
    assert_eq!(app.get("/uji/can").acting_as(&pengguna).await.status(), 200);
    assert_eq!(app.get("/uji/can").acting_as(&pengguna).await.status(), 200);
    Ok(())
}

/// Akun yang terputus dari data kepegawaian (tanpa posisi kerja) ditolak 403 di halaman
/// berizin; port `RantaiOtorisasiTest::test_pengguna_tanpa_posker_ditolak_di_halaman_yang_dilindungi`
/// sekaligus regresi implementasi lama yang memberinya peran Admin.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_akses_otorisasi_tanpa_posker(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    let pengguna = create!(User {
        name: "Tanpa Posisi",
        email: "tanpa-posisi@example.com",
        password: "rahasia",
    })
    .await?;

    app.get("/uji/can").acting_as(&pengguna).await.assert_forbidden();
    Ok(())
}
