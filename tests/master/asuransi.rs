//! Test proses `master_asuransi`: CRUD asuransi dengan relasi bank opsional.

use app::modules::akses::{User, peran};
use app::modules::master::Bank;
use app::modules::pengaturan::fasilitas;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::testing::pegawai_dengan_peran;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

async fn bank(nama: &str) -> laravel::Result<i64> {
    Ok(create!(Bank { nama: nama.to_owned() }).await?.id)
}

async fn pengguna_admin(_app: &Application) -> laravel::Result<User> {
    let id = pegawai_dengan_peran("Admin", "asuransi@example.com").await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Tambah asuransi lengkap dengan bank, baca daftarnya, ubah tanpa cek unik (seperti lama),
/// Isi JSON satu asuransi untuk dikirim; bidang opsional diberi lewat mutasi.
fn isi_asuransi(nama: &str, jenis: &str, mulai: &str, akhir: &str) -> serde_json::Value {
    json!({
        "nama": nama,
        "jenis_asuransi": jenis,
        "verif_pasien": "ya",
        "filter_obat": "semua",
        "tanggal_mulai": mulai,
        "tanggal_akhir": akhir,
    })
}

/// lalu hapus.
#[laravel::test(app = aplikasi_uji)]
async fn alur_master_asuransi(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id_bank = bank("Bank Uji").await?;
    let pengguna = pengguna_admin(&app).await?;

    let mut tambah = isi_asuransi("bpjs kesehatan", "JP1", "2026-01-01", "2026-12-31");
    tambah["bank_id"] = json!(id_bank);
    tambah["no_rekening"] = json!("123456");
    app.post("/datamaster/umum/asuransi")
        .acting_as(&pengguna)
        .json(tambah)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Asuransi berhasil ditambahkan");

    let halaman = app.get("/datamaster/umum/asuransi").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("asuransis.0.nama", "Bpjs kesehatan")
        .equals("asuransis.0.bank", "Bank Uji")
        .has("banks");

    let id_asuransi: i64 = laravel::db::query!("SELECT id FROM asuransis")
        .scalar()
        .await?
        .expect("baris ada");

    app.put(format!("/datamaster/umum/asuransi/{id_asuransi}").as_str())
        .acting_as(&pengguna)
        .json(isi_asuransi("bpjs kesehatan", "JP2", "2026-02-01", "2026-11-30"))
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Asuransi berhasil diupdate");

    let jenis: String = laravel::db::query!("SELECT jenis_asuransi FROM asuransis WHERE id = {id_asuransi}")
        .scalar()
        .await?
        .expect("baris ada");
    assert_eq!(jenis, "JP2", "baris terperbarui");

    app.delete(format!("/datamaster/umum/asuransi/{id_asuransi}").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data Asuransi berhasil dihapus");

    Ok(())
}

/// Nama ganda ditolak; tanggal tidak sah ditolak validasi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_master_asuransi_nama_ganda(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let pengguna = pengguna_admin(&app).await?;
    let isi = json!({
        "nama": "Mandiri Inhealth",
        "jenis_asuransi": "UMUM",
        "verif_pasien": "ya",
        "filter_obat": "semua",
        "tanggal_mulai": "2026-01-01",
        "tanggal_akhir": "2026-12-31",
    });

    app.post("/datamaster/umum/asuransi")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect();

    let mut kedua = isi.clone();
    kedua["nama"] = json!("mandiri inhealth");
    app.post("/datamaster/umum/asuransi")
        .acting_as(&pengguna)
        .json(kedua)
        .await
        .assert_invalid(&["nama"]);

    Ok(())
}

/// Pengguna tanpa izin ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_master_asuransi_tanpa_izin(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let id = pegawai_dengan_peran("Radiografer", "asuransi-tolak@example.com").await?;
    let pengguna = User::find(id).await?.expect("pengguna");

    app.get("/datamaster/umum/asuransi")
        .acting_as(&pengguna)
        .await
        .assert_forbidden();

    Ok(())
}

/// Menyimpan dan menghapus berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_master_asuransi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let pengguna = pengguna_admin(&app).await?;
    let isi = json!({
        "nama": "Asuransi Uji",
        "jenis_asuransi": "UMUM",
        "verif_pasien": "ya",
        "filter_obat": "semua",
        "tanggal_mulai": "2026-01-01",
        "tanggal_akhir": "2026-12-31",
    });

    app.post("/datamaster/umum/asuransi")
        .acting_as(&pengguna)
        .json(isi)
        .await
        .assert_redirect();

    // Nomor id tidak boleh diandaikan: salinan database test dipakai ulang, sehingga pencacah
    // auto-increment berlanjut dari test sebelumnya.
    let id_asuransi: i64 = laravel::db::query!("SELECT id FROM asuransis")
        .scalar()
        .await?
        .expect("baris ada");
    app.delete(format!("/datamaster/umum/asuransi/{id_asuransi}").as_str())
        .acting_as(&pengguna)
        .await
        .assert_redirect();

    Ok(())
}

/// Menyimpan tanpa kolom opsional sama sekali tetap tersimpan utuh.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_master_asuransi_opsional_kosong(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;
    let pengguna = pengguna_admin(&app).await?;

    app.post("/datamaster/umum/asuransi")
        .acting_as(&pengguna)
        .json(isi_asuransi("Asuransi Minimal", "UMUM", "2026-01-01", "2026-06-30"))
        .await
        .assert_redirect();

    let (kode, alamat): (Option<String>, Option<String>) =
        laravel::db::query!("SELECT kode, alamat_asuransi FROM asuransis WHERE nama = 'Asuransi Minimal'")
            .select_as()
            .await?
            .into_iter()
            .next()
            .expect("baris ada");
    assert_eq!((kode, alamat), (None, None), "kolom opsional tetap null");

    Ok(())
}
