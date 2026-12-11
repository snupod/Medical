//! Test proses `layanan_khusus_ambulance`: armada ambulance.

use app::modules::layanan_khusus::Ambulance;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::siapkan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Nopol unik; supir mengikuti master pegawai bila dipilih.
#[laravel::test(app = aplikasi_uji)]
async fn alur_layanan_khusus_ambulance(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-ambulance@example.com").await?;
    let supir_id = app::testing::id_staff_dengan_peran("Admin", "lk-ambulance-supir@example.com")
        .await?
        .to_string();
    app.post("/ambulance")
        .acting_as(&pengguna)
        .from("/ambulance")
        .form(json!({ "nopol": "B 1234 CD", "supir_id": supir_id, "tarif_per_km": "15000" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Armada ambulance berhasil ditambahkan.");

    let armada = Ambulance::query()
        .filter(Ambulance::nopol.eq("B 1234 CD"))
        .first()
        .await?
        .expect("armada ada");
    assert!(
        armada.supir.as_deref().is_some_and(|s| !s.is_empty()),
        "supir ikut master pegawai"
    );
    assert_eq!(armada.tarif_per_km.to_f64(), Some(15000.0));

    app.get("/ambulance")
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_inertia();
    Ok(())
}

/// Tanpa pegawai, supir mengikuti teks form; ubah status armada.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_layanan_khusus_ambulance_supir_teks(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-ambulance-teks@example.com").await?;
    app.post("/ambulance")
        .acting_as(&pengguna)
        .from("/ambulance")
        .form(json!({ "nopol": "D 5678 EF", "supir": "Pak Amba" }))
        .await
        .assert_redirect();
    let id = Ambulance::query()
        .filter(Ambulance::nopol.eq("D 5678 EF"))
        .first()
        .await?
        .expect("armada ada")
        .id;
    app.post(format!("/ambulance/{id}"))
        .acting_as(&pengguna)
        .from("/ambulance")
        .form(json!({ "nopol": "D 5678 EF", "supir": "Pak Amba", "status": "jalan" }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Armada ambulance berhasil diperbarui.");
    assert_eq!(Ambulance::find(id).await?.expect("armada ada").status, "jalan");
    Ok(())
}

/// Nopol ganda ditolak pada fieldnya; nopol kosong ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_layanan_khusus_ambulance_nopol(app: Application) -> laravel::Result<()> {
    let pengguna = siapkan("lk-ambulance-ganda@example.com").await?;
    app.post("/ambulance")
        .acting_as(&pengguna)
        .from("/ambulance")
        .form(json!({ "nopol": "B 4321 DC" }))
        .await
        .assert_redirect();
    app.post("/ambulance")
        .acting_as(&pengguna)
        .from("/ambulance")
        .form(json!({ "nopol": "B 4321 DC" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "nopol: Nomor polisi sudah terdaftar.");
    app.post("/ambulance")
        .acting_as(&pengguna)
        .from("/ambulance")
        .form(json!({ "supir": "Tanpa Nopol" }))
        .await
        .assert_redirect_back_with_errors(&["nopol"]);
    assert_eq!(
        Ambulance::query()
            .filter(Ambulance::nopol.eq("B 4321 DC"))
            .count()
            .await?,
        1
    );
    Ok(())
}

/// Hapus armada tidak menyisakan baris; tanpa izin kelola ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_layanan_khusus_ambulance_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let _admin = siapkan("lk-ambulance-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "lk-ambulance-perawat@example.com").await?;
    app.post("/ambulance")
        .acting_as(&perawat)
        .form(json!({ "nopol": "Z 9999 ZZ" }))
        .await
        .assert_forbidden();

    let pengguna = siapkan("lk-ambulance-hening@example.com").await?;
    app.post("/ambulance")
        .acting_as(&pengguna)
        .from("/ambulance")
        .form(json!({ "nopol": "B 1111 AA", "status": "siaga" }))
        .await
        .assert_redirect();
    let id = Ambulance::query()
        .filter(Ambulance::nopol.eq("B 1111 AA"))
        .first()
        .await?
        .expect("armada ada")
        .id;
    app.delete(format!("/ambulance/{id}"))
        .acting_as(&pengguna)
        .await
        .assert_redirect();
    assert!(Ambulance::find(id).await?.is_none());
    Ok(())
}
