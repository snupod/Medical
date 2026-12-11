//! Test proses `pelayanan_audit`: kelola paket dan butirnya, pencatatan hasil dengan skor
//! yang dihitung server, dan halaman daftar hasilnya.

use laravel::testing::prelude::*;
use serde_json::json;

use app::modules::pelayanan::{AuditBundle, AuditBundleHasil, AuditBundleItem};

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Paket contoh lewat API-nya; kembalikan barisnya dari database.
async fn paket_uji(
    app: &Application,
    pengguna: &app::modules::akses::User,
    nama: &str,
    kode: &str,
) -> laravel::Result<AuditBundle> {
    app.post("/keamanan/audit-bundle/paket")
        .acting_as(pengguna)
        .json(json!({ "nama": nama, "kode": kode, "deskripsi": format!("Paket {nama}") }))
        .await
        .assert_ok()
        .assert_json(json!({ "success": true, "message": "Paket audit ditambahkan." }));

    AuditBundle::query()
        .filter(AuditBundle::kode.eq(kode))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("paket hilang"))
}

/// Butir pertanyaan contoh lewat API-nya; kembalikan barisnya dari database.
async fn butir_uji(
    app: &Application,
    pengguna: &app::modules::akses::User,
    paket_id: i64,
    pertanyaan: &str,
    urutan: i8,
) -> laravel::Result<AuditBundleItem> {
    app.post("/keamanan/audit-bundle/butir")
        .acting_as(pengguna)
        .json(json!({ "audit_bundle_id": paket_id, "pertanyaan": pertanyaan, "urutan": urutan }))
        .await
        .assert_ok();

    AuditBundleItem::query()
        .filter(AuditBundleItem::pertanyaan.eq(pertanyaan))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("butir hilang"))
}

/// Alur penuh: paket dan dua butir dibuat lewat API-nya, hasil audit dicatat dengan skor
/// server, halaman menampilkan paket dan hasilnya tersaring per paket.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_pelayanan_audit(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-audit-alur@example.com").await?;
    let paket = paket_uji(&app, &pengguna, "IADP", "IADP").await?;
    let satu = butir_uji(&app, &pengguna, paket.id, "Hand hygiene dilakukan", 1).await?;
    let dua = butir_uji(&app, &pengguna, paket.id, "Alat pelindung lengkap", 2).await?;

    app.post("/keamanan/audit-bundle")
        .acting_as(&pengguna)
        .json(json!({
            "audit_bundle_id": paket.id,
            "tanggal": "2026-12-11",
            "lokasi": "Bangsal A",
            "nomor_register": "KUNJ00000001",
            "catatan": "audit rutin bulanan",
            "jawaban": [
                { "item_id": satu.id, "ya": true },
                { "item_id": dua.id, "ya": false },
            ],
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "message": "Audit keselamatan tersimpan dengan skor 50 persen.",
        }));

    let hasil = AuditBundleHasil::query()
        .filter(AuditBundleHasil::audit_bundle_id.eq(paket.id))
        .first()
        .await?
        .expect("hasil audit tersimpan");
    assert_eq!(hasil.skor_persen, 50);
    assert_eq!(hasil.petugas_id, Some(pengguna.id));

    let halaman = app.get("/keamanan/audit-bundle").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .has_count("daftar", 1)
        .has_count("daftar.0.items", 2)
        .equals("daftar.0.kode", "IADP")
        .has_count("hasils.data", 1)
        .equals("hasils.data.0.bundle", "IADP")
        .equals("hasils.data.0.skor_persen", 50)
        .equals("hasils.data.0.tanggal", "11-12-2026");

    let tersaring = app
        .get(format!("/keamanan/audit-bundle?bundle_id={}", paket.id))
        .acting_as(&pengguna)
        .await;
    tersaring.assert_ok().assert_inertia().has_count("hasils.data", 1);
    let lain = app
        .get("/keamanan/audit-bundle?bundle_id=999")
        .acting_as(&pengguna)
        .await;
    lain.assert_ok().assert_inertia().has_count("hasils.data", 0);

    Ok(())
}

/// Skor dihitung server: jawaban tidak aplikabel tidak masuk pembagi dan pembulatan mengikuti
/// aturan lama (2 ya + 1 tidak dari 3 butir = 67).
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_audit_skor_server(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-audit-skor@example.com").await?;
    let paket = paket_uji(&app, &pengguna, "IDO", "IDO").await?;
    let mut ids = Vec::new();
    for n in 0..3 {
        let butir = butir_uji(&app, &pengguna, paket.id, &format!("Butir {n}"), n as i8).await?;
        ids.push(butir.id);
    }

    app.post("/keamanan/audit-bundle")
        .acting_as(&pengguna)
        .json(json!({
            "audit_bundle_id": paket.id,
            "tanggal": "2026-12-11",
            "jawaban": [
                { "item_id": ids[0], "ya": true },
                { "item_id": ids[1], "ya": true },
                { "item_id": ids[2], "ya": false },
            ],
        }))
        .await
        .assert_ok();

    let hasil = AuditBundleHasil::query()
        .filter(AuditBundleHasil::audit_bundle_id.eq(paket.id))
        .first()
        .await?
        .expect("hasil tersimpan");
    assert_eq!(hasil.skor_persen, 67, "pembulatan 2/3 seperti lama");

    Ok(())
}

/// Pencatatan tanpa satu pun jawaban ditolak validasi tanpa menulis baris, dan tanggal yang
/// tidak sah ditolak aksinya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_audit_tanpa_jawaban(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-audit-gagal@example.com").await?;
    let paket = paket_uji(&app, &pengguna, "ISK", "ISK").await?;
    let butir = butir_uji(&app, &pengguna, paket.id, "Kateter terpasang steril", 1).await?;

    app.post("/keamanan/audit-bundle")
        .acting_as(&pengguna)
        .json(json!({
            "audit_bundle_id": paket.id,
            "tanggal": "2026-12-11",
            "jawaban": [],
        }))
        .await
        .assert_invalid(&["jawaban"]);
    app.post("/keamanan/audit-bundle")
        .acting_as(&pengguna)
        .json(json!({
            "audit_bundle_id": paket.id,
            "tanggal": "bukan-tanggal",
            "jawaban": [{ "item_id": butir.id, "ya": true }],
        }))
        .await
        .assert_status(422)
        .assert_json(json!({ "success": false, "message": "Tanggal tidak sah, gunakan YYYY-MM-DD." }));

    assert_eq!(dukungan::hitung("audit_bundle_hasils").await?, 0);

    Ok(())
}

/// Jawaban butir paket lain diabaikan: tidak ikut menghitung skor dan tidak tersimpan pada
/// jawaban hasilnya, tetapi audit tetap tercatat.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_audit_butir_asing(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-audit-asing@example.com").await?;
    let paket = paket_uji(&app, &pengguna, "PLABSI", "PLABSI").await?;
    let lain = paket_uji(&app, &pengguna, "VAP", "VAP").await?;
    let milik = butir_uji(&app, &pengguna, paket.id, "Butir PLABSI", 1).await?;
    let asing = butir_uji(&app, &pengguna, lain.id, "Butir VAP", 1).await?;

    app.post("/keamanan/audit-bundle")
        .acting_as(&pengguna)
        .json(json!({
            "audit_bundle_id": paket.id,
            "tanggal": "2026-12-11",
            "jawaban": [
                { "item_id": milik.id, "ya": true },
                { "item_id": asing.id, "ya": false },
            ],
        }))
        .await
        .assert_ok()
        .assert_json(json!({
            "success": true,
            "message": "Audit keselamatan tersimpan dengan skor 100 persen.",
        }));

    let hasil = AuditBundleHasil::query()
        .filter(AuditBundleHasil::audit_bundle_id.eq(paket.id))
        .first()
        .await?
        .expect("hasil tetap tersimpan");
    let jawaban = hasil.jawaban.as_array().expect("jawaban larik");
    assert_eq!(jawaban.len(), 1, "butir asing tidak tersimpan");
    assert_eq!(jawaban[0]["item_id"], json!(milik.id));
    assert_eq!(hasil.skor_persen, 100, "skor murni dari butir paketnya");

    Ok(())
}
