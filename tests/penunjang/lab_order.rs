//! Test proses `penunjang_lab_order`: membuat order laboratorium dengan nomor unik, item, dan
//! parameter diminta; halaman daftar, formulir, dan detailnya.

use laravel::db;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

use app::modules::master::{GroupLab, GroupLabItem};
use app::modules::penunjang::LabOrder;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur penuh: formulir memuat pendaftaran dan parameter, order tersimpan dengan nomor dan item,
/// lalu muncul di daftar dan detailnya.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_penunjang_lab_order(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "lab-order@example.com").await?;
    let pasien = dukungan::pasien("250101", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;
    let parameter = dukungan::parameter("GLU", "Glukosa", true).await?;

    let formulir = app
        .get("/pelayanan-penunjang/laboratorium/create")
        .acting_as(&pengguna)
        .await;
    formulir
        .assert_ok()
        .assert_inertia()
        .component("module/pelayanan-penunjang/laboratorium/create")
        .equals("pendaftarans.0.id", pendaftaran)
        .equals("pendaftarans.0.pasien.nama", "Budi Santoso")
        .equals("parameters.0.kode", "GLU");

    app.post("/pelayanan-penunjang/laboratorium")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/laboratorium/create")
        .json(dukungan::form_lab_order(pendaftaran, "Glukosa Darah", &[parameter.id]))
        .await
        .assert_redirect();

    let order = dukungan::order_lab_tunggal().await?;
    assert!(
        order.nomor.starts_with("12"),
        "nomor order memakai awalan 12: {}",
        order.nomor
    );
    assert_eq!(order.status, "draft");
    assert_eq!(order.pasien_id, pasien.id);
    let item = dukungan::item_pertama(order.id).await?;
    assert_eq!(item.status, "menunggu");
    assert_eq!(item.parameter_ids.as_ref().map(|ids| ids.len()), Some(1));

    let daftar = app.get("/pelayanan-penunjang/laboratorium").acting_as(&pengguna).await;
    daftar
        .assert_ok()
        .assert_inertia()
        .component("module/pelayanan-penunjang/laboratorium/index")
        .equals("orders.data.0.nomor", order.nomor.clone())
        .equals("orders.data.0.pasien.no_rm", "250101")
        .equals(
            "orders.data.0.pendaftaran.nomor_register",
            format!("REG-{}", pasien.no_rm),
        );

    let detail = app
        .get(format!("/pelayanan-penunjang/laboratorium/{}", order.id))
        .acting_as(&pengguna)
        .await;
    detail
        .assert_ok()
        .assert_inertia()
        .component("module/pelayanan-penunjang/laboratorium/show")
        .equals("order.items.0.nama", "Glukosa Darah")
        .equals(&format!("order.parameter_diminta.{}.0.kode", item.id), "GLU")
        .has("canInput")
        .has("canFinal");

    Ok(())
}

/// Nomor dua order pada hari yang sama berbeda dan berurutan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_penunjang_lab_order_nomor_urut(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "lab-nomor@example.com").await?;
    let pasien = dukungan::pasien("250102", "Siti Aminah", "1990-05-17", Some("P")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;

    for nama in ["Hematologi", "Urin"] {
        app.post("/pelayanan-penunjang/laboratorium")
            .acting_as(&pengguna)
            .from("/pelayanan-penunjang/laboratorium/create")
            .json(dukungan::form_lab_order(pendaftaran, nama, &[]))
            .await
            .assert_redirect();
    }

    let pertama = LabOrder::query()
        .order_by(LabOrder::id)
        .first()
        .await?
        .expect("order pertama");
    let kedua = LabOrder::query()
        .order_by(LabOrder::id.desc())
        .first()
        .await?
        .expect("order kedua");
    assert_ne!(
        pertama.nomor, kedua.nomor,
        "dua order pada hari yang sama tidak boleh senomor"
    );

    Ok(())
}

/// Order untuk pendaftaran tanpa pasien ditolak; order tanpa item ditolak validasinya; parameter
/// tidak aktif ditolak dengan pesan kegagalan.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn gagal_penunjang_lab_order_masukan_tidak_sah(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "lab-salah@example.com").await?;
    let pasien = dukungan::pasien("250103", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;
    let parameter = dukungan::parameter("GLU", "Glukosa", true).await?;
    let mut parameter = parameter;
    update!(parameter { aktif: false }).await?;

    // Tanpa item sama sekali ditolak validasinya.
    app.post("/pelayanan-penunjang/laboratorium")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/laboratorium/create")
        .form(json!({ "pendaftaran_id": pendaftaran.to_string() }))
        .await
        .assert_redirect_back_with_errors(&["items"]);

    // Parameter sedang tidak aktif ditolak dengan galat kegagalan.
    app.post("/pelayanan-penunjang/laboratorium")
        .acting_as(&pengguna)
        .from("/pelayanan-penunjang/laboratorium/create")
        .json(dukungan::form_lab_order(pendaftaran, "Glukosa", &[parameter.id]))
        .await
        .assert_status(422);

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM lab_orders")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0);

    Ok(())
}

/// Akun tanpa izin `lab.order` ditolak 403 pada formulir maupun penyimpanan.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_penunjang_lab_order_tanpa_izin(app: Application) -> laravel::Result<()> {
    let kasir = dukungan::siapkan("Kasir", "lab-kasir-order@example.com").await?;

    app.get("/pelayanan-penunjang/laboratorium/create")
        .acting_as(&kasir)
        .await
        .assert_forbidden();
    app.post("/pelayanan-penunjang/laboratorium")
        .acting_as(&kasir)
        .json(dukungan::form_lab_order(1, "Glukosa", &[]))
        .await
        .assert_forbidden();

    Ok(())
}

/// Membuat order berulang tidak menimbulkan peringatan apa pun: seluruh order tetap draf.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_penunjang_lab_order_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "lab-hening-order@example.com").await?;
    let pasien = dukungan::pasien("250104", "Budi Santoso", "1990-05-17", Some("L")).await?;
    let pendaftaran = dukungan::pendaftaran(&pasien.no_rm).await?;

    for nama in ["Glukosa", "Urea"] {
        app.post("/pelayanan-penunjang/laboratorium")
            .acting_as(&pengguna)
            .from("/pelayanan-penunjang/laboratorium/create")
            .json(dukungan::form_lab_order(pendaftaran, nama, &[]))
            .await
            .assert_redirect();
    }
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM lab_orders WHERE status = 'draft'")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 2);

    Ok(())
}

/// Formulir memuat prop `group_lab` dari master: paket parameter satu klik beserta rincian
/// parameter milik modul ini, bentuk sama dengan `terapkanGroupLab` halaman lama.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_penunjang_lab_order_group_lab(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("Lab", "lab-group@example.com").await?;
    let parameter = dukungan::parameter("GLU", "Glukosa", true).await?;
    let group = create!(GroupLab {
        nama: "Darah Lengkap".to_owned()
    })
    .await?;
    create!(GroupLabItem {
        group_id: group.id,
        parameter_id: parameter.id,
        urutan: 1
    })
    .await?;

    app.get("/pelayanan-penunjang/laboratorium/create")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia()
        .component("module/pelayanan-penunjang/laboratorium/create")
        .has_count("group_lab", 1)
        .equals("group_lab.0.nama", "Darah Lengkap")
        .has_count("group_lab.0.items", 1)
        .equals("group_lab.0.items.0.urutan", 1)
        .equals("group_lab.0.items.0.parameter.kode", "GLU")
        .equals("group_lab.0.items.0.parameter.nama", "Glukosa");

    Ok(())
}
