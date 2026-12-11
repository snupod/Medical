//! Test proses `penunjang_gizi_timbang`: penimbangan balita posyandu dengan status gizi dihitung
//! server terhadap acuan median, dan pengelolaan acuan per bulan usia.

use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::modules::penunjang::{GiziAcuan, GiziPenimbangan};

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Isi form penimbangan.
fn form_timbang(pasien_id: i64, umur: &str, jk: &str, bb: &str) -> serde_json::Value {
    json!({
        "pasien_id": pasien_id.to_string(),
        "tanggal": dukungan::TANGGAL,
        "umur_bulan": umur,
        "jk": jk,
        "bb": bb,
    })
}

/// Alur penuh: halaman memuat daftar, acuan, dan petugas; penimbangan tersimpan dengan status
/// gizi hasil hitungan server terhadap acuan median.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_penunjang_gizi_timbang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Perawat", "gizi-timbang@example.com").await?;
    let pasien = dukungan::pasien("250180", "Adik Budi", "2025-01-17", Some("L")).await?;
    // Acuan bulan 23: median BB 10 kg → berat 9 kg (rasio 0,9) normal.
    create!(GiziAcuan {
        bulan: 23,
        bb_median_l: 10.0,
        bb_median_p: 9.5,
        tb_median_l: 85.0,
        tb_median_p: 84.0,
    })
    .await?;

    let halaman = app.get("/prog/gizi").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .component("module/prog/gizi/index")
        .equals("acuans.0.bulan", 23)
        .has("daftar")
        .has("petugas");

    app.post("/prog/gizi")
        .acting_as(&pengguna)
        .from("/prog/gizi")
        .form(form_timbang(pasien.id, "23", "L", "9"))
        .await
        .assert_redirect()
        .assert_session_has("success", "Penimbangan balita berhasil dicatat.");

    let timbang = GiziPenimbangan::query().first().await?.expect("penimbangan ada");
    assert_eq!(timbang.pasien_id, Some(pasien.id));
    assert_eq!(timbang.nama_pasien.as_deref(), Some("Adik Budi"));
    assert_eq!(timbang.no_rm.as_deref(), Some("250180"));
    assert_eq!(timbang.status_bb_u.as_deref(), Some("normal"));
    assert_eq!(
        timbang.status_tb_u, None,
        "tanpa tinggi badan, TB/U dan BB/TB tidak dinilai"
    );
    assert_eq!(timbang.status_bb_tb.as_deref(), Some("normal"));

    Ok(())
}

/// Status gizi mengikuti rasio terhadap median: 0,85 kurang, di bawah 0,8 buruk, dan dengan
/// tinggi badan rasio terendah yang menentukan BB/TB.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_penunjang_gizi_timbang_kategori(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Perawat", "gizi-kategori@example.com").await?;
    let pasien = dukungan::pasien("250181", "Adik Sari", "2025-06-17", Some("P")).await?;
    create!(GiziAcuan {
        bulan: 18,
        bb_median_l: 10.0,
        bb_median_p: 9.0,
        tb_median_l: 80.0,
        tb_median_p: 78.0,
    })
    .await?;

    // 7,65 / 9 = 0,85 → kurang; dengan TB 70,2 / 78 = 0,9 → BB/TB ikut kategori terendah.
    app.post("/prog/gizi")
        .acting_as(&pengguna)
        .from("/prog/gizi")
        .form(json!({
            "pasien_id": pasien.id.to_string(),
            "tanggal": dukungan::TANGGAL,
            "umur_bulan": "18",
            "jk": "P",
            "bb": "7.65",
            "tb": "70.2",
        }))
        .await
        .assert_redirect();

    let timbang = GiziPenimbangan::query().first().await?.expect("penimbangan ada");
    assert_eq!(timbang.status_bb_u.as_deref(), Some("kurang"));
    assert_eq!(timbang.status_tb_u.as_deref(), Some("normal"));
    assert_eq!(
        timbang.status_bb_tb.as_deref(),
        Some("kurang"),
        "rasio terendah yang menentukan"
    );

    // Berat jauh di bawah acuan: buruk.
    app.post("/prog/gizi")
        .acting_as(&pengguna)
        .from("/prog/gizi")
        .form(form_timbang(pasien.id, "18", "P", "6"))
        .await
        .assert_redirect();
    let kedua: GiziPenimbangan = GiziPenimbangan::query()
        .order_by(GiziPenimbangan::id.desc())
        .first()
        .await?
        .expect("penimbangan kedua");
    assert_eq!(kedua.status_bb_u.as_deref(), Some("buruk"));

    Ok(())
}

/// Berat badan nol atau negatif, umur di luar 0–60, dan jenis kelamin tak dikenal ditolak pada
/// fieldnya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_gizi_timbang_masukan_tidak_sah(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Perawat", "gizi-salah-timbang@example.com").await?;
    let pasien = dukungan::pasien("250182", "Adik Budi", "2025-01-17", Some("L")).await?;

    app.post("/prog/gizi")
        .acting_as(&pengguna)
        .from("/prog/gizi")
        .form(form_timbang(pasien.id, "23", "L", "0"))
        .await
        .assert_redirect_back_with_errors(&["bb"]);

    app.post("/prog/gizi")
        .acting_as(&pengguna)
        .from("/prog/gizi")
        .form(form_timbang(pasien.id, "61", "L", "9"))
        .await
        .assert_redirect_back_with_errors(&["umur_bulan"]);

    app.post("/prog/gizi")
        .acting_as(&pengguna)
        .from("/prog/gizi")
        .form(form_timbang(pasien.id, "23", "X", "9"))
        .await
        .assert_redirect_back_with_errors(&["jk"]);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM gizi_penimbangans")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0);

    Ok(())
}

/// Tanpa acuan sama sekali, penimbangan ditolak dengan pesan yang sama seperti lama; dan akun
/// tanpa izin `gizi.timbang` ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_gizi_timbang_tanpa_acuan_dan_izin(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Perawat", "gizi-acuan-kosong@example.com").await?;
    let pasien = dukungan::pasien("250183", "Adik Budi", "2025-01-17", Some("L")).await?;

    app.post("/prog/gizi")
        .acting_as(&pengguna)
        .from("/prog/gizi")
        .form(form_timbang(pasien.id, "23", "L", "9"))
        .await
        .assert_redirect()
        .assert_session_where::<String>("error", |pesan| {
            pesan.contains("Acuan gizi belum tersedia untuk umur tersebut.")
        });

    let kasir = dukungan::siapkan("Kasir", "gizi-kasir-timbang@example.com").await?;
    app.get("/prog/gizi").acting_as(&kasir).await.assert_forbidden();
    app.post("/prog/gizi")
        .acting_as(&kasir)
        .form(form_timbang(pasien.id, "23", "L", "9"))
        .await
        .assert_forbidden();

    Ok(())
}

/// Menyimpan acuan mengubah baris bulan yang sama dan tidak menimbulkan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_penunjang_gizi_timbang_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Perawat", "gizi-hening-timbang@example.com").await?;
    let isi = json!({
        "bulan": "23",
        "bb_median_l": "10.0",
        "bb_median_p": "9.5",
        "tb_median_l": "85.0",
        "tb_median_p": "84.0",
    });

    for _ in 0..2 {
        app.post("/prog/gizi/acuan")
            .acting_as(&pengguna)
            .from("/prog/gizi")
            .form(isi.clone())
            .await
            .assert_redirect()
            .assert_session_has("success", "Acuan gizi berhasil disimpan.");
    }
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM gizi_acuans")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1, "acuan bulan yang sama diperbarui, bukan diduplikasi");

    Ok(())
}
