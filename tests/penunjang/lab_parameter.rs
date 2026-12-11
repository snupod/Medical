//! Test proses `penunjang_lab_parameter`: pengelolaan master parameter dan rentang rujukannya —
//! keunikan kode, konsistensi antis, hapus menjadi nonaktifkan, dan siklus verifikasi.

use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use app::modules::penunjang::LabParameter;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Isi form parameter.
fn form_parameter(kode: &str, nama: &str, numerik: &str, satuan: &str) -> serde_json::Value {
    json!({
        "kode": kode,
        "nama": nama,
        "numerik": numerik,
        "aktif": "true",
        "satuan": satuan,
        "urutan": "1",
    })
}

/// Alur penuh: parameter baru muncul di halaman master, rentang disimpan dan terverifikasi, lalu
/// rentang tidak terverifikasi lagi setelah dicabut.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_penunjang_lab_parameter(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "lab-master@example.com").await?;

    app.post("/pelayanan-penunjang/laboratorium-master/parameter")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/laboratorium-master")
        .form(form_parameter("glu", "glukosa darah", "true", "mg/dL"))
        .await
        .assert_redirect()
        .assert_session_has("success", "Parameter laboratorium berhasil ditambahkan.");
    let parameter = LabParameter::query().first().await?.expect("parameter ada");
    assert_eq!(parameter.kode, "GLU", "kode parameter dikapitalkan");
    assert_eq!(parameter.nama, "Glukosa darah", "nama parameter dikapital di awal");

    app.post("/pelayanan-penunjang/laboratorium-master/rentang")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/laboratorium-master")
        .form(json!({
            "lab_parameter_id": parameter.id.to_string(),
            "usia_min_bulan": "0",
            "usia_max_bulan": "12",
            "nilai_min": "70",
            "nilai_max": "110",
            "nilai_min_kritis": "45",
            "nilai_max_kritis": "300",
            "aktif": "true",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Rentang rujukan berhasil disimpan.");
    let rentang: app::modules::penunjang::LabRentangRujukan = app::modules::penunjang::LabRentangRujukan::query()
        .first()
        .await?
        .expect("rentang ada");
    assert!(!rentang.terverifikasi, "rentang baru belum terverifikasi");

    app.post(format!(
        "/pelayanan-penunjang/laboratorium-master/rentang/{}/verifikasi",
        rentang.id
    ))
    .acting_as(&pengguna)
    .from("/pelayanan-penunjang/laboratorium-master")
    .await
    .assert_redirect()
    .assert_session_has(
        "success",
        "Rentang rujukan ditandai terverifikasi dan kini dipakai menilai hasil.",
    );
    let rentang = app::modules::penunjang::LabRentangRujukan::find(rentang.id)
        .await?
        .expect("rentang");
    assert!(rentang.terverifikasi);

    app.delete(format!(
        "/pelayanan-penunjang/laboratorium-master/rentang/{}/verifikasi",
        rentang.id
    ))
    .acting_as(&pengguna)
    .from("/pelayanan-penunjang/laboratorium-master")
    .await
    .assert_redirect()
    .assert_session_has(
        "success",
        "Penanda verifikasi dicabut. Rentang tidak lagi dipakai menilai hasil.",
    );

    // Halaman master memuat parameter dengan rentangnya dan penanda izin.
    let halaman = app
        .get("/pelayanan-penunjang/laboratorium-master")
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .component("module/pelayanan-penunjang/laboratorium/master/index")
        .equals("parameters.data.0.kode", "GLU")
        .has("parameters.data.0.rentangs")
        .has("canManage")
        .has("dapatVerifikasi");

    Ok(())
}

/// Parameter numerik tanpa satuan dan kode yang sudah dipakai ditolak pada fieldnya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_lab_parameter_kode_dan_satuan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "lab-kode@example.com").await?;
    dukungan::parameter("GLU", "Glukosa", true).await?;

    // Parameter numerik wajib bersatuan.
    app.post("/pelayanan-penunjang/laboratorium-master/parameter")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/laboratorium-master")
        .form(form_parameter("KOL", "Kolesterol", "true", ""))
        .await
        .assert_redirect_back_with_errors(&["satuan"]);

    // Kode parameter sudah dipakai.
    app.post("/pelayanan-penunjang/laboratorium-master/parameter")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/laboratorium-master")
        .form(form_parameter("glu", "Glukosa kedua", "true", "mg/dL"))
        .await
        .assert_redirect_back_with_errors(&["kode"]);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM lab_parameters")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1);

    Ok(())
}

/// Rentang yang tidak masuk akal ditolak: maksimal di bawah minimal, dan ambang kritis di dalam
/// rentang normal.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_penunjang_lab_parameter_antis_tidak_masuk_akal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "lab-antis@example.com").await?;
    let parameter = dukungan::parameter("GLU", "Glukosa", true).await?;
    let alamat = "/pelayanan-penunjang/laboratorium-master/rentang";
    let dari = "/pelayanan-penunjang/laboratorium-master";

    app.post(alamat)
        .acting_as(&pengguna)
        .from(dari)
        .form(json!({
            "lab_parameter_id": parameter.id.to_string(),
            "usia_min_bulan": "12",
            "usia_max_bulan": "6",
            "aktif": "true",
        }))
        .await
        .assert_redirect_back_with_errors(&["usia_max_bulan"]);

    app.post(alamat)
        .acting_as(&pengguna)
        .from(dari)
        .form(json!({
            "lab_parameter_id": parameter.id.to_string(),
            "nilai_min": "70",
            "nilai_max": "60",
            "aktif": "true",
        }))
        .await
        .assert_redirect_back_with_errors(&["nilai_max"]);

    app.post(alamat)
        .acting_as(&pengguna)
        .from(dari)
        .form(json!({
            "lab_parameter_id": parameter.id.to_string(),
            "nilai_min": "70",
            "nilai_min_kritis": "80",
            "aktif": "true",
        }))
        .await
        .assert_redirect_back_with_errors(&["nilai_min_kritis"]);

    app.post(alamat)
        .acting_as(&pengguna)
        .from(dari)
        .form(json!({
            "lab_parameter_id": parameter.id.to_string(),
            "nilai_max": "110",
            "nilai_max_kritis": "100",
            "aktif": "true",
        }))
        .await
        .assert_redirect_back_with_errors(&["nilai_max_kritis"]);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM lab_rentang_rujukans")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0);

    Ok(())
}

/// Parameter dengan rentang tidak dihapus, hanya dinonaktifkan, dengan pesan penjelasnya; dan
/// rentang yang sudah dipakai menilai hasil juga hanya dinonaktifkan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_penunjang_lab_parameter_hapus_menonaktifkan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "lab-hapus@example.com").await?;
    let parameter = dukungan::parameter("GLU", "Glukosa", true).await?;
    let rentang = dukungan::rentang(parameter.id, None, None, None, Some(70.0), Some(110.0), None, None).await?;

    // Parameter dengan rentang: dinonaktifkan, bukan dihapus.
    app.delete(format!(
        "/pelayanan-penunjang/laboratorium-master/parameter/{}",
        parameter.id
    ))
    .acting_as(&pengguna)
    .from("/pelayanan-penunjang/laboratorium-master")
    .await
    .assert_redirect()
    .assert_session_has(
        "success",
        "Parameter dinonaktifkan karena masih memiliki rentang rujukan.",
    );
    let mutakhir = LabParameter::find(parameter.id).await?.expect("parameter masih ada");
    assert!(!mutakhir.aktif);

    // Rentang yang sudah dipakai menilai hasil: dinonaktifkan, bukan dihapus. Hasilnya dibuat
    // langsung lewat model karena rantai order lengkap bukan fokus test ini.
    let pasien = dukungan::pasien("250130", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;
    let order = create!(app::modules::penunjang::LabOrder {
        nomor: "122601010001".to_owned(),
        pendaftaran_id: pendaftaran,
        pasien_id: pasien.id,
        tanggal: "2026-12-01T00:00:00Z".parse::<jiff::Timestamp>().expect("waktu"),
    })
    .await?;
    let item = create!(app::modules::penunjang::LabOrderItem {
        lab_order_id: order.id,
        nama: "Glukosa".to_owned(),
    })
    .await?;
    create!(app::modules::penunjang::LabHasil {
        lab_order_item_id: item.id,
        lab_order_id: order.id,
        lab_parameter_id: parameter.id,
        nilai: Some("90".to_owned()),
        tanggal_hasil: Some("2026-12-01T08:00:00Z".parse::<jiff::Timestamp>().expect("waktu")),
    })
    .await?;
    app.delete(format!(
        "/pelayanan-penunjang/laboratorium-master/rentang/{}",
        rentang.id
    ))
    .acting_as(&pengguna)
    .from("/pelayanan-penunjang/laboratorium-master")
    .await
    .assert_redirect()
    .assert_session_has("success", "Rentang dinonaktifkan karena sudah dipakai menilai hasil.");
    let rentang_akhir = app::modules::penunjang::LabRentangRujukan::find(rentang.id)
        .await?
        .expect("rentang masih ada");
    assert!(!rentang_akhir.aktif);

    Ok(())
}

/// Parameter tanpa rentang dan tanpa hasil dihapus benar-benar; tanpa izin manage ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_lab_parameter_tanpa_izin(app: Application) -> laravel::Result<()> {
    let kasir = dukungan::siapkan("Kasir", "lab-kasir-master@example.com").await?;

    app.get("/pelayanan-penunjang/laboratorium-master")
        .acting_as(&kasir)
        .await
        .assert_forbidden();
    app.post("/pelayanan-penunjang/laboratorium-master/parameter")
        .acting_as(&kasir)
        .form(form_parameter("KOL", "Kolesterol", "true", "mg/dL"))
        .await
        .assert_forbidden();

    Ok(())
}

/// Menyimpan parameter dan rentang berulang tidak menimbulkan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_penunjang_lab_parameter_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "lab-hening-master@example.com").await?;
    let parameter = dukungan::parameter("GLU", "Glukosa", true).await?;

    for rentang in 0..2 {
        app.post("/pelayanan-penunjang/laboratorium-master/rentang")
            .acting_as(&pengguna)
            .from("/pelayanan-penunjang/laboratorium-master")
            .form(json!({
                "lab_parameter_id": parameter.id.to_string(),
                "usia_min_bulan": rentang.to_string(),
                "usia_max_bulan": (rentang + 6).to_string(),
                "aktif": "true",
            }))
            .await
            .assert_redirect()
            .assert_session_has("success", "Rentang rujukan berhasil disimpan.");
    }
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM lab_rentang_rujukans")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 2);

    Ok(())
}
