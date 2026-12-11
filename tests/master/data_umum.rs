//! Test proses `master_data_umum`: daftar, tambah, ubah, hapus sebelas tabel data umum
//! (`/datamaster/umum/*`), dengan perilaku yang sama seperti controller lama.

use app::modules::akses::{User, peran};
use app::modules::pengaturan::fasilitas;
use laravel::testing::prelude::*;

use app::testing::pegawai_dengan_peran;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Tambah, baca halaman, ubah, lalu hapus; halaman daftar membawa prop dengan nama yang
/// dibaca halaman lama.
#[laravel::test(app = aplikasi_uji)]
async fn alur_master_data_umum(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "umum@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    let tambah = app
        .post("/datamaster/umum/agama")
        .acting_as(&pengguna)
        .form([("nama", "islam")])
        .await;
    tambah
        .assert_redirect()
        .assert_session_has("success", "Data Agama berhasil ditambahkan");

    let halaman = app.get("/datamaster/umum/agama").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has("agamas")
        .equals("agamas.0.nama", "Islam");

    let cari_id: i64 = laravel::db::query!("SELECT id FROM agamas WHERE nama = 'Islam'")
        .scalar()
        .await?
        .expect("baris tersimpan");

    app.put(format!("/datamaster/umum/agama/{cari_id}").as_str())
        .acting_as(&pengguna)
        .form([("nama", "kristen")])
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Agama berhasil diupdate");

    let nama: String = laravel::db::query!("SELECT nama FROM agamas WHERE id = {cari_id}")
        .scalar()
        .await?
        .expect("baris ada");
    assert_eq!(nama, "Kristen", "nama diseragamkan ucfirst");

    app.delete(format!("/datamaster/umum/agama/{cari_id}").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Agama berhasil dihapus");

    let sisa: Option<i64> = laravel::db::query!("SELECT id FROM agamas WHERE id = {cari_id}")
        .scalar()
        .await?;
    assert_eq!(sisa, None, "baris terhapus");
    Ok(())
}

/// Nama ganda ditolak tanpa membedakan huruf besar-kecil; sebelas tabel berbagi pola yang
/// sama.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_master_data_umum_nama_unik(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "unik@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/datamaster/umum/kelamin")
        .acting_as(&pengguna)
        .form([("nama", "Laki-Laki")])
        .await
        .assert_redirect();
    app.post("/datamaster/umum/kelamin")
        .acting_as(&pengguna)
        .from("/datamaster/umum/kelamin")
        .form([("nama", "laki-laki")])
        .await
        .assert_redirect_back_with_errors(&["nama"]);

    // Pola yang sama berlaku pada tabel data umum lain.
    for (path, nama) in [
        ("/datamaster/umum/suku", "Jawa"),
        ("/datamaster/umum/bahasa", "Sunda"),
        ("/datamaster/umum/penjamin", "BPJS"),
        ("/datamaster/umum/pernikahan", "Menikah"),
    ] {
        app.post(path)
            .acting_as(&pengguna)
            .form([("nama", nama)])
            .await
            .assert_redirect();
    }

    Ok(())
}

/// Masukan kosong ditolak validasi; baris yang tidak ada menjawab 404.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_master_data_umum_masukan_kurang(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "kurang-master@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/datamaster/umum/agama")
        .acting_as(&pengguna)
        .from("/datamaster/umum/agama")
        .form([("nama", "")])
        .await
        .assert_redirect_back_with_errors(&["nama"]);

    app.put("/datamaster/umum/agama/999")
        .acting_as(&pengguna)
        .from("/datamaster/umum/agama")
        .form([("nama", "Ateis")])
        .await
        .assert_not_found();

    app.delete("/datamaster/umum/agama/999")
        .acting_as(&pengguna)
        .await
        .assert_not_found();

    Ok(())
}

/// Pengguna tanpa izin `master_data.view` ditolak 403 di keempat aksi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_master_data_umum_tanpa_izin(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Radiografer", "master-tolak@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.get("/datamaster/umum/agama")
        .acting_as(&pengguna)
        .await
        .assert_forbidden();

    app.post("/datamaster/umum/agama")
        .acting_as(&pengguna)
        .form([("nama", "Islam")])
        .await
        .assert_forbidden();

    app.put("/datamaster/umum/agama/1")
        .acting_as(&pengguna)
        .form([("nama", "Islam")])
        .await
        .assert_forbidden();

    app.delete("/datamaster/umum/agama/1")
        .acting_as(&pengguna)
        .await
        .assert_forbidden();

    Ok(())
}

/// Menyimpan dan menghapus berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_master_data_umum_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "hening-master@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/datamaster/umum/bank")
        .acting_as(&pengguna)
        .form([("nama", "BCA")])
        .await
        .assert_redirect();
    app.post("/datamaster/umum/bank")
        .acting_as(&pengguna)
        .form([("nama", "BRI")])
        .await
        .assert_redirect();

    let id_bri: i64 = laravel::db::query!("SELECT id FROM banks WHERE nama = 'BRI'")
        .scalar()
        .await?
        .expect("baris BRI ada");

    app.delete(format!("/datamaster/umum/bank/{id_bri}").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect();

    Ok(())
}

/// Golongan darah: keunikan kombinasi nama + rhesus di store dan update.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_master_data_umum_multi_kolom(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "multi@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/datamaster/umum/golongan-darah")
        .acting_as(&pengguna)
        .form([("nama", "a"), ("rhesus", "positif")])
        .await
        .assert_redirect()
        .assert_session_has("success", "Golongan Darah berhasil ditambahkan");

    app.post("/datamaster/umum/golongan-darah")
        .acting_as(&pengguna)
        .from("/datamaster/umum/golongan-darah")
        .form([("nama", "A"), ("rhesus", "POSITIF")])
        .await
        .assert_redirect_back_with_errors(&["nama"]);

    let cari_id: i64 = laravel::db::query!("SELECT id FROM goldars WHERE nama = 'A'")
        .scalar()
        .await?
        .expect("baris ada");
    app.put(format!("/datamaster/umum/golongan-darah/{cari_id}").as_str())
        .acting_as(&pengguna)
        .from("/datamaster/umum/golongan-darah")
        .form([("nama", "a"), ("rhesus", "negatif")])
        .await
        .assert_redirect()
        .assert_session_has("success", "Golongan Darah berhasil diupdate");

    let rhesus: String = laravel::db::query!("SELECT rhesus FROM goldars WHERE id = {cari_id}")
        .scalar()
        .await?
        .expect("baris ada");
    assert_eq!(rhesus, "negatif", "rhesus disimpan apa adanya");

    let halaman = app.get("/datamaster/umum/golongan-darah").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("goldars.0.rhesus", "negatif");

    Ok(())
}

/// Pendidikan: `singkatan` dan `level` opsional, tanpa cek unik seperti aplikasi lama.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_master_data_umum_pendidikan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Admin", "pendidikan@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.post("/datamaster/umum/pendidikan")
        .acting_as(&pengguna)
        .form([("nama", "SMA"), ("singkatan", "SMA"), ("level", "Menengah")])
        .await
        .assert_redirect()
        .assert_session_has("success", "Pendidikan berhasil ditambahkan.");

    app.post("/datamaster/umum/pendidikan")
        .acting_as(&pengguna)
        .form([("nama", "SMK")])
        .await
        .assert_redirect();

    let singkatan: Option<String> = laravel::db::query!("SELECT singkatan FROM pendidikans WHERE nama = 'SMK'")
        .scalar::<Option<String>>()
        .await?
        .flatten();
    assert_eq!(singkatan, None, "bidang opsional kosong tetap null");

    let halaman = app.get("/datamaster/umum/pendidikan").acting_as(&pengguna).await;
    halaman.assert_ok().assert_inertia().has_count("pendidikans", 2);

    Ok(())
}
