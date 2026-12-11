//! Test aksi konsol pemantauan kesehatan: fungsi `app::console::kesehatan::periksa` dipanggil
//! langsung, tanpa menjalankan `schedule:run` maupun binari. Hasil per komponen kini ikut
//! tersimpan pada `bridging_kesehatans`, jadi barisnya juga diverifikasi.

use laravel::testing::prelude::*;

use super::dukungan;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

/// Hasil kesehatan tersimpan, terbaru dahulu.
async fn kesehatan_terbatis(batis: u64) -> laravel::Result<Vec<app::modules::bridging::KesehatanBridging>> {
    app::modules::bridging::KesehatanBridging::query()
        .order_by(app::modules::bridging::KesehatanBridging::id.desc())
        .limit(batis)
        .get()
        .await
}

/// Alur utuh: infrastruktur uji sehat, jejak gagal terbaca terbaru dahulu, jejak sukses
/// tidak ikut dilaporkan, dan hasilnya tersimpan satu baris per komponen (terbaru dahulu).
#[laravel::test(app = aplikasi_uji)]
async fn alur_pemantauan_kesehatan(_app: Application) -> laravel::Result<()> {
    dukungan::bridging("pemantauan-alur@example.com").await?;
    dukungan::jejak(
        "bpjs-vclaim",
        "https://vclaim-uji.example.com/SEP/2.0/insert",
        Some(200),
    )
    .await?;
    dukungan::jejak("satusehat", "https://api-satusehat-stg.example.com/fhir", Some(500)).await?;
    dukungan::jejak("bpjs-antrean-pcare", "antrean/panggil", Some(0)).await?;

    let laporan = app::console::kesehatan::periksa().await?;

    assert!(laporan.database_ok, "database uji hidup");
    assert!(laporan.cache_ok, "cache uji tulis-baca");
    assert!(
        laporan.antrean_pending.is_some() || !laporan.antrean_pesan.is_empty(),
        "panjang antrean dilaporkan atau dijelaskan"
    );
    assert!(laporan.sehat(), "infrastruktur sehat walau ada jejak gagal");

    // Jejak gagal: kode 500 dan 0 masuk, kode 200 tidak; urut terbaru dahulu.
    let endpoint: Vec<&str> = laporan
        .jejak_gagal
        .iter()
        .map(|b| b.endpoint.as_deref().unwrap_or(""))
        .collect();
    assert_eq!(
        endpoint,
        ["antrean/panggil", "https://api-satusehat-stg.example.com/fhir"]
    );

    // Hasil kini tersimpan: satu baris per komponen, jejak-bridging ditulis paling akhir.
    let baris = kesehatan_terbatis(4).await?;
    let sistem: Vec<&str> = baris.iter().map(|b| b.sistem.as_str()).collect();
    assert_eq!(sistem, ["jejak-bridging", "antrean", "cache", "database"]);
    // Infrastruktur terhubung; komponen jejak tercatat terputus karena dua jejak gagal
    // yang baru dibuat test ini (pola yang sama dengan uji jejak gagal tersimpan).
    assert!(
        baris[1..].iter().all(|b| b.status == "terhubung"),
        "komponen infrastruktur terhubung: {baris:?}"
    );
    assert_eq!(baris[0].status, "terputus", "jejak gagal tercatat terputus: {baris:?}");
    assert!(
        baris[0]
            .pesan
            .as_deref()
            .is_some_and(|p| p.contains("jejak gagal terakhir")),
        "pesan jejak menghitung kegagalan: {baris:?}"
    );
    assert!(
        baris.iter().all(|b| b.diperiksa_pada.is_some()),
        "waktu pemeriksaan terisi"
    );

    Ok(())
}

/// Hasil periksa yang berulang selalu menambah baris baru per komponen — status terakhir per
/// komponen dibaca dari baris terbarunya, persis pola dasbor lama.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pemantauan_kesehatan_hasil_tersimpan(_app: Application) -> laravel::Result<()> {
    dukungan::bridging("pemantauan-tersimpan@example.com").await?;

    app::console::kesehatan::periksa().await?;
    app::console::kesehatan::periksa().await?;

    let baris = kesehatan_terbatis(8).await?;
    let sistem: Vec<&str> = baris.iter().map(|b| b.sistem.as_str()).collect();
    assert_eq!(
        sistem,
        [
            "jejak-bridging",
            "antrean",
            "cache",
            "database",
            "jejak-bridging",
            "antrean",
            "cache",
            "database"
        ],
        "dua putaran pemeriksaan menulis delapan baris berurutan"
    );

    Ok(())
}

/// Jejak tanpa kode (galat transport) dan HTTP 4xx juga dianggap gagal; yang sukses tidak.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_pemantauan_kesehatan_jejak_gagal_tersaring(_app: Application) -> laravel::Result<()> {
    dukungan::jejak("bpjs-vclaim", "tanpa-kode", None).await?;
    dukungan::jejak("bpjs-vclaim", "empat-ratus", Some(404)).await?;
    dukungan::jejak("bpjs-vclaim", "dua-ratus", Some(201)).await?;

    let laporan = app::console::kesehatan::periksa().await?;
    let endpoint: Vec<&str> = laporan
        .jejak_gagal
        .iter()
        .map(|b| b.endpoint.as_deref().unwrap_or(""))
        .collect();

    assert_eq!(endpoint, ["empat-ratus", "tanpa-kode"], "urut terbaru dahulu");

    Ok(())
}

/// Jejak sukses tidak pernah dilaporkan sebagai gagal.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_pemantauan_kesehatan_tanpa_gagal(_app: Application) -> laravel::Result<()> {
    dukungan::jejak("satusehat", "sukses-saja", Some(200)).await?;

    let laporan = app::console::kesehatan::periksa().await?;
    assert!(laporan.jejak_gagal.is_empty(), "jejak sukses bukan kegagalan");

    Ok(())
}

/// Tanpa jejak sama sekali: pemeriksaan tetap sehat dan daftar gagalnya kosong.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pemantauan_kesehatan_tanpa_jejak(_app: Application) -> laravel::Result<()> {
    let laporan = app::console::kesehatan::periksa().await?;

    assert!(laporan.jejak_gagal.is_empty());
    assert!(laporan.database_ok);
    assert!(laporan.cache_ok);

    Ok(())
}

/// Jejak gagal tidak menjadikan aplikasi sakit, tetapi baris komponennya tercatat `terputus`
/// dengan banyaknya kegagalan — bahan tinjauan dasbor, persis penilaian lama.
#[laravel::test(app = aplikasi_uji)]
async fn peringatan_pemantauan_kesehatan_jejak_gagal_tersimpan(_app: Application) -> laravel::Result<()> {
    dukungan::bridging("pemantauan-jejak-gagal@example.com").await?;
    dukungan::jejak("bpjs-antrean-pcare", "antrean/panggil", Some(503)).await?;

    let laporan = app::console::kesehatan::periksa().await?;
    assert!(laporan.sehat(), "infrastruktur sehat walau jejak gagal ada");

    let terakhir = kesehatan_terbatis(1).await?.pop().expect("baris terakhir ada");
    assert_eq!(terakhir.sistem, "jejak-bridging");
    assert_eq!(terakhir.status, "terputus");
    assert!(
        terakhir.pesan.as_deref().is_some_and(|p| p.contains("1 jejak gagal")),
        "pesan menghitung kegagalan: {terakhir:?}"
    );

    Ok(())
}
