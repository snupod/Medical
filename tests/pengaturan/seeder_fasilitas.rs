//! Proses `pengaturan_seeder_fasilitas`: memuat daftar modul dan fasilitas aktif.

use app::modules::pengaturan::{
    JenisFasilitas, Modul, ModulKlinik, SettingFasilitas, fasilitas, fasilitas_aktif, kode_modul_aktif,
};
use laravel::db::{self, col, values};
use laravel::foundation::StartupError;
use laravel::testing::prelude::*;

/// Kode modul bawaan menurut jenis fasilitas, berurutan seperti kolom `urutan`.
fn harapan_modul(jenis: JenisFasilitas) -> Vec<&'static str> {
    ModulKlinik::aktif_terurut(jenis)
}

/// Kode modul yang terpasang aktif pada fasilitas.
fn kode_terpasang(fasilitas: &SettingFasilitas) -> Vec<&'static str> {
    fasilitas.modul_aktif.iter().map(|modul| modul.kode.kode()).collect()
}

/// Banyaknya baris pada sebuah tabel.
async fn jumlah(tabel: &str) -> laravel::Result<u64> {
    db::table(tabel).count().await
}

fn aplikasi_puskesmas() -> Application {
    app::testing::configure()
        .with_env("KODE_FASILITAS", "PUSKESMAS")
        .create()
}

fn aplikasi_mandiri() -> Application {
    app::testing::configure().with_env("KODE_FASILITAS", "MANDIRI").create()
}

/// Perintah `db:seed` menghasilkan daftar modul lengkap dan satu fasilitas aktif beserta
/// modul bawaannya.
#[laravel::test]
async fn alur_pengaturan_seeder_fasilitas(app: Application) -> laravel::Result<()> {
    app.command("db:seed")
        .await
        .assert_successful()
        .assert_error_output_contains("fasilitas");

    let modul = Modul::query().order_by(Modul::urutan).get().await?;
    assert_eq!(modul.len(), ModulKlinik::SEMUA.len());
    for (urutan, modul) in modul.iter().enumerate() {
        assert_eq!(modul.urutan, urutan as u8);
        assert_eq!(modul.nama, modul.kode.label());
        assert_eq!(modul.wajib, ModulKlinik::DEFAULT_AKTIF.contains(&modul.kode));
    }

    let fasilitas = fasilitas_aktif().await?.expect("ada fasilitas aktif");
    assert_eq!(fasilitas.kode, JenisFasilitas::RumahSakit.kode());
    assert_eq!(fasilitas.nama, JenisFasilitas::RumahSakit.label());
    assert!(fasilitas.aktif.is_some());
    assert_eq!(kode_terpasang(&fasilitas), harapan_modul(JenisFasilitas::RumahSakit));
    assert_eq!(kode_modul_aktif().await?, harapan_modul(JenisFasilitas::RumahSakit));
    Ok(())
}

/// Satu baris fasilitas saja; NIB dan kode Kemenkes dikosongkan, bukan diisi teks kosong.
#[laravel::test]
async fn sukses_pengaturan_seeder_fasilitas(_app: Application) -> laravel::Result<()> {
    fasilitas().await?;

    assert_eq!(jumlah("setting_fasilitas").await?, 1);
    assert_eq!(
        jumlah("setting_fasilitas_modul").await?,
        harapan_modul(JenisFasilitas::RumahSakit).len() as u64
    );

    let fasilitas = SettingFasilitas::query().first().await?.expect("fasilitas");
    assert!(fasilitas.nib.is_none() && fasilitas.kode_kemenkes.is_none());
    assert!(fasilitas.created_at.is_some() && fasilitas.updated_at.is_some());
    Ok(())
}

/// Dijalankan ulang: tidak menggandakan baris, memperbaiki nama modul yang diubah, dan
/// mengaktifkan kembali modul bawaan yang sempat dimatikan.
#[laravel::test]
async fn sukses_pengaturan_seeder_fasilitas_dijalankan_ulang(_app: Application) -> laravel::Result<()> {
    fasilitas().await?;

    let gudang = Modul::all()
        .await?
        .into_iter()
        .find(|modul| modul.kode == ModulKlinik::Gudang)
        .expect("modul gudang");
    db::table("modul")
        .filter(col("id").eq(gudang.id))
        .update(values! { nama: "Rusak" })
        .await?;
    db::table("setting_fasilitas_modul")
        .filter(col("modul_id").eq(gudang.id))
        .update(values! { aktif: false })
        .await?;

    fasilitas().await?;

    assert_eq!(jumlah("modul").await?, ModulKlinik::SEMUA.len() as u64);
    assert_eq!(jumlah("setting_fasilitas").await?, 1);
    assert_eq!(
        jumlah("setting_fasilitas_modul").await?,
        harapan_modul(JenisFasilitas::RumahSakit).len() as u64
    );

    let modul = Modul::query().find(gudang.id).await?.expect("modul gudang");
    assert_eq!(modul.nama, ModulKlinik::Gudang.label());
    assert!(kode_modul_aktif().await?.contains(&ModulKlinik::Gudang.kode()));
    Ok(())
}

/// Jenis fasilitas diikuti dari `KODE_FASILITAS`: kode, nama, jenis, dan modul bawaannya.
#[laravel::test(app = aplikasi_puskesmas)]
async fn sukses_pengaturan_seeder_fasilitas_mengikuti_jenis_fasilitas(_app: Application) -> laravel::Result<()> {
    fasilitas().await?;

    let fasilitas = fasilitas_aktif().await?.expect("fasilitas aktif");
    assert_eq!(fasilitas.kode, "PUSKESMAS");
    assert_eq!(fasilitas.nama, "Puskesmas");
    assert_eq!(fasilitas.jenis, JenisFasilitas::Puskesmas);
    assert!(!fasilitas.jenis.mendukung_inap());
    assert_eq!(kode_terpasang(&fasilitas), harapan_modul(JenisFasilitas::Puskesmas));
    Ok(())
}

/// Fasilitas tanpa modul terpasang memakai daftar bawaan jenisnya. Bila ada beberapa fasilitas,
/// yang paling akhir ditetapkan aktif yang dibaca.
#[laravel::test]
async fn sukses_pengaturan_seeder_fasilitas_modul_bawaan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    db::table("setting_fasilitas_modul").delete().await?;

    assert_eq!(kode_modul_aktif().await?, harapan_modul(JenisFasilitas::RumahSakit));

    app.travel(1.hours());
    db::table("setting_fasilitas")
        .insert(values! {
            kode: "BARU",
            nama: "Fasilitas Baru",
            jenis: "mandiri",
            aktif: laravel::now().timestamp(),
        })
        .await?;

    assert_eq!(kode_modul_aktif().await?, harapan_modul(JenisFasilitas::Mandiri));
    Ok(())
}

/// `KODE_FASILITAS` tak dikenal: aplikasi menolak menyala dan menyebut variabelnya, sehingga
/// kesalahan ketik tidak lagi berakhir sebagai instalasi tanpa fasilitas.
#[laravel::test]
async fn gagal_pengaturan_seeder_fasilitas_kode_tak_dikenal(_app: Application) -> laravel::Result<()> {
    let galat = app::testing::configure()
        .with_env("KODE_FASILITAS", "TIDAK_ADA")
        .try_create()
        .expect_err("aplikasi menyala padahal KODE_FASILITAS tak dikenal");

    assert!(matches!(galat, StartupError::Env(_)), "{galat}");
    assert!(galat.to_string().contains("KODE_FASILITAS"), "{galat}");
    assert_eq!(jumlah("modul").await?, 0);
    Ok(())
}

/// Instalasi terkecil selesai tanpa peringatan: hanya modul dasar yang terpasang.
#[laravel::test(app = aplikasi_mandiri)]
async fn peringatan_pengaturan_seeder_fasilitas_tanpa_peringatan(_app: Application) -> laravel::Result<()> {
    fasilitas().await?;

    let fasilitas = fasilitas_aktif().await?.expect("fasilitas aktif");
    assert_eq!(fasilitas.jenis, JenisFasilitas::Mandiri);
    assert_eq!(kode_terpasang(&fasilitas), harapan_modul(JenisFasilitas::Mandiri));
    assert_eq!(
        harapan_modul(JenisFasilitas::Mandiri).len(),
        ModulKlinik::DEFAULT_AKTIF.len()
    );
    Ok(())
}
