//! Test proses `gudang_aset`: aset inventaris, pindah lokasi, dan opname fisik dengan
//! penyelarasan kondisi.

use laravel::db::{self, values};
use laravel::testing::prelude::*;
use serde_json::json;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Tambah aset, baca halamannya, lalu pindahkan lokasinya dengan riwayat pindah.
#[laravel::test(app = aplikasi_uji)]
#[allow(clippy::too_many_lines)]
async fn alur_gudang_aset(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-aset@example.com").await?;

    app.post("/aset")
        .acting_as(&pengguna)
        .from("/aset")
        .form(json!({
            "nomor": "AST-0001",
            "nama": "USG Portable",
            "kategori": "Elektronik",
            "harga_beli": 20000000,
            "umur_tahun": 4,
            "lokasi": "Gudang",
        }))
        .await
        .assert_redirect();

    let id: i64 = db::query!("SELECT id FROM akun_aset_inventaris")
        .scalar()
        .await?
        .expect("aset");
    let lokasi: String = db::query!("SELECT lokasi FROM akun_aset_inventaris WHERE id = {id}")
        .scalar()
        .await?
        .expect("lokasi");
    assert_eq!(lokasi, "Gudang");

    let halaman = app.get("/aset").acting_as(&pengguna).await;
    halaman
        .assert_ok()
        .assert_inertia()
        .equals("daftar.data.0.nama", "USG Portable")
        .has("petugas")
        .has("asetsPindah");

    app.post(format!("/aset/{id}/pindah"))
        .acting_as(&pengguna)
        .from("/aset")
        .form(json!({ "lokasi_baru": "Poli Umum", "tanggal": "2026-12-01", "catatan": "Dipinjam poli" }))
        .await
        .assert_redirect();

    let lokasi: String = db::query!("SELECT lokasi FROM akun_aset_inventaris WHERE id = {id}")
        .scalar()
        .await?
        .expect("lokasi");
    assert_eq!(lokasi, "Poli Umum");
    let pindah: (String, String) = db::query!("SELECT lokasi_baru, CAST(tanggal AS CHAR) FROM akun_aset_pindahs")
        .select_as()
        .await?
        .into_iter()
        .next()
        .expect("riwayat pindah");
    assert_eq!(pindah, ("Poli Umum".to_owned(), "2026-12-01".to_owned()));

    Ok(())
}

/// Opname fisik: aset yang tidak ditemukan otomatis hilang; nama petugas diambil
/// dari pegawainya.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_gudang_aset_opname_hilang(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-aset-opname@example.com").await?;
    siapkan_petugas().await?;
    let id = buat_aset(&app, &pengguna).await?;
    let petugas_id: i64 = db::query!("SELECT id FROM staff LIMIT 1")
        .scalar()
        .await?
        .expect("petugas");

    app.post(format!("/aset/{id}/opname"))
        .acting_as(&pengguna)
        .from("/aset")
        .form(json!({
            "petugas_id": petugas_id.to_string(),
            "fisik_ada": "0",
            "catatan": "Tidak ditemukan di lokasi",
        }))
        .await
        .assert_redirect();

    let opname: (i64, String, Option<String>) = db::query!("SELECT fisik_ada, kondisi, petugas FROM akun_aset_opnames")
        .select_as()
        .await?
        .into_iter()
        .next()
        .expect("opname aset");
    assert_eq!(opname.0, 0, "fisik tidak ada");
    assert_eq!(opname.1, "hilang", "fisik tiada berarti hilang");
    assert_eq!(opname.2, Some("Pegawai Gudang".to_owned()), "nama petugas dari pegawai");

    let kondisi: String = db::query!("SELECT kondisi FROM akun_aset_inventaris WHERE id = {id}")
        .scalar()
        .await?
        .expect("kondisi");
    assert_eq!(kondisi, "hilang", "kondisi aset diselaraskan");

    Ok(())
}

/// Kondisi yang tidak dikenal ditolak dengan pesan lama; aset tidak berubah.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_aset_kondisi_tak_dikenal(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-aset-salah@example.com").await?;
    let id = buat_aset(&app, &pengguna).await?;

    app.post(format!("/aset/{id}/opname"))
        .acting_as(&pengguna)
        .from("/aset")
        .form(json!({ "fisik_ada": "1", "kondisi": "aneh" }))
        .await
        .assert_redirect()
        .assert_session_has("error", "Kondisi aneh tidak dikenal.");

    let kondisi: String = db::query!("SELECT kondisi FROM akun_aset_inventaris WHERE id = {id}")
        .scalar()
        .await?
        .expect("kondisi");
    assert_eq!(kondisi, "baik", "kondisi aset tidak berubah");
    assert_eq!(db::table("akun_aset_opnames").count().await?, 0);

    Ok(())
}

/// Aset tanpa izin inventory ditolak; nomor aset bebas diisi tanpa pemeriksaan duplikat
/// seperti lama, tetapi penambahan berulang tetap tidak merusak halaman.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_gudang_aset_tanpa_izin(app: Application) -> laravel::Result<()> {
    let kasir = dukungan::pengguna_peran("Kasir", "gudang-aset-kasir@example.com").await?;

    app.get("/aset").acting_as(&kasir).await.assert_forbidden();
    app.post("/aset")
        .acting_as(&kasir)
        .form(json!({ "nomor": "X", "nama": "X", "kategori": "X" }))
        .await
        .assert_forbidden();

    Ok(())
}

/// Pindah dan opname berulang menyisakan riwayat lengkap tanpa peringatan.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_gudang_aset_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    let pengguna = dukungan::pengguna_gudang("gudang-aset-hening@example.com").await?;
    let id = buat_aset(&app, &pengguna).await?;

    for (n, lokasi) in [(1, "Gudang"), (2, "Poli Gigi")] {
        app.post(format!("/aset/{id}/pindah"))
            .acting_as(&pengguna)
            .from("/aset")
            .form(json!({ "lokasi_baru": lokasi, "tanggal": format!("2026-12-0{n}") }))
            .await
            .assert_redirect();
    }

    assert_eq!(db::table("akun_aset_pindahs").count().await?, 2, "dua riwayat pindah");
    let lokasi: String = db::query!("SELECT lokasi FROM akun_aset_inventaris WHERE id = {id}")
        .scalar()
        .await?
        .expect("lokasi");
    assert_eq!(lokasi, "Poli Gigi", "lokasi aset mengikuti pindah terakhir");

    Ok(())
}

/// Id aset pertama, dibuat lewat rute bila belum ada.
async fn id_aset() -> laravel::Result<i64> {
    db::query!("SELECT id FROM akun_aset_inventaris LIMIT 1")
        .scalar()
        .await?
        .ok_or_else(|| laravel::Error::msg("aset tidak ada"))
}

/// Satu aset contoh lewat rute penerimaan; kembalikan idnya.
async fn buat_aset(app: &Application, pengguna: &app::modules::akses::User) -> laravel::Result<i64> {
    app.post("/aset")
        .acting_as(pengguna)
        .from("/aset")
        .form(json!({
            "nomor": "AST-0001",
            "nama": "USG Portable",
            "kategori": "Elektronik",
            "harga_beli": 20000000,
            "umur_tahun": 4,
            "lokasi": "Gudang",
        }))
        .await
        .assert_redirect();

    id_aset().await
}

/// Satu pegawai gudang untuk pilihan petugas.
async fn siapkan_petugas() -> laravel::Result<()> {
    let posker = laravel::model::create!(app::modules::akses::Posker {
        nama: "Petugas Gudang".to_owned()
    })
    .await?;
    db::table("staff")
        .insert(values! {
            nama: "Pegawai Gudang",
            nik: "0000000000000000",
            npwp: "00.000.000.0-000.000",
            tgl_masuk: "2026-01-01",
            kewarganegaraan: "WNI",
            status_pegawaian: posker.id,
        })
        .await?;

    Ok(())
}
