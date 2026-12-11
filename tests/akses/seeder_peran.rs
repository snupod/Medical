//! Proses `akses_seeder_peran`: memuat izin dan peran menurut matriks `peran_izin`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use app::kernel::galat::{Galat, JenisGalat};
use app::kernel::kontrak::PenyediaModul;
use app::kernel::peran_izin;
use app::modules::akses::{GUARD, Permission, Role, peran};
use app::modules::pengaturan::{JenisFasilitas, ModulKlinik, fasilitas};
use async_trait::async_trait;
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;

/// Kode modul yang aktif pada rumah sakit, instalasi bawaan `KODE_FASILITAS`.
fn modul_rumah_sakit() -> Vec<&'static str> {
    ModulKlinik::aktif_terurut(JenisFasilitas::RumahSakit)
}

/// Pasangan nama peran → nama izinnya menurut matriks.
fn harapan(modul_aktif: &[&str]) -> BTreeMap<String, BTreeSet<String>> {
    peran_izin::daftar_peran(modul_aktif)
        .map(|peran| {
            (
                peran.nama.to_owned(),
                peran_izin::izin_untuk_peran(peran).into_iter().collect(),
            )
        })
        .collect()
}

/// Pasangan nama peran → nama izin yang terpasang di database.
async fn terpasang() -> laravel::Result<BTreeMap<String, BTreeSet<String>>> {
    let pasangan: Vec<(String, String)> = db::query!(
        "SELECT r.name AS peran, p.name AS izin
         FROM role_has_permissions rp
         JOIN roles r ON r.id = rp.role_id
         JOIN permissions p ON p.id = rp.permission_id
         ORDER BY r.name, p.name"
    )
    .select_as()
    .await?;

    Ok(pasangan.into_iter().fold(BTreeMap::new(), |mut daftar, (peran, izin)| {
        daftar.entry(peran).or_default().insert(izin);
        daftar
    }))
}

fn aplikasi_puskesmas() -> Application {
    app::testing::configure()
        .with_env("KODE_FASILITAS", "PUSKESMAS")
        .create()
}

/// Perintah `db:seed` memuat izin dan peran yang persis sesuai matriks untuk fasilitas ini.
#[laravel::test]
async fn alur_akses_seeder_peran(app: Application) -> laravel::Result<()> {
    app.command("db:seed")
        .await
        .assert_successful()
        .assert_error_output_contains("peran");

    assert_eq!(terpasang().await?, harapan(&modul_rumah_sakit()));
    Ok(())
}

/// Semua izin terdaftar, peran hanya yang berlaku, dan semuanya pada guard yang sama.
#[laravel::test]
async fn sukses_akses_seeder_peran(_app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    let izin: BTreeSet<(String, String)> = Permission::all()
        .await?
        .into_iter()
        .map(|izin| (izin.name, izin.guard_name))
        .collect();
    let harapan_izin: BTreeSet<(String, String)> = peran_izin::semua_izin()
        .into_iter()
        .map(|nama| (nama, GUARD.to_owned()))
        .collect();
    assert_eq!(izin, harapan_izin);

    let peran: BTreeSet<String> = Role::all().await?.into_iter().map(|peran| peran.name).collect();
    assert_eq!(peran, harapan(&modul_rumah_sakit()).into_keys().collect());
    assert!(Role::all().await?.iter().all(|peran| peran.guard_name == GUARD));
    Ok(())
}

/// Dijalankan ulang: tidak menggandakan baris, mengembalikan hubungan yang rusak mengikuti
/// matriks, dan membiarkan peran di luar matriks beserta izinnya.
#[laravel::test]
async fn sukses_akses_seeder_peran_dijalankan_ulang(_app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    let guard_name = GUARD.to_owned();
    let peran_lain = create!(Role {
        name: "Peran Uji",
        guard_name
    })
    .await?;
    let izin = Permission::all().await?;
    let (id_izin, nama_izin) = (izin[0].id, izin[0].name.clone());

    db::table("role_has_permissions").delete().await?;
    db::table("role_has_permissions")
        .insert(values! { role_id: peran_lain.id, permission_id: id_izin })
        .await?;

    peran().await?;

    let mut diketahui = harapan(&modul_rumah_sakit());
    diketahui.insert(peran_lain.name, BTreeSet::from([nama_izin]));
    assert_eq!(terpasang().await?, diketahui);
    assert_eq!(
        db::table("permissions").count().await?,
        peran_izin::semua_izin().len() as u64,
        "izin tidak digandakan"
    );
    assert_eq!(
        db::table("roles").count().await?,
        diketahui.len() as u64,
        "peran tidak digandakan"
    );
    Ok(())
}

/// Peran mengikuti jenis fasilitas: modul yang tidak aktif tidak membawa perannya.
#[laravel::test(app = aplikasi_puskesmas)]
async fn sukses_akses_seeder_peran_mengikuti_jenis_fasilitas(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    let modul = ModulKlinik::aktif_terurut(JenisFasilitas::Puskesmas);
    let harapan_puskesmas = harapan(&modul);
    assert!(
        harapan_puskesmas.len() < harapan(&modul_rumah_sakit()).len(),
        "puskesmas memang punya peran lebih sedikit"
    );
    assert_eq!(terpasang().await?, harapan_puskesmas);
    Ok(())
}

/// Penyedia modul gagal: seeder gagal dan tidak menulis apa pun.
struct PenyediaGagal;

#[async_trait]
impl PenyediaModul for PenyediaGagal {
    async fn modul_aktif(&self) -> Result<Vec<String>, Galat> {
        Err(Galat::baru(JenisGalat::Sistem, "daftar modul aktif tidak terbaca"))
    }
}

#[laravel::test]
async fn gagal_akses_seeder_peran_penyedia_modul_gagal(app: Application) -> laravel::Result<()> {
    app.swap_as(Arc::new(PenyediaGagal) as Arc<dyn PenyediaModul>);

    assert!(peran().await.is_err());
    assert!(Permission::all().await?.is_empty());
    assert!(Role::all().await?.is_empty());
    Ok(())
}

/// Belum ada fasilitas: seeder tetap selesai tanpa peringatan, hanya dengan peran yang tidak
/// memerlukan modul apa pun.
#[laravel::test]
async fn peringatan_akses_seeder_peran_tanpa_peringatan(_app: Application) -> laravel::Result<()> {
    peran().await?;

    assert_eq!(terpasang().await?, harapan(&[]));
    Ok(())
}
