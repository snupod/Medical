//! Test proses `pasien_verifikasi`: melengkapi data pasien dan menentukan status verifikasinya.

use laravel::db;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan::{daftarkan, form_lengkap, lengkapi, pasien, siapkan, wilayah};

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Data lengkap menyimpan seluruh kolom (id data induk, kode wilayah dari nomor id, penjamin) dan
/// menandai pasien terverifikasi.
#[laravel::test(app = aplikasi_uji)]
async fn alur_pasien_verifikasi(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-verifikasi@example.com").await?;
    let wilayah = wilayah().await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;
    let mut isi = form_lengkap(&no_rm, &induk, &wilayah);
    isi["aktif_penjamin_3"] = json!("1");
    isi["penjamin_3"] = json!(induk.asuransi.to_string());
    isi["penjamin_3_info"] = json!("POL-0042");
    isi["kodeprovide"] = json!("-");

    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .from("/pasien")
        .form(isi)
        .await
        .assert_redirect()
        .assert_session_has("success", "Data pasien berhasil dilengkapi dan terverifikasi!");

    let budi = pasien(&no_rm).await?;
    assert_eq!(budi.verifikasi, Some(2));
    assert_eq!(budi.user_input.as_deref(), Some("Pegawai Admin"));
    assert_eq!(
        (budi.agama_id, budi.pendidikan_id, budi.pekerjaan_id),
        (Some(induk.agama), Some(induk.pendidikan), Some(induk.pekerjaan))
    );
    assert_eq!(
        (budi.suku_id, budi.bangsa_id, budi.bahasa_id),
        (Some(induk.suku), Some(induk.bangsa), Some(induk.bahasa))
    );
    assert_eq!(
        budi.desa_kode.as_deref(),
        Some("3215010001"),
        "nomor id desa menjadi kodenya"
    );
    assert_eq!(budi.provinsi_kode.as_deref(), Some("32"));
    assert_eq!(
        (budi.rt.as_deref(), budi.rw.as_deref()),
        (Some("003"), Some("005")),
        "nol di depan dipertahankan"
    );
    assert_eq!(budi.no_bpjs.as_deref(), Some("0001234567890"));
    assert_eq!(budi.kode_ihs.as_deref(), Some("1000123456789"));
    assert_eq!(budi.kodeprovide, None, "tanda hubung berarti kosong");
    assert_eq!(
        (budi.penjamin_3_asuransi_id, budi.penjamin_3_no.as_deref()),
        (Some(induk.asuransi), Some("POL-0042"))
    );
    assert_eq!(budi.penjamin_2_asuransi_id, None);

    Ok(())
}

/// Setelah data dilengkapi, halaman daftar menampilkan status terverifikasi beserta id data induk
/// dalam bentuk teks seperti lama, dan statistiknya ikut berubah.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_verifikasi_tampil_di_daftar(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-verifikasi-daftar@example.com").await?;
    let wilayah = wilayah().await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;
    lengkapi(&app, &pengguna, &induk, &wilayah, &no_rm).await?;

    let halaman = app.get("/pasien").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("pasiensData.data.0.verifikasi", 2)
        .equals("pasiensData.data.0.agama", induk.agama.to_string())
        .equals("pasienallold", 1)
        .equals("pasiennoverif", 0);

    Ok(())
}

/// Penjamin kedua ikut tersimpan bersama nomornya (R-18), dan yang tidak dicentang dikosongkan.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_verifikasi_penjamin_kedua(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-penjamin@example.com").await?;
    let wilayah = wilayah().await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;

    let mut isi = form_lengkap(&no_rm, &induk, &wilayah);
    isi["aktif_penjamin_2"] = json!("1");
    isi["penjamin_2"] = json!(induk.asuransi.to_string());
    isi["penjamin_2_info"] = json!("POL-0007");
    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .form(isi)
        .await
        .assert_redirect();

    let budi = pasien(&no_rm).await?;
    assert_eq!(budi.penjamin_2_asuransi_id, Some(induk.asuransi));
    assert_eq!(budi.penjamin_2_no.as_deref(), Some("POL-0007"));

    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .form(form_lengkap(&no_rm, &induk, &wilayah))
        .await
        .assert_redirect();
    let budi = pasien(&no_rm).await?;
    assert_eq!(
        (budi.penjamin_2_asuransi_id, budi.penjamin_2_no),
        (None, None),
        "tanpa centang ikut kosong"
    );

    Ok(())
}

/// Hanya field yang dikirim yang berubah: data lain tetap, status tetap belum lengkap sampai semua
/// data wajib terisi.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_verifikasi_sebagian(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-sebagian@example.com").await?;
    let wilayah = wilayah().await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;

    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .from("/pasien")
        .form(json!({ "nomor_rm": no_rm, "alamat": "Jl. Nusantara No. 7" }))
        .await
        .assert_redirect()
        .assert_session_has(
            "success",
            "Data pasien berhasil diperbarui, namun masih perlu dilengkapi!",
        );

    let budi = pasien(&no_rm).await?;
    assert_eq!(budi.alamat.as_deref(), Some("Jl. Nusantara No. 7"));
    assert_eq!(budi.nama, "Budi Santoso", "field yang tidak dikirim tidak berubah");
    assert_eq!(budi.verifikasi, Some(1));

    let mut hampir = form_lengkap(&no_rm, &induk, &wilayah);
    hampir["telepon"] = json!("");
    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .form(hampir)
        .await
        .assert_redirect()
        .assert_session_has(
            "success",
            "Data pasien berhasil diperbarui, namun masih perlu dilengkapi!",
        );
    assert_eq!(
        pasien(&no_rm).await?.verifikasi,
        Some(1),
        "telepon kosong: belum lengkap"
    );

    Ok(())
}

/// Foto baru menggantikan yang lama; berkas lamanya dihapus dari disk.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pasien_verifikasi_foto(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-foto-verifikasi@example.com").await?;
    let wilayah = wilayah().await?;
    let disk = laravel::storage::fake("pasien")?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;

    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .attach("profile_image", Attachment::fake_image("pertama.png", 80, 80))
        .form(form_lengkap(&no_rm, &induk, &wilayah))
        .await
        .assert_redirect();
    let pertama = pasien(&no_rm).await?.foto.expect("foto pertama");

    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .attach("profile_image", Attachment::fake_image("kedua.png", 80, 80))
        .form(form_lengkap(&no_rm, &induk, &wilayah))
        .await
        .assert_redirect();

    let kedua = pasien(&no_rm).await?.foto.expect("foto kedua");
    assert_ne!(pertama, kedua);
    disk.assert_exists(&kedua).await;
    disk.assert_missing(&pertama).await;

    Ok(())
}

/// Nomor rekam medis yang tidak ditemukan menjawab galat `msg`; dua endpoint lama yang tidak
/// dipakai halaman mana pun tidak tersedia (R-17).
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pasien_verifikasi_tidak_ada(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-tak-ada@example.com").await?;
    let wilayah = wilayah().await?;

    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .from("/pasien")
        .form(form_lengkap("999999", &induk, &wilayah))
        .await
        .assert_redirect_back_with_errors(&["msg"]);

    app.post("/pasien/update")
        .acting_as(&pengguna)
        .from("/pasien")
        .form(json!({}))
        .await
        .assert_not_found();
    app.post("/pasien/sinkron-bpjs")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": 1 }))
        .await
        .assert_not_found();

    Ok(())
}

/// Tanggal yang tidak sah, id data induk yang tidak ada, nama kosong, dan berkas yang bukan gambar
/// ditolak pada fieldnya.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pasien_verifikasi_masukan_tidak_sah(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-tak-sah@example.com").await?;
    let wilayah = wilayah().await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;

    let mut tanggal = form_lengkap(&no_rm, &induk, &wilayah);
    tanggal["tanggal_lahir"] = json!("2026-02-30");
    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .from("/pasien")
        .form(tanggal)
        .await
        .assert_redirect_back_with_errors(&["tanggal_lahir"]);

    let mut agama = form_lengkap(&no_rm, &induk, &wilayah);
    agama["agama"] = json!("9999");
    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .from("/pasien")
        .form(agama)
        .await
        .assert_redirect_back_with_errors(&["agama"]);

    // Nama kosong ditolak (lama: tersimpan kosong, karena `sometimes` menerima apa pun).
    let mut tanpa_nama = form_lengkap(&no_rm, &induk, &wilayah);
    tanpa_nama["nama"] = json!("");
    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .from("/pasien")
        .form(tanpa_nama)
        .await
        .assert_redirect_back_with_errors(&["nama"]);

    // Berkas yang bukan gambar ditolak (R-23: lama tersimpan apa adanya di disk publik).
    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .attach("profile_image", Attachment::fake("catatan.html", 10))
        .form(form_lengkap(&no_rm, &induk, &wilayah))
        .from("/pasien")
        .await
        .assert_redirect_back_with_errors(&["profile_image"]);

    assert_eq!(pasien(&no_rm).await?.verifikasi, Some(1));
    assert_eq!(pasien(&no_rm).await?.nama, "Budi Santoso");

    Ok(())
}

/// Peran tanpa `pasien.update` boleh melihat daftar tetapi tidak boleh melengkapi data.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pasien_verifikasi_tanpa_izin(app: Application) -> laravel::Result<()> {
    let (induk, _admin) = siapkan("pasien-verifikasi-izin@example.com").await?;
    let perawat = super::dukungan::pengguna_peran("Perawat", "pasien-verifikasi-perawat@example.com").await?;
    let wilayah = wilayah().await?;

    app.get("/pasien").acting_as(&perawat).await.assert_ok();
    app.post("/pasien/verifikasi")
        .acting_as(&perawat)
        .from("/pasien")
        .form(form_lengkap("000001", &induk, &wilayah))
        .await
        .assert_forbidden();

    Ok(())
}

/// Melengkapi data berulang tidak menyisakan peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pasien_verifikasi_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let (induk, pengguna) = siapkan("pasien-hening-verifikasi@example.com").await?;
    let wilayah = wilayah().await?;
    let no_rm = daftarkan(&app, &pengguna, &induk, "Budi Santoso", "3501").await?;

    for _ in 0..2 {
        app.post("/pasien/verifikasi")
            .acting_as(&pengguna)
            .form(form_lengkap(&no_rm, &induk, &wilayah))
            .await
            .assert_redirect();
    }
    assert_eq!(
        db::table("pasiens").filter(db::col("no_rm").eq(&no_rm)).count().await?,
        1
    );

    Ok(())
}
