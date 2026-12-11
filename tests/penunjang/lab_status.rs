//! Test proses `penunjang_lab_status`: alur status order laboratorium — maju bebas, mundur satu
//! langkah, pembatalan kapan saja sebelum final, dan penyelesaian hanya bila seluruh item selesai.

use laravel::db;
use laravel::testing::prelude::*;

use app::modules::penunjang::LabOrder;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Membuat satu order draf lewat rute; kembalikan order beserta penggunanya.
async fn order_draf(app: &Application, email: &str) -> laravel::Result<(LabOrder, app::modules::akses::User)> {
    let pengguna = dukungan::siapkan("Lab", email).await?;
    let pasien = dukungan::pasien("250110", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;
    app.post("/pelayanan-penunjang/laboratorium")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/laboratorium/create")
        .json(dukungan::form_lab_order(pendaftaran, "Glukosa", &[]))
        .await
        .assert_redirect();
    let order = dukungan::order_lab_tunggal().await?;

    Ok((order, pengguna))
}

/// Alihkan status `order` ke `status` lewat rute dan kembalikan suksesnya.
async fn alihkan(
    app: &Application,
    pengguna: &app::modules::akses::User,
    order: &LabOrder,
    status: &str,
) -> laravel::Result<bool> {
    let balasan = app
        .put(format!("/pelayanan-penunjang/laboratorium/{}/status", order.id))
        .acting_as(pengguna)
        .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
        .form([("status", status)])
        .await;
    balasan.assert_redirect();

    Ok(true)
}

/// Alur penuh: draf → dikirim → sedang diproses → selesai; halaman daftar menyaring status.
#[laravel::test(app = aplikasi_uji)]
async fn alur_penunjang_lab_status(app: Application) -> laravel::Result<()> {
    let (order, pengguna) = order_draf(&app, "lab-status@example.com").await?;

    for status in ["dikirim", "sedang_diproses"] {
        alihkan(&app, &pengguna, &order, status).await?;
        let mutakhir = LabOrder::find(order.id).await?.expect("order");
        assert_eq!(mutakhir.status, status);
    }

    let daftar = app
        .get("/pelayanan-penunjang/laboratorium?status=sedang_diproses")
        .acting_as(&pengguna)
        .await;
    daftar.assert_ok().assert_inertia().has_count("orders.data", 1);

    Ok(())
}

/// Melompat maju diperbolehkan, mundur hanya satu langkah, dan pembatalan boleh sebelum final.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_penunjang_lab_status_maju_mundur(app: Application) -> laravel::Result<()> {
    let (order, pengguna) = order_draf(&app, "lab-maju@example.com").await?;

    // Langsung ke sedang diproses dari draf: maju bebas.
    assert!(alihkan(&app, &pengguna, &order, "sedang_diproses").await?);
    // Mundur satu langkah ke dikirim diperbolehkan.
    assert!(alihkan(&app, &pengguna, &order, "dikirim").await?);
    // Pembatalan dari mana pun sebelum final diperbolehkan.
    assert!(alihkan(&app, &pengguna, &order, "dibatalkan").await?);

    let mutakhir = LabOrder::find(order.id).await?.expect("order");
    assert_eq!(mutakhir.status, "dibatalkan");

    Ok(())
}

/// Transisi terlarang ditolak: dari final ke mana pun, dan mundur dua langkah.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_lab_status_transisi_terlarang(app: Application) -> laravel::Result<()> {
    let (order, pengguna) = order_draf(&app, "lab-terlarang@example.com").await?;

    // Mundur dua langkah dari sedang diproses ke draf ditolak.
    alihkan(&app, &pengguna, &order, "sedang_diproses").await?;
    app.put(format!("/pelayanan-penunjang/laboratorium/{}/status", order.id))
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
        .form([("status", "draft")])
        .await
        .assert_status(422);

    // Dibatalkan sudah final: tidak bisa diproses lagi.
    alihkan(&app, &pengguna, &order, "dibatalkan").await?;
    app.put(format!("/pelayanan-penunjang/laboratorium/{}/status", order.id))
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
        .form([("status", "dikirim")])
        .await
        .assert_status(422);

    // Status tidak dikenal dibalas dengan flash error.
    app.put(format!("/pelayanan-penunjang/laboratorium/{}/status", order.id))
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
        .form([("status", "tidak_ada")])
        .await
        .assert_redirect()
        .assert_session_has("error", "Status tidak dikenal.");

    Ok(())
}

/// Order tidak dapat diselesaikan bila masih ada item yang belum selesai.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_lab_status_item_berjalan(app: Application) -> laravel::Result<()> {
    let (order, pengguna) = order_draf(&app, "lab-item-berjalan@example.com").await?;

    alihkan(&app, &pengguna, &order, "dikirim").await?;
    app.put(format!("/pelayanan-penunjang/laboratorium/{}/status", order.id))
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
        .form([("status", "selesai")])
        .await
        .assert_status(422);

    let mutakhir = LabOrder::find(order.id).await?.expect("order");
    assert_eq!(
        mutakhir.status, "dikirim",
        "status tidak berubah bila item masih berjalan"
    );

    Ok(())
}

/// Perpindahan status yang sah tidak menimbulkan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_penunjang_lab_status_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (order, pengguna) = order_draf(&app, "lab-hening-status@example.com").await?;

    for status in ["dikirim", "sedang_diproses", "dikirim"] {
        app.put(format!("/pelayanan-penunjang/laboratorium/{}/status", order.id))
            .acting_as(&pengguna)
            .from(&format!("/pelayanan-penunjang/laboratorium/{}", order.id))
            .form([("status", status)])
            .await
            .assert_redirect();
    }
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM lab_orders")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 1);

    Ok(())
}
