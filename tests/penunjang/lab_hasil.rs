//! Test proses `penunjang_lab_hasil`: menyimpan hasil per parameter dengan bendera dihitung
//! server terhadap rentang rujukan terverifikasi, dan finalisasi yang memajukan status item.

use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

use app::modules::penunjang::{LabHasil, LabOrder, LabOrderItem};

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Membuat order yang sudah dikirim (status `dikirim`) lewat rute; itemnya meminta `diminta`
/// parameter sehingga finalisasi seluruh diminta dapat menutup itemnya.
async fn order_dikirim(
    app: &Application,
    email: &str,
    diminta: &[i64],
) -> laravel::Result<(LabOrder, LabOrderItem, app::modules::akses::User)> {
    let pengguna = dukungan::siapkan("Lab", email).await?;
    let pasien = dukungan::pasien("250120", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;
    app.post("/pelayanan-penunjang/laboratorium")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/laboratorium/create")
        .json(dukungan::form_lab_order(pendaftaran, "Glukosa Darah", diminta))
        .await
        .assert_redirect();
    let order = dukungan::order_lab_tunggal().await?;
    let item = dukungan::item_pertama(order.id).await?;
    app.put(format!("/pelayanan-penunjang/laboratorium/{}/status", order.id))
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
        .form([("status", "dikirim")])
        .await
        .assert_redirect();

    Ok((order, item, pengguna))
}

/// Simpan hasil `nilai` untuk `parameter` lewat rute.
async fn simpan(
    app: &Application,
    pengguna: &app::modules::akses::User,
    order: &LabOrder,
    item: &LabOrderItem,
    parameter: i64,
    nilai: &str,
) -> laravel::Result<()> {
    app.post(format!(
        "/pelayanan-penunjang/laboratorium/{}/item/{}/hasil",
        order.id, item.id
    ))
    .acting_as(pengguna)
    .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
    .form(json!({ "lab_parameter_id": parameter.to_string(), "nilai": nilai }))
    .await
    .assert_redirect();

    Ok(())
}

/// Alur penuh: hasil rendah diberi bendera server, item maju dari menunggu ke diambil, lalu
/// finalisasi menutup item dan hasilnya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_penunjang_lab_hasil(app: Application) -> laravel::Result<()> {
    let parameter = dukungan::parameter("GLU", "Glukosa", true).await?;
    // Rentang terverifikasi 70–110 mg/dL, kritis di bawah 45 dan di atas 300; pasien 438 bulan.
    dukungan::rentang(
        parameter.id,
        None,
        None,
        None,
        Some(70.0),
        Some(110.0),
        Some(45.0),
        Some(300.0),
    )
    .await?;
    let (order, item, pengguna) = order_dikirim(&app, "lab-hasil@example.com", &[parameter.id]).await?;

    simpan(&app, &pengguna, &order, &item, parameter.id, "60").await?;
    let hasil = LabHasil::query().first().await?.expect("hasil ada");
    assert_eq!(hasil.bendera, "rendah");
    assert_eq!(hasil.nilai_numerik.and_then(|v| v.to_f64()), Some(60.0));
    let mutitem = LabOrderItem::find(item.id).await?.expect("item");
    assert_eq!(
        mutitem.status, "diambil",
        "item tidak lagi menunggu setelah hasil disimpan"
    );

    app.post(format!(
        "/pelayanan-penunjang/laboratorium/{}/hasil/{}/final",
        order.id, hasil.id
    ))
    .acting_as(&pengguna)
    .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
    .await
    .assert_redirect()
    .assert_session_has("success", "Hasil laboratorium difinalkan.");

    let mutakhir = LabHasil::find(hasil.id).await?.expect("hasil");
    assert_eq!(mutakhir.status, "sudah_final");
    let mutitem = LabOrderItem::find(item.id).await?.expect("item");
    assert_eq!(mutitem.status, "selesai", "seluruh parameter sudah final, item selesai");

    Ok(())
}

/// Bendera kritis diutamakan daripada rentang normal; nilai nonnumerik dibiarkan normal.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_penunjang_lab_hasil_bendera_kritis_dan_teks(app: Application) -> laravel::Result<()> {
    let parameter = dukungan::parameter("GLU", "Glukosa", true).await?;
    dukungan::rentang(
        parameter.id,
        None,
        None,
        None,
        Some(70.0),
        Some(110.0),
        Some(45.0),
        Some(300.0),
    )
    .await?;
    let (order, item, pengguna) = order_dikirim(&app, "lab-kritis@example.com", &[parameter.id]).await?;
    let teks = dukungan::parameter("HBS", "Hepatitis B", false).await?;

    simpan(&app, &pengguna, &order, &item, parameter.id, "350").await?;
    let hasil = LabHasil::query().first().await?.expect("hasil ada");
    assert_eq!(hasil.bendera, "kritis_tinggi");

    simpan(&app, &pengguna, &order, &item, teks.id, "Negatif").await?;
    let teks_hasil: LabHasil = LabHasil::query()
        .filter(LabHasil::lab_parameter_id.eq(teks.id))
        .first()
        .await?
        .expect("hasil teks");
    assert_eq!(teks_hasil.bendera, "normal");
    assert_eq!(teks_hasil.nilai_numerik, None, "teks nonnumerik tidak dijadikan angka");

    // Koma dinormalkan menjadi titik.
    simpan(&app, &pengguna, &order, &item, parameter.id, "7,5").await?;
    let mutakhir = LabHasil::query()
        .filter(LabHasil::lab_parameter_id.eq(parameter.id))
        .first()
        .await?
        .expect("hasil");
    assert_eq!(mutakhir.nilai_numerik.and_then(|v| v.to_f64()), Some(7.5));

    Ok(())
}

/// Hasil tidak boleh masuk sebelum order dikirim, dan hasil final tidak boleh ditimpa.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_lab_hasil_belum_siap_dan_final(app: Application) -> laravel::Result<()> {
    let (order, item, pengguna) = order_dikirim(&app, "lab-gate@example.com", &[]).await?;
    // Pembantu sudah mengirim ordernya; kembalikan ke draf untuk skenario belum siap.
    db::query!("UPDATE lab_orders SET status = 'draft' WHERE id = {order.id}")
        .update()
        .await?;
    let parameter = dukungan::parameter("GLU", "Glukosa", true).await?;
    dukungan::rentang(parameter.id, None, None, None, Some(70.0), Some(110.0), None, None).await?;
    let jalur = format!("/pelayanan-penunjang/laboratorium/{}/item/{}/hasil", order.id, item.id);

    // Order masih draf: hasil ditolak dengan flash error.
    app.post(jalur.clone())
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
        .form(json!({ "lab_parameter_id": parameter.id.to_string(), "nilai": "90" }))
        .await
        .assert_redirect()
        .assert_session_where::<String>("error", |pesan| pesan.contains("belum dikirim"));

    // Kirim lalu finalkan, lalu coba timpa.
    app.put(format!("/pelayanan-penunjang/laboratorium/{}/status", order.id))
        .acting_as(&pengguna)
        .form([("status", "dikirim")])
        .await
        .assert_redirect();
    simpan(&app, &pengguna, &order, &item, parameter.id, "90").await?;
    let hasil = LabHasil::query().first().await?.expect("hasil ada");
    app.post(format!(
        "/pelayanan-penunjang/laboratorium/{}/hasil/{}/final",
        order.id, hasil.id
    ))
    .acting_as(&pengguna)
    .await
    .assert_redirect();
    app.post(jalur)
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
        .form(json!({ "lab_parameter_id": parameter.id.to_string(), "nilai": "80" }))
        .await
        .assert_redirect()
        .assert_session_where::<String>("error", |pesan| pesan.contains("sudah difinalkan"));

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM lab_hasils")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1, "hasil final tidak menimpa dan tidak menduplikasi");

    Ok(())
}

/// Rentang rujukan yang belum diverifikasi atau belum diatur menolak hasil numerik dengan pesan
/// yang sama seperti lama; tanpa rentang, hasil tetap tidak tersimpan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_penunjang_lab_hasil_rentang_belum_telaah(app: Application) -> laravel::Result<()> {
    let (order, item, pengguna) = order_dikirim(&app, "lab-rentang@example.com", &[]).await?;
    let parameter = dukungan::parameter("GLU", "Glukosa", true).await?;

    // Rentang aktif tetapi belum terverifikasi.
    create!(app::modules::penunjang::LabRentangRujukan {
        lab_parameter_id: parameter.id,
        jenis_kelamin: None,
        usia_min_bulan: None,
        usia_max_bulan: None,
        nilai_min: Some(laravel::numeric::Decimal::from(70)),
        nilai_max: Some(laravel::numeric::Decimal::from(110)),
        nilai_min_kritis: None,
        nilai_max_kritis: None,
        aktif: true,
        terverifikasi: false,
    })
    .await?;
    app.post(format!(
        "/pelayanan-penunjang/laboratorium/{}/item/{}/hasil",
        order.id, item.id
    ))
    .acting_as(&pengguna)
    .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
    .form(json!({ "lab_parameter_id": parameter.id.to_string(), "nilai": "90" }))
    .await
    .assert_redirect()
    .assert_session_where::<String>("error", |pesan| {
        pesan.contains("belum diverifikasi kepala laboratorium")
    });

    // Rentangnya dihapus: sekarang belum diatur sama sekali.
    let mut rentang = app::modules::penunjang::LabRentangRujukan::query()
        .filter(app::modules::penunjang::LabRentangRujukan::lab_parameter_id.eq(parameter.id))
        .first()
        .await?
        .expect("rentang ada");
    update!(rentang { aktif: false }).await?;
    app.post(format!(
        "/pelayanan-penunjang/laboratorium/{}/item/{}/hasil",
        order.id, item.id
    ))
    .acting_as(&pengguna)
    .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
    .form(json!({ "lab_parameter_id": parameter.id.to_string(), "nilai": "90" }))
    .await
    .assert_redirect()
    .assert_session_where::<String>("error", |pesan| pesan.contains("belum diatur"));

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM lab_hasils")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0);

    Ok(())
}

/// Hasil tanpa nilai tidak dapat difinalkan; penyimpanan berulang tidak menimbulkan peringatan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn peringatan_penunjang_lab_hasil_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (order, item, pengguna) = order_dikirim(&app, "lab-hening-hasil@example.com", &[]).await?;
    let parameter = dukungan::parameter("GLU", "Glukosa", true).await?;
    dukungan::rentang(parameter.id, None, None, None, Some(70.0), Some(110.0), None, None).await?;

    // Simpan hasil berulang: satu baris hasil saja.
    for nilai in ["90", "85"] {
        simpan(&app, &pengguna, &order, &item, parameter.id, nilai).await?;
    }
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM lab_hasils")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1);

    // Hasil tanpa nilai tidak dapat difinalkan.
    let mut kosong = LabHasil::query().first().await?.expect("hasil ada");
    update!(kosong { nilai: None }).await?;
    app.post(format!(
        "/pelayanan-penunjang/laboratorium/{}/hasil/{}/final",
        order.id, kosong.id
    ))
    .acting_as(&pengguna)
    .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
    .await
    .assert_redirect()
    .assert_session_has("error", "Hasil tanpa nilai tidak dapat difinalkan.");

    Ok(())
}
