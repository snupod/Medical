//! Test proses `pasien_registrasi`: mendaftarkan pasien baru dengan nomor rekam medis berurutan.

use std::sync::Arc;
use std::time::Duration;

use app::kernel::galat::{Galat, JenisGalat};
use app::kernel::kontrak::KunciAtomik;
use app::kernel::kontrak::kunci::{BagianKritis, Bungkus};
use app::modules::pasien::PasienDidaftarkan;
use async_trait::async_trait;
use laravel::db;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;

use super::dukungan::{daftarkan, form_baru, form_lengkap, pasien, siapkan, wilayah};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Pasien pertama memperoleh nomor `000001`, yang kedua `000002`; barisnya membawa stempel audit
/// dan event pendaftaran dikirim untuk pendengar modul lain.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pasien_registrasi(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-registrasi@example.com").await?;
    let events = laravel::event::fake();

    app.post("/pasien/store")
        .acting_as(&pengguna)
        .form(form_baru("Budi Santoso", "3501", &induk))
        .await
        .assert_redirect()
        .assert_session_has("success", "Pasien berhasil didaftarkan atau diperbarui!");

    let budi = pasien("000001").await?;
    assert_eq!(budi.nama, "Budi Santoso");
    assert_eq!(budi.uuid.len(), 36);
    assert_eq!(budi.kewarganegaraan, "wni");
    assert_eq!(budi.verifikasi, Some(1));
    assert_eq!(budi.user_input.as_deref(), Some("Pegawai Admin"));
    assert_eq!(budi.kelamin_id, Some(induk.kelamin));
    assert_eq!(budi.tanggal_lahir.map(|t| t.to_string()), Some("1990-05-17".to_owned()));

    app.post("/pasien/store")
        .acting_as(&pengguna)
        .form(form_baru("Siti Aminah", "3502", &induk))
        .await
        .assert_redirect();
    assert_eq!(pasien("000002").await?.nama, "Siti Aminah");

    events.assert_dispatched_where::<PasienDidaftarkan>(|e| e.pasien_id == budi.id);
    events.assert_dispatched_times::<PasienDidaftarkan>(2);

    Ok(())
}

/// Mendaftarkan ulang dengan NIK yang sama memperbarui pasien yang sudah ada: nomor rekam medis,
/// data BPJS, dan status terverifikasinya dipertahankan (R-21: dulu semuanya dikosongkan).
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_registrasi_pasien_sudah_ada(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-ulang@example.com").await?;
    let wilayah = wilayah().await?;
    // NIK yang sama dengan yang diisi form verifikasi (`form_lengkap`).
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3515171705900001").await?;
    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .form(form_lengkap(&no_rm, &induk, &wilayah))
        .await
        .assert_redirect();

    let mut ulang = form_baru("Budi Santoso, S.Ked", "3515171705900001", &induk);
    ulang["telepon"] = serde_json::json!("089876543210");

    app.post("/pasien/store")
        .acting_as(&pengguna)
        .form(ulang)
        .await
        .assert_redirect();

    let budi = pasien(&no_rm).await?;
    assert_eq!(budi.nama, "Budi Santoso, S.Ked");
    assert_eq!(budi.telepon.as_deref(), Some("089876543210"));
    assert_eq!(budi.kode_ihs.as_deref(), Some("1000123456789"));
    assert_eq!(budi.kelas_bpjs.as_deref(), Some("Kelas III"));
    assert_eq!(budi.verifikasi, Some(2), "data tetap lengkap, status tidak direset");

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .expect("hitungan ada");
    assert_eq!(jumlah, 1, "tidak membuat pasien kedua");

    Ok(())
}

/// Foto pasien tersimpan di disk `pasien` dengan nama unik dan tercatat pada barisnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_registrasi_foto(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-foto@example.com").await?;
    let disk = laravel::storage::fake("pasien")?;

    app.post("/pasien/store")
        .acting_as(&pengguna)
        .attach("foto", Attachment::fake_image("budi.png", 80, 80))
        .form(form_baru("Budi Santoso", "3501", &induk))
        .await
        .assert_redirect();

    let foto = pasien("000001").await?.foto.expect("foto tercatat");
    assert!(foto.starts_with("pasien-") && foto.ends_with(".png"), "{foto}");
    disk.assert_exists(&foto).await;

    Ok(())
}

/// Form "pasien umum tanpa NIK" pada halaman lama: NIK dan nomor BPJS tidak dikirim, pilihan yang
/// kosong dikirim sebagai teks kosong, dan field `umum_tanpa_nik` ikut terkirim.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_registrasi_umum_tanpa_nik(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-umum@example.com").await?;

    app.post("/pasien/store")
        .acting_as(&pengguna)
        .form(serde_json::json!({
            "nama": "Pasien Umum",
            "umum_tanpa_nik": "1",
            "tgl_lahir": "1990-05-17",
            "kelamin": induk.kelamin.to_string(),
            "telepon": "",
            "alamat": "",
            "goldar": "",
            "pernikahan": "",
        }))
        .await
        .assert_redirect();

    let umum = pasien("000001").await?;
    assert_eq!(umum.nama, "Pasien Umum");
    assert_eq!(
        (umum.nik, umum.no_bpjs, umum.goldar_id, umum.pernikahan_id),
        (None, None, None, None)
    );
    assert_eq!(umum.verifikasi, Some(1));

    Ok(())
}

/// Masukan kurang atau tidak sah ditolak pada fieldnya: nama, tanggal lahir, kelamin yang tidak
/// ada, dan berkas yang bukan gambar.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pasien_registrasi_masukan_kurang(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-kurang@example.com").await?;

    let mut tanpa_nama = form_baru("", "3501", &induk);
    tanpa_nama.as_object_mut().expect("objek").remove("nama");
    app.post("/pasien/store")
        .acting_as(&pengguna)
        .from("/pasien")
        .form(tanpa_nama)
        .await
        .assert_redirect_back_with_errors(&["nama"]);

    let mut tanpa_tanggal = form_baru("Budi Santoso", "3501", &induk);
    tanpa_tanggal.as_object_mut().expect("objek").remove("tgl_lahir");
    app.post("/pasien/store")
        .acting_as(&pengguna)
        .from("/pasien")
        .form(tanpa_tanggal)
        .await
        .assert_redirect_back_with_errors(&["tgl_lahir"]);

    let mut kelamin_asing = form_baru("Budi Santoso", "3501", &induk);
    kelamin_asing["kelamin"] = serde_json::json!("9999");
    app.post("/pasien/store")
        .acting_as(&pengguna)
        .from("/pasien")
        .form(kelamin_asing)
        .await
        .assert_redirect_back_with_errors(&["kelamin"]);

    app.post("/pasien/store")
        .acting_as(&pengguna)
        .attach("foto", Attachment::fake("catatan.txt", 10))
        .form(form_baru("Budi Santoso", "3501", &induk))
        .from("/pasien")
        .await
        .assert_redirect_back_with_errors(&["foto"]);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .expect("hitungan ada");
    assert_eq!(jumlah, 0);

    Ok(())
}

/// Kunci yang sedang dipegang proses lain menolak pendaftaran dengan 409 dan tidak menyimpan apa pun
/// (R-20).
struct KunciSibuk;

#[async_trait]
impl KunciAtomik for KunciSibuk {
    async fn pakai(&self, _: &str, _: Duration, _: Duration, _: BagianKritis) -> Result<Bungkus, Galat> {
        Err(Galat::baru(JenisGalat::KunciSibuk, "sibuk"))
    }
}

/// Peran tanpa `pasien.create` ditolak 403; kunci nomor rekam medis yang sibuk menjawab 409.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pasien_registrasi_tanpa_izin_dan_kunci_sibuk(app: Application) -> laravel::Result<()> {
    let (induk, _admin) = siapkan("pasien-registrasi-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "pasien-registrasi-perawat@example.com").await?;

    app.post("/pasien/store")
        .acting_as(&perawat)
        .form(form_baru("Budi Santoso", "3501", &induk))
        .await
        .assert_forbidden();

    app.swap_as(Arc::new(KunciSibuk) as Arc<dyn KunciAtomik>);
    app.post("/pasien/store")
        .acting_as(&_admin)
        .from("/pasien")
        .form(form_baru("Budi Santoso", "3501", &induk))
        .await
        .assert_status(409);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .expect("hitungan ada");
    assert_eq!(jumlah, 0);

    Ok(())
}

/// Mendaftarkan berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pasien_registrasi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-hening-registrasi@example.com").await?;

    for n in 1..=2 {
        app.post("/pasien/store")
            .acting_as(&pengguna)
            .form(form_baru(&format!("Pasien {n}"), &format!("350{n}"), &induk))
            .await
            .assert_redirect();
    }
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM pasiens")
        .scalar()
        .await?
        .expect("hitungan ada");
    assert_eq!(jumlah, 2);

    Ok(())
}
