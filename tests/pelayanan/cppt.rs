//! Test proses `pelayanan_cppt`: simpan draf, finalkan, verifikasi DPJP, dan koreksi entri
//! final dengan entri baru yang merujuk entri lamanya.

use laravel::db::{col, values};
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Dokter contoh diikat ke pengguna lalu menjadi DPJP kunjungan `pendaftaran_id`.
async fn jadikan_dpjp(pendaftaran_id: i64, pengguna_id: i64) -> laravel::Result<()> {
    let id_dokter = dukungan::buat_dokter("dr. Uji").await?;
    laravel::db::table("dokters")
        .filter(col("id").eq(id_dokter))
        .update(values! { user_id: pengguna_id })
        .await?;
    laravel::db::table("pendaftarans")
        .filter(col("id").eq(pendaftaran_id))
        .update(values! { dokter_id: id_dokter })
        .await?;

    Ok(())
}

/// Alur penuh: draf disimpan → difinalkan → diverifikasi DPJP → dikoreksi dengan entri baru
/// yang merujuk entri lama.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pelayanan_cppt(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-cppt-alur@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "CPT00000001").await?;
    jadikan_dpjp(pendaftaran.id, pengguna.id).await?;

    let isi = json!({
        "pendaftaran_id": pendaftaran.id,
        "subjektif": "pasien pusing dua hari",
        "objektif": "tensinya 130/85",
        "asesmen": "dugaan tensi kepala",
        "rencana": "istirahat dan pantau",
    });
    app.post("/pelayanan/cppt")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_ok();
    let id = app::modules::pelayanan::Cppt::query()
        .filter(app::modules::pelayanan::Cppt::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("cppt tersimpan")
        .id;

    app.post(format!("/pelayanan/cppt/{id}/final"))
        .acting_as(&pengguna)
        .await
        .assert_ok();
    app.post(format!("/pelayanan/cppt/{id}/verifikasi"))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }));

    // Koreksi entri final: entri baru merujuk entri lama, riwayatnya tidak hilang.
    app.post(format!("/pelayanan/cppt/{id}/koreksi"))
        .acting_as(&pengguna)
        .json(json!({ "pendaftaran_id": pendaftaran.id, "asesmen": "tensiocephalea terkonfirmasi" }))
        .await
        .assert_ok();
    assert_eq!(dukungan::hitung("cppts").await?, 2);
    let koreksi = app::modules::pelayanan::Cppt::query()
        .filter(app::modules::pelayanan::Cppt::mengoreksi_cppt_id.eq(id))
        .first()
        .await?
        .expect("entri koreksi");
    assert_eq!(koreksi.asesmen.as_deref(), Some("tensiocephalea terkonfirmasi"));

    Ok(())
}

/// Entri draf tersimpan beserta penulisnya, dan linimasanya terbaca.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_cppt_linimasa(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-cppt-sukses@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "CPT00000002").await?;

    app.post("/pelayanan/cppt")
        .acting_as(&pengguna)
        .json(json!({ "pendaftaran_id": pendaftaran.id, "rencana": "kontrol 3 hari" }))
        .await
        .assert_ok();

    let entri = app::modules::pelayanan::Cppt::query()
        .filter(app::modules::pelayanan::Cppt::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("cppt tersimpan");
    assert_eq!(entri.status, "draf");
    assert_eq!(entri.oleh, Some(pengguna.id));
    assert_eq!(entri.pasien_id, pendaftaran.pasien_id);

    let linimasa = app::modules::pelayanan::cppt::linimasa(pendaftaran.id).await?;
    assert_eq!(linimasa[0]["status"], "draf");

    Ok(())
}

/// Entri CPPT tanpa satu pun isi ditolak difinalkan; tidak ada yang dikunci.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_cppt_kosong(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-cppt-gagal@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "CPT00000003").await?;

    app.post("/pelayanan/cppt")
        .acting_as(&pengguna)
        .json(json!({ "pendaftaran_id": pendaftaran.id }))
        .await
        .assert_ok();
    let id = app::modules::pelayanan::Cppt::query()
        .filter(app::modules::pelayanan::Cppt::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("cppt draf")
        .id;

    app.post(format!("/pelayanan/cppt/{id}/final"))
        .acting_as(&pengguna)
        .await
        .assert_status(422)
        .assert_json(json!({ "success": false }));
    let masih_draf = app::modules::pelayanan::Cppt::query()
        .filter(app::modules::pelayanan::Cppt::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("cppt draf");
    assert_eq!(masih_draf.status, "draf");

    Ok(())
}

/// Entri final terkunci: ubah ditolak, dan hanya DPJP yang dapat memverifikasi.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_cppt_final_terkunci(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-cppt-peringatan@example.com").await?;
    let lain = dukungan::siapkan("pelayanan-cppt-bukan-dpjp@example.com").await?;
    let pendaftaran = dukungan::buat_pendaftaran(&app, &pengguna, "CPT00000004").await?;
    jadikan_dpjp(pendaftaran.id, pengguna.id).await?;

    let isi = json!({ "pendaftaran_id": pendaftaran.id, "rencana": "kontrol 3 hari" });
    app.post("/pelayanan/cppt")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_ok();
    let id = app::modules::pelayanan::Cppt::query()
        .filter(app::modules::pelayanan::Cppt::pendaftaran_id.eq(pendaftaran.id))
        .first()
        .await?
        .expect("cppt tersimpan")
        .id;
    app.post(format!("/pelayanan/cppt/{id}/final"))
        .acting_as(&pengguna)
        .await
        .assert_ok();

    // Bukan DPJP tidak dapat memverifikasi.
    app.post(format!("/pelayanan/cppt/{id}/verifikasi"))
        .acting_as(&lain)
        .await
        .assert_status(422);
    // Ubah entri final ditolak.
    app.put(format!("/pelayanan/cppt/{id}"))
        .acting_as(&pengguna)
        .json(json!({ "pendaftaran_id": pendaftaran.id, "rencana": "diubah diam-diam" }))
        .await
        .assert_status(422);
    // DPJP sah dapat memverifikasi, dan verifikasi kedua ditolak.
    app.post(format!("/pelayanan/cppt/{id}/verifikasi"))
        .acting_as(&pengguna)
        .await
        .assert_ok()
        .assert_json(json!({ "success": true }));
    app.post(format!("/pelayanan/cppt/{id}/verifikasi"))
        .acting_as(&pengguna)
        .await
        .assert_status(422);

    Ok(())
}
