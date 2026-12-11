//! Test proses `penunjang_radiologi_order`: order draf dengan status kehamilan, verifikasi yang
//! menetapkan target baca menurut prioritas, dan papan antrean yang terlambat.

use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

use app::modules::penunjang::RadiologiOrder;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: formulir memuat pendaftaran dan dokter, order draf tersimpan, lalu diverifikasi
/// dan masuk antrean baca dengan target baca menurut prioritas.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_penunjang_radiologi_order(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Radiografer", "radiologi-order@example.com").await?;
    let pasien = dukungan::pasien("250140", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;

    let formulir = app
        .get("/pelayanan-penunjang/radiologi/create")
        .acting_as(&pengguna)
        .await;
    formulir
        .assert_ok()
        .assert_inertia()
        .component("module/pelayanan-penunjang/radiologi/create")
        .equals("pendaftarans.0.id", pendaftaran)
        .equals("pendaftarans.0.pasien.no_rm", pasien.no_rm.clone())
        .has("dokters");

    app.post("/pelayanan-penunjang/radiologi")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/radiologi/create")
        .json(dukungan::form_radiologi(pendaftaran, pasien.id, "darurat", "false"))
        .await
        .assert_redirect();

    let order = dukungan::order_radiologi(pasien.id).await?;
    assert_eq!(order.status, "draf");
    assert_eq!(order.prioritas, "darurat");
    assert_eq!(order.hamil, Some(false));

    app.post(format!("/pelayanan-penunjang/radiologi/{}/verifikasi", order.id))
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .await
        .assert_redirect()
        .assert_session_has("success", "Order diverifikasi dan masuk antrean baca.");

    let mutakhir = RadiologiOrder::find(order.id).await?.expect("order");
    assert_eq!(mutakhir.status, "diverifikasi");
    assert!(
        mutakhir.target_baca.is_some(),
        "target baca ditetapkan menurut prioritas"
    );

    // Order bertanggal 2026-12-01 dengan target darurat 1 jam sudah terlambat hari ini.
    let daftar = app.get("/pelayanan-penunjang/radiologi").acting_as(&pengguna).await;
    daftar
        .assert_ok()
        .assert_inertia()
        .component("module/pelayanan-penunjang/radiologi/index")
        .equals("orders.data.0.status", "diverifikasi")
        .equals("antreanTerlambat", 1);

    Ok(())
}

/// Verifikasi menetapkan target baca 24, 4, dan 1 jam menurut prioritas rutin, segera, darurat.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_penunjang_radiologi_order_target_baca(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Radiografer", "radiologi-target@example.com").await?;
    let pasien = dukungan::pasien("250141", "Siti Aminah", "1990-05-17", Some("P")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;

    for (prioritas, jam) in [("rutin", 24), ("segera", 4), ("darurat", 1)] {
        app.post("/pelayanan-penunjang/radiologi")
            .acting_as(&pengguna)
            .from("/pelayanan-penunjang/radiologi/create")
            .json(dukungan::form_radiologi(pendaftaran, pasien.id, prioritas, "false"))
            .await
            .assert_redirect();
        let order: RadiologiOrder = RadiologiOrder::query()
            .order_by(RadiologiOrder::id.desc())
            .first()
            .await?
            .expect("order ada");
        app.post(format!("/pelayanan-penunjang/radiologi/{}/verifikasi", order.id))
            .acting_as(&pengguna)
            .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
            .await
            .assert_redirect();

        let mutakhir = RadiologiOrder::find(order.id).await?.expect("order");
        let target = mutakhir.target_baca.expect("target baca");
        let selisih = (target.as_second() - mutakhir.tanggal.as_second()) / 3_600;
        assert_eq!(selisih, jam, "prioritas {prioritas} memberi {jam} jam target baca");
    }

    Ok(())
}

/// Order tanpa item, dengan prioritas tak dikenal, atau dengan status kehamilan yang tidak
/// diketahui tidak dapat diverifikasi.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_penunjang_radiologi_order_verifikasi_terhalang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Radiografer", "radiologi-terhalang@example.com").await?;
    let pasien = dukungan::pasien("250142", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;

    // Prioritas tidak dikenal ditolak validasinya.
    app.post("/pelayanan-penunjang/radiologi")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/radiologi/create")
        .form(json!({
            "pendaftaran_id": pendaftaran.to_string(),
            "pasien_id": pasien.id.to_string(),
            "prioritas": "mendadak",
            "tanggal": dukungan::TANGGAL,
            "hamil": "false",
            "items[0][nama_pemeriksaan]": "Foto Thorax",
        }))
        .await
        .assert_redirect_back_with_errors(&["prioritas"]);

    // Order draf tanpa item: dibuat langsung lewat model karena formulir selalu mengirim item.
    let order = create!(RadiologiOrder {
        episode_type: "pendaftaran".to_owned(),
        episode_id: Some(pendaftaran),
        pendaftaran_id: Some(pendaftaran),
        pasien_id: Some(pasien.id),
        prioritas: "rutin".to_owned(),
        tanggal: "2026-12-01T00:00:00Z".parse::<jiff::Timestamp>().expect("waktu"),
        hamil: Some(false),
        status: "draf".to_owned(),
    })
    .await?;
    app.post(format!("/pelayanan-penunjang/radiologi/{}/verifikasi", order.id))
        .acting_as(&pengguna)
        .from(&format!("/pelayanan-penunjang/radiologi/{}", order.id))
        .await
        .assert_redirect()
        .assert_session_where::<String>("error", |pesan| {
            pesan.contains("Order tanpa pemeriksaan tidak dapat diverifikasi.")
        });

    // Status kehamilan belum diketahui memblokir verifikasi.
    let mut tanpa_kehamilan = order;
    laravel::model::update!(tanpa_kehamilan { hamil: None }).await?;
    let item = laravel::model::create!(app::modules::penunjang::RadiologiOrderItem {
        radiologi_order_id: tanpa_kehamilan.id,
        nama_pemeriksaan: "Foto Thorax".to_owned(),
    })
    .await?;
    let _ = item;
    app.post(format!(
        "/pelayanan-penunjang/radiologi/{}/verifikasi",
        tanpa_kehamilan.id
    ))
    .acting_as(&pengguna)
    .from(&format!("/pelayanan-penunjang/radiologi/{}", tanpa_kehamilan.id))
    .await
    .assert_redirect()
    .assert_session_where::<String>("error", |pesan| {
        pesan.contains("Status kehamilan pasien belum diketahui.")
    });

    Ok(())
}

/// Akun tanpa izin radiologi ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_radiologi_order_tanpa_izin(app: Application) -> laravel::Result<()> {
    let kasir = dukungan::siapkan("Kasir", "radiologi-kasir@example.com").await?;

    app.get("/pelayanan-penunjang/radiologi")
        .acting_as(&kasir)
        .await
        .assert_forbidden();
    app.get("/pelayanan-penunjang/radiologi/create")
        .acting_as(&kasir)
        .await
        .assert_forbidden();

    Ok(())
}

/// Antrean terlambat terhitung setelah target baca terlewati; membuat order berulang tidak
/// menimbulkan peringatan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn peringatan_penunjang_radiologi_order_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Radiografer", "radiologi-hening@example.com").await?;
    let pasien = dukungan::pasien("250143", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;

    for _ in 0..2 {
        app.post("/pelayanan-penunjang/radiologi")
            .acting_as(&pengguna)
            .from("/pelayanan-penunjang/radiologi/create")
            .json(dukungan::form_radiologi(pendaftaran, pasien.id, "rutin", "false"))
            .await
            .assert_redirect();
    }
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM radiologi_orders")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 2);

    // Order yang target bacaannya terlewat muncul sebagai antrean terlambat.
    let mut order: RadiologiOrder = RadiologiOrder::query().first().await?.expect("order ada");
    laravel::model::update!(order {
        status: "diverifikasi".to_owned(),
        target_baca: Some("2026-12-01T01:00:00Z".parse::<jiff::Timestamp>().expect("waktu")),
    })
    .await?;
    let daftar = app.get("/pelayanan-penunjang/radiologi").acting_as(&pengguna).await;
    daftar.assert_ok().assert_inertia().equals("antreanTerlambat", 1);

    Ok(())
}
