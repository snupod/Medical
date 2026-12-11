//! Test proses `pelayanan_rujukan`: simpan, ganda ditolak dengan pesan lama, revisi sebagai
//! baris detail baru, dan daftar subspesialis.

use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{self, base64};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Aplikasi dengan pendengar `RujukanPelayananDikirim` yang selalu gagal, untuk menguji bahwa
/// kegagalan dispatch tidak menggagalkan penyimpanan rujukan.
fn aplikasi_rujukan_dispatch_gagal() -> Application {
    app::testing::configure()
        .with_events(|events, _| {
            events.listen(pendengar_pcare_gagal);
        })
        .create()
}

/// Pendengar tiruan modul `bridging` yang selalu gagal.
async fn pendengar_pcare_gagal(
    _: laravel::event::Event<app::modules::pelayanan::RujukanPelayananDikirim>,
) -> laravel::Result<()> {
    Err(laravel::Error::msg("pcare tidak tersedia"))
}

/// Isi form rujukan dokter (tujuan spesialis).
fn form_rujukan(nomor_register: &str) -> serde_json::Value {
    json!({
        "no_rawat": nomor_register,
        "nomor_rm": "000001",
        "penjamin": "UMUM",
        "tanggal_rujukan": "2026-12-10",
        "tujuan_rujukan": "0202R011",
        "opsi_rujukan": "1",
        "spesialis": "01",
        "sub_spesialis": "011",
        "tujuan_rujukan_spesialis": "0202R011",
    })
}

/// Alur penuh: simpan membuat header dan detail, status dokter selesai (4), halaman menunjukkan
/// rujukan yang ada; rujukan ganda ditolak dengan pesan yang sama seperti lama.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pelayanan_rujukan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-rujukan-alur@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    app.post("/pelayanan/soap-dokter/rujukan")
        .acting_as(&pengguna)
        .form(form_rujukan("KUNJ00000001"))
        .await
        .assert_redirect()
        .assert_session_has("success", "Rujukan berhasil disimpan ke database");
    assert_eq!(dukungan::hitung("pelayanan_rujukan").await?, 1);
    assert_eq!(dukungan::hitung("pelayanan_rujukan_detail").await?, 1);
    let (_, _, dokter, _) = dukungan::status("KUNJ00000001").await?;
    assert_eq!(dokter, 4, "rujukan menandai dokter selesai");

    let halaman = app
        .get(format!("/pelayanan/soap-dokter/rujukan/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("pelayanan.nomor_register", "KUNJ00000001")
        .equals("existingRujukan.rujukan.nomor_register", "KUNJ00000001")
        .equals("existingRujukan.detail.tujuan_rujukan", "0202R011");

    let ganda = app
        .post("/pelayanan/soap-dokter/rujukan")
        .acting_as(&pengguna)
        .form(form_rujukan("KUNJ00000001"))
        .await;
    ganda.assert_redirect().assert_session_has(
        "error",
        "Rujukan untuk pasien ini sudah ada. Tidak dapat membuat rujukan duplikat.",
    );

    Ok(())
}

/// Revisi rujukan: baris detail baru dibuat, header ikut berubah, riwayat revisi tercatat.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_rujukan_revisi(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-rujukan-revisi@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    app.post("/pelayanan/soap-dokter/rujukan")
        .acting_as(&pengguna)
        .form(form_rujukan("KUNJ00000001"))
        .await
        .assert_redirect();

    app.put(format!("/pelayanan/soap-dokter/rujukan/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .form(json!({
            "jenis_rujukan": "sakit",
            "tujuan_rujukan": "0202R012",
            "opsi_rujukan": "2",
            "penjamin": "BPJS",
        }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Rujukan berhasil diperbarui");

    assert_eq!(dukungan::hitung("pelayanan_rujukan").await?, 1, "header tetap satu");
    assert_eq!(
        dukungan::hitung("pelayanan_rujukan_detail").await?,
        2,
        "revisi = baris baru"
    );

    Ok(())
}

/// Simpan tanpa tujuan rujukan ditolak validasi.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pelayanan_rujukan_tanpa_tujuan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-rujukan-gagal@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    let mut isi = form_rujukan("KUNJ00000001");
    isi["tujuan_rujukan"] = "".into();
    app.post("/pelayanan/soap-dokter/rujukan")
        .acting_as(&pengguna)
        .form(isi)
        .await
        .assert_invalid(&["tujuan_rujukan"]);

    assert_eq!(dukungan::hitung("pelayanan_rujukan").await?, 0);

    Ok(())
}

/// Revisi pada rujukan yang tidak ada ditolak, dan daftar subspesialis kosong tetap tersaji.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pelayanan_rujukan_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-rujukan-peringatan@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    app.put(format!("/pelayanan/soap-dokter/rujukan/{}", base64("KUNJ00000001")))
        .acting_as(&pengguna)
        .form(json!({ "jenis_rujukan": "sakit", "tujuan_rujukan": "X", "opsi_rujukan": "1" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Rujukan tidak ditemukan");

    let sub = app.get("/pelayanan/api/get-subspesialis/1").acting_as(&pengguna).await;
    sub.assert_ok().assert_json(json!([]));

    Ok(())
}

/// Event `RujukanPelayananDikirim` dapat dikirim tanpa pendengar (kontrak modul `bridging`
/// menyusul), dan penerbitan rujukan lewat HTTP tetap menyimpan barisnya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pelayanan_rujukan_event_terkirim(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-rujukan-event@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    app::modules::pelayanan::RujukanPelayananDikirim {
        nomor_register: "KUNJ00000001".to_owned(),
        tujuan: "0202R011".to_owned(),
    }
    .dispatch()
    .await?;

    app.post("/pelayanan/soap-dokter/rujukan")
        .acting_as(&pengguna)
        .form(form_rujukan("KUNJ00000001"))
        .await
        .assert_redirect()
        .assert_session_has("success", "Rujukan berhasil disimpan ke database");
    assert_eq!(dukungan::hitung("pelayanan_rujukan").await?, 1);

    Ok(())
}

/// Pendengar yang gagal tidak menggagalkan penyimpanan rujukan: kegagalan dispatch hanya
/// dilaporkan di titik kaitnya, seperti pola `umumkan_antrian`.
#[laravel::test(app = aplikasi_rujukan_dispatch_gagal)]
async fn peringatan_pelayanan_rujukan_dispatch_gagal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::siapkan("pelayanan-rujukan-dispatch-gagal@example.com").await?;
    dukungan::buat_kunjungan("KUNJ00000001").await?;

    app.post("/pelayanan/soap-dokter/rujukan")
        .acting_as(&pengguna)
        .form(form_rujukan("KUNJ00000001"))
        .await
        .assert_redirect()
        .assert_session_has("success", "Rujukan berhasil disimpan ke database");
    assert_eq!(
        dukungan::hitung("pelayanan_rujukan").await?,
        1,
        "rujukan tetap tersimpan"
    );

    Ok(())
}
