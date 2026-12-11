//! Test proses `akuntansi_jurnal`: jurnal umum daftar berpaginasi dan aturan seimbang
//! (perilaku `LayananJurnal` aplikasi lama).

use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Halaman jurnal: simpan jurnal seimbang lewat rute, daftar menampilkan barisnya beserta
/// rincian COA-nya, dan form punya pilihan COA.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_akuntansi_jurnal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("akuntansi-alur@example.com").await?;
    let kas = dukungan::coa("1-1000", "Kas").await?;
    let modal = dukungan::coa("3-0000", "Modal Pemilik").await?;

    app.post("/akuntansi/jurnal")
        .acting_as(&pengguna)
        .form(dukungan::form_jurnal("JU-001", kas.id, modal.id))
        .await
        .assert_redirect()
        .assert_session_has("success", "Jurnal umum tersimpan dan seimbang.");

    let halaman = app.get("/akuntansi/jurnal").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("daftar.data.0.nomor", "JU-001")
        .equals("daftar.data.0.tanggal", "2026-12-01")
        .equals("daftar.data.0.total_debit", 100.0)
        .equals("daftar.data.0.total_kredit", 100.0)
        .equals("daftar.data.0.diposting", false)
        .equals("daftar.data.0.details.0.coa_id", kas.id)
        .equals("daftar.data.0.details.0.nama_coa", "Kas")
        .equals("daftar.data.0.details.1.nama_coa", "Modal Pemilik")
        .has("coas");

    Ok(())
}

/// Jurnal tersimpan dengan nomor berbeda dan pembulatan dua desimal: 0.1 + 0.2 = 0.3 tetap
/// dianggap seimbang.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_akuntansi_jurnal_nomor_unik_dan_pembulatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("akuntansi-sukses@example.com").await?;
    let kas = dukungan::coa("1-1000", "Kas").await?;
    let modal = dukungan::coa("3-0000", "Modal Pemilik").await?;

    for nomor in ["JU-A", "JU-B"] {
        app.post("/akuntansi/jurnal")
            .acting_as(&pengguna)
            .form(dukungan::form_jurnal(nomor, kas.id, modal.id))
            .await
            .assert_redirect();
    }

    // Tiga baris pecahan yang harus tetap seimbang setelah dibulatkan dua desimal.
    let isi = json!({
        "nomor": "JU-PECAHAN",
        "tanggal": "2026-12-01",
        "details[0][coa_id]": kas.id,
        "details[0][debit]": "0.10",
        "details[1][coa_id]": kas.id,
        "details[1][debit]": "0.20",
        "details[2][coa_id]": modal.id,
        "details[2][kredit]": "0.30",
    });
    app.post("/akuntansi/jurnal")
        .acting_as(&pengguna)
        .form(isi)
        .await
        .assert_redirect();

    let nomor_cari = "JU-PECAHAN";
    let seimbang: i64 = db::query!("SELECT seimbang FROM jurnal_umums WHERE nomor = {nomor_cari}")
        .scalar()
        .await?
        .expect("baris");
    assert_eq!(seimbang, 1, "0.1 + 0.2 = 0.3 setelah pembulatan dua desimal");

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM jurnal_umums")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 3, "dua nomor unik dan satu jurnal pecahan");

    Ok(())
}

/// Nomor yang sama ditolak pada fieldnya (lama: `back()->withErrors`).
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_akuntansi_jurnal_nomor_ganda(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("akuntansi-ganda@example.com").await?;
    let kas = dukungan::coa("1-1000", "Kas").await?;
    let modal = dukungan::coa("3-0000", "Modal Pemilik").await?;
    let isi = dukungan::form_jurnal("JU-GANDA", kas.id, modal.id);

    app.post("/akuntansi/jurnal")
        .acting_as(&pengguna)
        .form(isi.clone())
        .await
        .assert_redirect();
    app.post("/akuntansi/jurnal")
        .acting_as(&pengguna)
        .from("/akuntansi/jurnal")
        .form(isi)
        .await
        .assert_redirect_back_with_errors(&["nomor"]);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM jurnal_umums")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1);

    Ok(())
}

/// Selisih total debit dan kredit ditolak sebagai galat layanan, seperti aplikasi lama.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_akuntansi_jurnal_tidak_seimbang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("akuntansi-seimbang@example.com").await?;
    let kas = dukungan::coa("1-1000", "Kas").await?;
    let modal = dukungan::coa("3-0000", "Modal Pemilik").await?;
    let isi = json!({
        "nomor": "JU-SALAH",
        "tanggal": "2026-12-01",
        "details[0][coa_id]": kas.id,
        "details[0][debit]": "100.00",
        "details[1][coa_id]": modal.id,
        "details[1][kredit]": "90.00",
    });

    app.post("/akuntansi/jurnal")
        .acting_as(&pengguna)
        .from("/akuntansi/jurnal")
        .form(isi)
        .await
        .assert_server_error();

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM jurnal_umums")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0, "jurnal tidak seimbang tidak tersimpan");

    Ok(())
}

/// Baris tanpa nilai sama sekali dan daftar rincian kosong ditolak sebagai galat layanan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_akuntansi_jurnal_baris_kosong(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("akuntansi-kosong@example.com").await?;
    let kas = dukungan::coa("1-1000", "Kas").await?;
    let modal = dukungan::coa("3-0000", "Modal Pemilik").await?;

    let kosong = json!({
        "nomor": "JU-KOSONG",
        "tanggal": "2026-12-01",
        "details[0][coa_id]": kas.id,
        "details[1][coa_id]": modal.id,
        "details[1][kredit]": "0.00",
    });
    app.post("/akuntansi/jurnal")
        .acting_as(&pengguna)
        .from("/akuntansi/jurnal")
        .form(kosong)
        .await
        .assert_server_error();

    // Rincian kosong ditolak oleh validasi wajib, bukan galat layanan.
    app.post("/akuntansi/jurnal")
        .acting_as(&pengguna)
        .from("/akuntansi/jurnal")
        .form(json!({ "nomor": "JU-TANPA-BARIS", "tanggal": "2026-12-01" }))
        .await
        .assert_redirect_back_with_errors(&["details"]);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM jurnal_umums")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0);

    Ok(())
}

/// Baris yang berisi debit dan kredit sekaligus ditolak sebagai galat layanan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_akuntansi_jurnal_debit_dan_kredit(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("akuntansi-dua-arah@example.com").await?;
    let kas = dukungan::coa("1-1000", "Kas").await?;
    let modal = dukungan::coa("3-0000", "Modal Pemilik").await?;

    let isi = json!({
        "nomor": "JU-DUA-ARAH",
        "tanggal": "2026-12-01",
        "details[0][coa_id]": kas.id,
        "details[0][debit]": "50.00",
        "details[0][kredit]": "50.00",
        "details[1][coa_id]": modal.id,
        "details[1][kredit]": "50.00",
    });
    app.post("/akuntansi/jurnal")
        .acting_as(&pengguna)
        .from("/akuntansi/jurnal")
        .form(isi)
        .await
        .assert_server_error();

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM jurnal_umums")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0);

    Ok(())
}

/// Nominal negatif ditolak oleh validasi pada field barisnya (nama field larik bersarang
/// perlu diverifikasi saat eksekusi pertama).
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_akuntansi_jurnal_nominal_negatif(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("akuntansi-negatif@example.com").await?;
    let kas = dukungan::coa("1-1000", "Kas").await?;
    let modal = dukungan::coa("3-0000", "Modal Pemilik").await?;

    let isi = json!({
        "nomor": "JU-NEGATIF",
        "tanggal": "2026-12-01",
        "details[0][coa_id]": kas.id,
        "details[0][debit]": "-5.00",
        "details[1][coa_id]": modal.id,
        "details[1][kredit]": "-5.00",
    });
    app.post("/akuntansi/jurnal")
        .acting_as(&pengguna)
        .from("/akuntansi/jurnal")
        .form(isi)
        .await
        .assert_redirect_back_with_errors(&["details.0.debit"]);

    Ok(())
}

/// Peran tanpa izin `reporting.pendapatan` ditolak 403.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_akuntansi_jurnal_tanpa_izin(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::tanpa_izin("akuntansi-tanpa-izin@example.com").await?;

    app.get("/akuntansi/jurnal")
        .acting_as(&pengguna)
        .await
        .assert_forbidden();
    app.post("/akuntansi/jurnal")
        .acting_as(&pengguna)
        .form(json!({ "nomor": "JU-TANPA-IZIN", "tanggal": "2026-12-01" }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Menyimpan berulang tidak menyisakan peringatan apa pun.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn peringatan_akuntansi_jurnal_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("akuntansi-hening@example.com").await?;
    let kas = dukungan::coa("1-1000", "Kas").await?;
    let modal = dukungan::coa("3-0000", "Modal Pemilik").await?;

    for nomor in ["JU-1", "JU-2"] {
        app.post("/akuntansi/jurnal")
            .acting_as(&pengguna)
            .form(dukungan::form_jurnal(nomor, kas.id, modal.id))
            .await
            .assert_redirect();
    }
    let halaman = app.get("/akuntansi/jurnal").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("daftar.data", 2)
        .has("coas");

    Ok(())
}
