//! Test proses `bridging_sep`: terbit, ubah, hapus lunak, dan pengiriman ke VClaim.

use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: terbit dari pasien (identitas mengikuti), ubah, kirim tanpa kredensial menjadi
/// menunggu, lalu hapus lunak.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_bridging_sep(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("sep-alur@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna, "Pasien Uji Sep", "0002742905000123").await?;

    app.post("/sep")
        .acting_as(&pengguna)
        .json(json!({
            "pasien_id": pasien.id,
            "no_sep": "0123R0111223V000001",
            "no_kartu": "0002742905000123",
            "nama_pasien": "Nama Awal",
            "tanggal_sep": "2026-12-09",
            "jenis_pelayanan": "rajal",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "SEP berhasil diterbitkan.");

    let sep = dukungan::sep_by_no("0123R0111223V000001").await?;
    // Identitas pasien melengkapi form bila dipilih.
    assert_eq!(sep.nama_pasien, "Pasien Uji Sep");
    assert_eq!(sep.no_rm.as_deref(), Some("000001"));
    assert_eq!(sep.status, "terbit");
    assert_eq!(sep.status_bridging, "menunggu");

    app.put(format!("/sep/{}", sep.id))
        .acting_as(&pengguna)
        .json(json!({
            "no_sep": "0123R0111223V000001",
            "no_kartu": "0002742905000123",
            "nama_pasien": "Pasien Uji Sep",
            "tanggal_sep": "2026-12-09",
            "jenis_pelayanan": "rajal",
            "kode_diagnosa": "A06",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "SEP diperbarui.");

    // Tanpa kredensial, kirim berhenti pada status menunggu.
    app.post(format!("/sep/{}/kirim", sep.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect()
        .assert_session_has(
            "success",
            "Kredensial BPJS belum dikonfigurasi; SEP tersimpan menunggu kirim.",
        );

    app.delete(format!("/sep/{}", sep.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect()
        .assert_session_has("success", "SEP dihapus.");

    let hapus = dukungan::sep_by_no("0123R0111223V000001").await?;
    assert_eq!(hapus.status, "hapus");

    Ok(())
}

/// Kirim SEP ke VClaim tiruan yang menjawab sukses: status bridging menjadi sukses.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::await_holding_lock)]
async fn sukses_bridging_sep_kirim(app: Application) -> laravel::Result<()> {
    let _kunci_env = super::dukungan::KUNCI_ENV.lock().expect("kunci env bridging");
    create!(app::modules::pengaturan::SetBpjs {
        kpfk: "0123R011".to_owned(),
        consid: "consid-uji".to_owned(),
        username: String::new(),
        password: String::new(),
        secret_key: "secret-uji".to_owned(),
        user_key: "userkey-uji".to_owned(),
        user_mjkn: None,
        password_mjkn: None,
        kedeputian_wilayah: None,
        kantor_cabang: None,
    })
    .await?;
    unsafe { std::env::set_var("BPJS_VCLAIM_URL", "https://vclaim-sep.example.com") };
    let http = client::fake().with(
        "vclaim-sep.example.com/SEP/*",
        json!({ "metaData": { "code": "200", "message": "OK" }, "response": {} }),
    );

    let pengguna = dukungan::bridging("sep-kirim-sukses@example.com").await?;
    let sep = dukungan::sep("0123R0111223V000004", None, "terbit", "menunggu").await?;

    app.post(format!("/sep/{}/kirim", sep.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect()
        .assert_session_has("success", "SEP terkirim ke BPJS.");
    http.assert_sent_count(1);

    let terkirim = dukungan::sep_by_no("0123R0111223V000004").await?;
    assert_eq!(terkirim.status_bridging, "sukses");

    Ok(())
}

/// Nomor SEP ganda ditolak dengan pesan persis aplikasi lama.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_bridging_sep_nomor_ganda(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("sep-ganda@example.com").await?;
    dukungan::sep("0123R0111223V000002", None, "terbit", "menunggu").await?;

    app.post("/sep")
        .acting_as(&pengguna)
        .json(json!({
            "no_sep": "0123R0111223V000002",
            "no_kartu": "0002742905000123",
            "nama_pasien": "Pasien Uji Sep",
            "tanggal_sep": "2026-12-09",
            "jenis_pelayanan": "rajal",
        }))
        .await
        .assert_redirect()
        .assert_session_has("error", "No. SEP sudah terbit dan tidak dapat diterbitkan ulang.");

    Ok(())
}

/// Perbarui SEP berstatus hapus ditolak; halaman tanpa izin ditolak 403.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_bridging_sep_status_hapus(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("sep-hapus@example.com").await?;
    let sep = dukungan::sep("0123R0111223V000003", None, "hapus", "menunggu").await?;

    app.put(format!("/sep/{}", sep.id))
        .acting_as(&pengguna)
        .json(json!({
            "no_sep": "0123R0111223V000003",
            "no_kartu": "0002742905000123",
            "nama_pasien": "Pasien Uji Sep",
            "tanggal_sep": "2026-12-09",
            "jenis_pelayanan": "rajal",
        }))
        .await
        .assert_redirect()
        .assert_session_has("error", "SEP berstatus hapus dan tidak dapat diubah.");

    let tanpa_izin = dukungan::tanpa_peran("sep-tanpa-izin@example.com").await?;
    app.get("/sep").acting_as(&tanpa_izin).await.assert_forbidden();

    Ok(())
}
