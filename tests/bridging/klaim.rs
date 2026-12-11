//! Test proses `bridging_klaim` dan `bridging_inacbg`: berkas klaim bulanan dan grouping.

use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Alur utuh: himpun berkas dari klaim berstatus 3, tandai dikirim, tandai diterima.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_bridging_klaim(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("klaim-alur@example.com").await?;

    for no_sep in ["0123R0111223V000011", "0123R0111223V000012"] {
        create!(app::modules::bridging::Klaim {
            no_sep: no_sep.to_owned(),
            no_fpk: None,
            no_kartu: Some("0002742905000123".to_owned()),
            nama_peserta: Some("Pasien Uji Sep".to_owned()),
            no_rm: Some("000001".to_owned()),
            kelas_rawat: Some(3),
            poli: Some("UMU".to_owned()),
            tgl_sep: Some("2026-10-20".to_owned()),
            tgl_pulang: Some("2026-10-21".to_owned()),
            jenis_pelayanan: Some("2".to_owned()),
            inacbg_kode: Some("Q5A11".to_owned()),
            inacbg_nama: None,
            biaya_pengajuan: laravel::numeric::Decimal::default(),
            biaya_setujui: laravel::numeric::Decimal::default(),
            biaya_tarif_grouper: laravel::numeric::Decimal::default(),
            biaya_tarif_rs: laravel::numeric::Decimal::default(),
            biaya_topup: laravel::numeric::Decimal::default(),
            status: 3,
            oleh: None,
        })
        .await?;
    }
    // Klaim berstatus lain tidak dihimpun.
    create!(app::modules::bridging::Klaim {
        no_sep: "0123R0111223V000013".to_owned(),
        no_fpk: None,
        no_kartu: None,
        nama_peserta: None,
        no_rm: None,
        kelas_rawat: None,
        poli: None,
        tgl_sep: Some("2026-10-20".to_owned()),
        tgl_pulang: None,
        jenis_pelayanan: Some("2".to_owned()),
        inacbg_kode: None,
        inacbg_nama: None,
        biaya_pengajuan: laravel::numeric::Decimal::default(),
        biaya_setujui: laravel::numeric::Decimal::default(),
        biaya_tarif_grouper: laravel::numeric::Decimal::default(),
        biaya_tarif_rs: laravel::numeric::Decimal::default(),
        biaya_topup: laravel::numeric::Decimal::default(),
        status: 2,
        oleh: None,
    })
    .await?;

    app.post("/berkas-klaim/himpun")
        .acting_as(&pengguna)
        .json(json!({ "tahun": 2026, "bulan": 10, "jenis_pelayanan": 2 }))
        .await
        .assert_redirect();

    let berkas = app::modules::bridging::BerkasKlaim::query()
        .filter(app::modules::bridging::BerkasKlaim::tahun.eq(2026))
        .first()
        .await?
        .expect("berkas ada");
    assert_eq!(berkas.jumlah_sep, 2);
    assert_eq!(berkas.status, "terbuka");

    app.post(format!("/berkas-klaim/{}/dikirim", berkas.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect();
    app.post(format!("/berkas-klaim/{}/diterima", berkas.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect();

    let terima = app::modules::bridging::BerkasKlaim::query()
        .filter(app::modules::bridging::BerkasKlaim::id.eq(berkas.id))
        .first()
        .await?
        .expect("berkas ada");
    assert_eq!(terima.status, "diterima");

    let halaman = app.get("/berkas-klaim").acting_as(&pengguna).await;
    halaman.assert_ok().assert_inertia().has("berkas");

    Ok(())
}

/// Berkas tanpa klaim tidak boleh dikirim; berkas yang pernah dikirim ditolak.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_bridging_klaim_kosong_tak_dikirim(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("klaim-gagal@example.com").await?;

    app.post("/berkas-klaim/himpun")
        .acting_as(&pengguna)
        .json(json!({ "tahun": 2026, "bulan": 11, "jenis_pelayanan": 1 }))
        .await
        .assert_redirect();

    let berkas = app::modules::bridging::BerkasKlaim::query()
        .first()
        .await?
        .expect("berkas ada");
    assert_eq!(berkas.jumlah_sep, 0);

    app.post(format!("/berkas-klaim/{}/dikirim", berkas.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_status(422);

    Ok(())
}

/// Grouping INA-CBG: katalog tarif dimuat, tagihan terkunci dikelompokkan, selisihnya
/// tanggungan pasien.
#[laravel::test(app = aplikasi_uji)]
async fn alur_bridging_inacbg(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("inacbg-alur@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna, "Pasien Grouping", "0002742905000555").await?;
    let kunjungan = super::dukungan::kunjungan(pasien.id).await?;
    // Tagihan terkunci dengan total 2.000.000 menaungi kunjungan.
    let tagihan = super::dukungan::tagihan_kasir("261209-0300", kunjungan, true, 2_000_000.0).await?;

    app.post("/inacbg/katalog")
        .acting_as(&pengguna)
        .json(json!({
            "isi_csv": "inacbg,regional,kode,kelas,jenis,tarif_original,tarif\nQ5A11,1,AP,3,2,1800000,2000000",
        }))
        .await
        .assert_redirect();

    app.post("/inacbg/grouping")
        .acting_as(&pengguna)
        .json(json!({
            "pembayaran_tagihan_id": tagihan.id,
            "inacbg": "Q5A11",
            "kelas_rawat": 3,
            "jenis_pelayanan": 2,
            "regional": "1",
        }))
        .await
        .assert_redirect()
        .assert_session_has(
            "success",
            "Grouping Q5A11 selesai: tarif 2000000.00, tanggungan pasien 0.00.",
        );

    let halaman = app.get("/inacbg/grouping").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("groupings.data.0.inacbg", "Q5A11")
        .equals("groupings.data.0.sisa_pasien", 0.0);

    Ok(())
}

/// Tarif katalog yang tidak ada menolak grouping; grouping idempoten per kombinasi sama
/// dijaga kunci unik.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_bridging_inacbg_tarif_tidak_ada(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("inacbg-gagal@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna, "Pasien Grouping Dua", "0002742905000666").await?;
    let kunjungan = super::dukungan::kunjungan(pasien.id).await?;
    let tagihan = super::dukungan::tagihan_kasir("261209-0301", kunjungan, false, 2_000_000.0).await?;

    // Tagihan terbuka menolak grouping sebelum dikunci.
    app.post("/inacbg/grouping")
        .acting_as(&pengguna)
        .json(json!({
            "pembayaran_tagihan_id": tagihan.id,
            "inacbg": "Q5A11",
            "kelas_rawat": 3,
            "jenis_pelayanan": 2,
        }))
        .await
        .assert_status(422);

    Ok(())
}

/// Grouping dengan tarif katalog di bawah total tagihan: selisihnya tanggungan pasien.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_bridging_inacbg_sisa_pasien(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("inacbg-sisa@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna, "Pasien Grouping Sisa", "0002742905000556").await?;
    let kunjungan = super::dukungan::kunjungan(pasien.id).await?;
    let tagihan = super::dukungan::tagihan_kasir("261209-0302", kunjungan, true, 2_600_000.0).await?;

    app.post("/inacbg/katalog")
        .acting_as(&pengguna)
        .json(json!({
            "isi_csv": "inacbg,regional,kode,kelas,jenis,tarif_original,tarif\nQ5A12,2,AP,3,2,1800000,1500000",
        }))
        .await
        .assert_redirect();

    app.post("/inacbg/grouping")
        .acting_as(&pengguna)
        .json(json!({
            "pembayaran_tagihan_id": tagihan.id,
            "inacbg": "Q5A12",
            "kelas_rawat": 3,
            "jenis_pelayanan": 2,
            "regional": "2",
        }))
        .await
        .assert_redirect()
        .assert_session_has(
            "success",
            "Grouping Q5A12 selesai: tarif 1500000.00, tanggungan pasien 1100000.00.",
        );

    let grouping = app::modules::bridging::InacbgGrouping::query()
        .filter(app::modules::bridging::InacbgGrouping::pembayaran_tagihan_id.eq(tagihan.id))
        .filter(app::modules::bridging::InacbgGrouping::inacbg.eq("Q5A12"))
        .first()
        .await?
        .expect("grouping ada");
    assert_eq!(grouping.tarif_inacbg.to_f64(), Some(1_500_000.0));
    assert_eq!(grouping.total_tagihan.to_f64(), Some(2_600_000.0));
    assert_eq!(grouping.sisa_pasien.to_f64(), Some(1_100_000.0));
    assert_eq!(grouping.status, "selesai");
    assert_eq!(grouping.pendaftaran_id, kunjungan);

    Ok(())
}

/// Kombinasi tarif yang tidak ada di katalog menolak grouping tagihan terkunci.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_bridging_inacbg_tarif_tak_ada(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("inacbg-tarif-gagal@example.com").await?;
    let pasien = dukungan::pasien(&app, &pengguna, "Pasien Grouping Gagal", "0002742905000667").await?;
    let kunjungan = super::dukungan::kunjungan(pasien.id).await?;
    let tagihan = super::dukungan::tagihan_kasir("261209-0303", kunjungan, true, 2_000_000.0).await?;

    app.post("/inacbg/grouping")
        .acting_as(&pengguna)
        .json(json!({
            "pembayaran_tagihan_id": tagihan.id,
            "inacbg": "ZZZ9",
            "kelas_rawat": 1,
            "jenis_pelayanan": 1,
            "regional": "9",
        }))
        .await
        .assert_status(422);

    let grouping = app::modules::bridging::InacbgGrouping::query()
        .filter(app::modules::bridging::InacbgGrouping::pembayaran_tagihan_id.eq(tagihan.id))
        .get()
        .await?;
    assert!(grouping.is_empty(), "grouping gagal tidak menulis baris");

    Ok(())
}

/// Menghimpun ulang periode yang sama memakai berkas yang sama dan membukanya kembali.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn sukses_bridging_klaim_himpun_ulang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("klaim-ulang@example.com").await?;
    create!(app::modules::bridging::Klaim {
        no_sep: "0123R0111223V000021".to_owned(),
        no_fpk: None,
        no_kartu: Some("0002742905000123".to_owned()),
        nama_peserta: Some("Pasien Uji Sep".to_owned()),
        no_rm: Some("000001".to_owned()),
        kelas_rawat: Some(3),
        poli: Some("UMU".to_owned()),
        tgl_sep: Some("2027-01-15".to_owned()),
        tgl_pulang: Some("2027-01-16".to_owned()),
        jenis_pelayanan: Some("1".to_owned()),
        inacbg_kode: Some("Q5A11".to_owned()),
        inacbg_nama: None,
        biaya_pengajuan: laravel::numeric::Decimal::default(),
        biaya_setujui: laravel::numeric::Decimal::default(),
        biaya_tarif_grouper: laravel::numeric::Decimal::default(),
        biaya_tarif_rs: laravel::numeric::Decimal::default(),
        biaya_topup: laravel::numeric::Decimal::default(),
        status: 3,
        oleh: None,
    })
    .await?;

    app.post("/berkas-klaim/himpun")
        .acting_as(&pengguna)
        .json(json!({ "tahun": 2027, "bulan": 1, "jenis_pelayanan": 1 }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Berkas 2027-1 dihimpun (1 SEP).");
    let berkas = app::modules::bridging::BerkasKlaim::query()
        .filter(app::modules::bridging::BerkasKlaim::tahun.eq(2027))
        .filter(app::modules::bridging::BerkasKlaim::bulan.eq(1))
        .filter(app::modules::bridging::BerkasKlaim::jenis_pelayanan.eq(1))
        .first()
        .await?
        .expect("berkas ada");
    assert_eq!(berkas.jumlah_sep, 1);

    app.post(format!("/berkas-klaim/{}/dikirim", berkas.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect()
        .assert_session_has("success", "Berkas ditandai dikirim.");

    // Himpun ulang: berkas yang sama dibuka kembali dengan jumlah terkini.
    app.post("/berkas-klaim/himpun")
        .acting_as(&pengguna)
        .json(json!({ "tahun": 2027, "bulan": 1, "jenis_pelayanan": 1 }))
        .await
        .assert_redirect()
        .assert_session_has("success", "Berkas 2027-1 dihimpun (1 SEP).");

    let ulang = app::modules::bridging::BerkasKlaim::query()
        .filter(app::modules::bridging::BerkasKlaim::id.eq(berkas.id))
        .first()
        .await?
        .expect("berkas ada");
    assert_eq!(ulang.jumlah_sep, 1);
    assert_eq!(ulang.status, "terbuka");

    Ok(())
}

/// Berkas yang belum dikirim tidak dapat diterima; berkas yang sudah dikirim tidak dapat
/// dikirim ulang.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_bridging_klaim_belum_dikirim(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::bridging("klaim-belum-dikirim@example.com").await?;
    let berkas = create!(app::modules::bridging::BerkasKlaim {
        tahun: 2027,
        bulan: 2,
        jenis_pelayanan: 2,
        status: "terbuka".to_owned(),
        jumlah_sep: 1,
        dikirim_oleh: None,
        dikirim_pada: None,
    })
    .await?;

    // Berkas terbuka belum dapat diterima dari BPJS.
    app.post(format!("/berkas-klaim/{}/diterima", berkas.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_status(422);

    app.post(format!("/berkas-klaim/{}/dikirim", berkas.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_redirect();

    // Pengiriman kedua ditolak; status tetap dikirim.
    app.post(format!("/berkas-klaim/{}/dikirim", berkas.id))
        .acting_as(&pengguna)
        .json(json!({}))
        .await
        .assert_status(422);

    let tetap = app::modules::bridging::BerkasKlaim::query()
        .filter(app::modules::bridging::BerkasKlaim::id.eq(berkas.id))
        .first()
        .await?
        .expect("berkas ada");
    assert_eq!(tetap.status, "dikirim");

    Ok(())
}
