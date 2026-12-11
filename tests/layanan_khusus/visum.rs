//! Test proses `layanan_khusus_visum`: surat visum forensik dan finalisasi.

use app::modules::layanan_khusus::VisumForensik;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Nomor surat otomatis VRM/YYYY/MM/NNN bila kosong, urut per bulan berjalan.
#[laravel::test(app = aplikasi_uji)]
async fn alur_layanan_khusus_visum(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-visum@example.com").await?;
    app.post("/forensik")
        .acting_as(&pengguna)
        .from("/forensik")
        .form(json!({ "nama": "Korban", "tanggal": "2026-12-09", "jenis": "hidup" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Visum berhasil dibuat.");
    let visum = VisumForensik::query().first().await?.expect("visum ada");
    assert_eq!(visum.no_surat, "VRM/2026/12/001");

    app.get("/forensik")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    Ok(())
}

/// Finalisasi mengunci visum; nomor berikutnya berlanjut.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_layanan_khusus_visum_final(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-visum-final@example.com").await?;
    app.post("/forensik")
        .acting_as(&pengguna)
        .from("/forensik")
        .form(json!({ "nama": "Korban Pertama", "tanggal": "2026-12-09", "jenis": "mati" }))
        .await
        .assert_redirect();
    let id = VisumForensik::query().first().await?.expect("visum ada").id;
    app.post(format!("/forensik/{id}/final"))
        .acting_as(&pengguna)
        .from("/forensik")
        .await
        .assert_redirect()
        .assert_session_has("success", "Visum difinalkan dan terkunci.");
    app.post(format!("/forensik/{id}/final"))
        .acting_as(&pengguna)
        .from("/forensik")
        .await
        .assert_redirect()
        .assert_session_has("error", "Hanya visum draf yang dapat difinalkan.");

    app.post("/forensik")
        .acting_as(&pengguna)
        .from("/forensik")
        .form(json!({ "nama": "Korban Kedua", "tanggal": "2026-12-09", "jenis": "hidup" }))
        .await
        .assert_redirect();
    let nomor: Vec<String> = VisumForensik::query()
        .order_by(VisumForensik::id)
        .get()
        .await?
        .into_iter()
        .map(|v| v.no_surat)
        .collect();
    assert_eq!(nomor, vec!["VRM/2026/12/001", "VRM/2026/12/002"]);
    Ok(())
}

/// Nomor surat ganda ditolak; jenis di luar hidup/mati ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_visum_no_surat_ganda(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-visum-ganda@example.com").await?;
    app.post("/forensik")
        .acting_as(&pengguna)
        .from("/forensik")
        .form(json!({ "nama": "Korban", "tanggal": "2026-12-09", "jenis": "hidup", "no_surat": "VISUM-01" }))
        .await
        .assert_redirect();
    app.post("/forensik")
        .acting_as(&pengguna)
        .from("/forensik")
        .form(json!({ "nama": "Korban Lain", "tanggal": "2026-12-09", "jenis": "hidup", "no_surat": "VISUM-01" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "forensik: nomor surat ganda.");
    app.post("/forensik")
        .acting_as(&pengguna)
        .from("/forensik")
        .form(json!({ "nama": "Korban Salah", "tanggal": "2026-12-09", "jenis": "hantu" }))
        .await
        .assert_redirect_back_with_errors(&["jenis"]);
    assert_eq!(VisumForensik::query().count().await?, 1);
    Ok(())
}

/// Tanpa izin `forensik.create` ditolak 403; visum draf tanpa final tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_layanan_khusus_visum_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("lk-visum-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "lk-visum-perawat@example.com").await?;
    app.post("/forensik")
        .acting_as(&perawat)
        .form(json!({ "nama": "Tanpa Izin", "tanggal": "2026-12-09", "jenis": "hidup" }))
        .await
        .assert_forbidden();

    let pengguna = siapkan("lk-visum-hening@example.com").await?;
    app.post("/forensik")
        .acting_as(&pengguna)
        .from("/forensik")
        .form(json!({ "nama": "Visum Hening", "tanggal": "2026-12-09", "jenis": "hidup" }))
        .await
        .assert_redirect();
    assert_eq!(VisumForensik::query().first().await?.expect("visum ada").status, "draf");
    Ok(())
}
