//! Handler modul `pelayanan`: menerjemahkan HTTP menjadi panggilan aksi. Path, halaman, prop,
//! dan balasannya sama dengan aplikasi lama (`pelayanan.*` di `routes/web.php`, `/api/pelayanan/*`
//! di `routes/api.php`, `visite.*`).

use base64::Engine;
use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::kernel::pelaku::Pelaku;
use crate::modules::akses::{User, can, pastikan_modul};
use crate::modules::pendaftaran::Pendaftaran;

use super::{kunjungan, permintaan, rujukan, so_perawat, soap, soap_bidan, soap_dokter, visite};

/// Dasbor kunjungan hari ini.
pub async fn dasbor(_pengguna: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<kunjungan::Saringan>().await?;
    let daftar = kunjungan::halaman(&saringan, &kunjungan::Batasan::default()).await?;

    let mut props: Props = props! {};
    props.insert("pelayananData".to_owned(), nilai(&daftar));
    props.insert(
        "filters".to_owned(),
        json!({ "search": saringan.search.clone().unwrap_or_default(), "per_page": saringan.per_page.map(u64::from).unwrap_or(kunjungan::BARIS_PER_HALAMAN) }),
    );

    Ok(inertia::render("module/pelayanan/index", props))
}

/// Daftar SO perawat.
pub async fn so_perawat_daftar(_pengguna: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<kunjungan::Saringan>().await?;
    let daftar = so_perawat::halaman(&saringan).await?;

    let mut props: Props = props! {};
    props.insert("pelayananData".to_owned(), nilai(&daftar));
    props.insert("pelayanans".to_owned(), nilai(&daftar.items()));
    props.insert(
        "filters".to_owned(),
        json!({ "search": saringan.search.clone().unwrap_or_default(), "per_page": saringan.per_page.map(u64::from).unwrap_or(kunjungan::BARIS_PER_HALAMAN) }),
    );

    Ok(inertia::render("module/pelayanan/so-perawat/index", props))
}

/// Halaman pemeriksaan perawat (create maupun edit); kunjungan yang tidak ada kembali ke daftar.
pub async fn so_perawat_periksa(Params(norawat): Params<String>, request: Request) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    let saringan_mode = request.query::<so_perawat::SaringanMode>().await?;
    let Some(isi) = so_perawat::pemeriksaan(&nomor, saringan_mode.mode).await? else {
        return Ok(kembali_daftar_so("Data pasien tidak ditemukan").into_response());
    };

    let mut props: Props = props! {};
    props.insert("pelayanan".to_owned(), nilai(&isi.pelayanan));
    props.insert("so_perawat".to_owned(), nilai(&isi.so_perawat));
    props.insert("norawat".to_owned(), json!(isi.norawat));
    props.insert("pendaftaran_id".to_owned(), json!(pendaftaran_id(&isi.norawat).await?));
    props.insert("mode".to_owned(), json!(isi.mode));
    // Master GCS dan alergi dari modul `master`; halaman perawat tidak memakai HTT (sudah
    // dihilangkan frontend lama).
    props.insert("gcs_eye".to_owned(), isi.gcs_eye);
    props.insert("gcs_verbal".to_owned(), isi.gcs_verbal);
    props.insert("gcs_motorik".to_owned(), isi.gcs_motorik);
    props.insert("gcs_kesadaran".to_owned(), isi.gcs_kesadaran);
    props.insert("alergi_data".to_owned(), isi.alergi_data);

    Ok(inertia::render("module/pelayanan/so-perawat/pemeriksaan", props).into_response())
}

/// Simpan SO perawat.
pub async fn so_perawat_simpan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<so_perawat::Masukan>,
) -> laravel::Result<Redirect> {
    so_perawat::simpan(&pengguna, input).await?;

    Ok(kembali_daftar_so("SO Perawat berhasil disimpan"))
}

/// Perbarui SO perawat `norawat`.
pub async fn so_perawat_perbarui(
    pengguna: Authenticated<User>,
    Params(norawat): Params<String>,
    Valid(input): Valid<so_perawat::Masukan>,
) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    match so_perawat::perbarui(&pengguna, &nomor, input).await {
        Ok(()) => Ok(kembali_daftar_so("SO Perawat berhasil diperbarui").into_response()),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string()).into_response()),
    }
}

/// Pasien hadir untuk pemeriksaan perawat (API `/api/pelayanan/hadir`).
pub async fn so_perawat_hadir(Params(norawat): Params<String>) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    match so_perawat::hadir(&nomor).await {
        Ok(()) => Ok(
            Json(json!({ "success": true, "message": "Status pasien berhasil diupdate ke hadir perawat" }))
                .into_response(),
        ),
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(404)),
    }
}

/// Daftar SOAP dokter.
pub async fn soap_dokter_daftar(pengguna: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<kunjungan::Saringan>().await?;
    let daftar = soap_dokter::halaman(&saringan, &pengguna).await?;

    let mut props: Props = props! {};
    props.insert("pelayananData".to_owned(), nilai(&daftar));
    props.insert(
        "filters".to_owned(),
        json!({ "search": saringan.search.clone().unwrap_or_default(), "per_page": saringan.per_page.map(u64::from).unwrap_or(kunjungan::BARIS_PER_HALAMAN) }),
    );

    Ok(inertia::render("module/pelayanan/soap-dokter/index", props))
}

/// Halaman pemeriksaan dokter; tahap daftar/perawat yang belum selesai kembali ke daftar.
pub async fn soap_dokter_periksa(Params(norawat): Params<String>) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    let Some(isi) = soap_dokter::pemeriksaan(&nomor).await? else {
        return Ok(kembali_daftar_soap_dokter("Tahap sebelumnya belum selesai (pendaftaran/perawat)").into_response());
    };

    let mut props: Props = props! {};
    props.insert("pelayanan".to_owned(), nilai(&isi.pelayanan));
    props.insert("soap_dokter".to_owned(), nilai(&isi.soap_dokter));
    props.insert("so_perawat".to_owned(), nilai(&isi.so_perawat));
    props.insert("existing_diet_data".to_owned(), nilai(&isi.existing_diet_data));
    props.insert("saved_icd10".to_owned(), json!(isi.saved_icd10));
    props.insert("saved_icd9".to_owned(), json!(isi.saved_icd9));
    props.insert("tindakan_list_saved".to_owned(), json!(isi.tindakan_list_saved));
    props.insert("obat_saved".to_owned(), nilai(&isi.obat_saved));
    props.insert(
        "existing_odontogram_data".to_owned(),
        nilai(&isi.existing_odontogram_data),
    );
    props.insert("norawat".to_owned(), json!(isi.norawat));
    props.insert("pendaftaran_id".to_owned(), json!(pendaftaran_id(&isi.norawat).await?));
    // Master dropdown dari modul `master`: ICD, GCS, alergi, tindakan, diet, HTT, dan
    // penggunaan obat.
    props.insert("icd10".to_owned(), isi.icd10);
    props.insert("icd9".to_owned(), isi.icd9);
    props.insert("gcs_eye".to_owned(), isi.gcs["gcs_eye"].clone());
    props.insert("gcs_verbal".to_owned(), isi.gcs["gcs_verbal"].clone());
    props.insert("gcs_motorik".to_owned(), isi.gcs["gcs_motorik"].clone());
    props.insert("gcs_kesadaran".to_owned(), isi.gcs["gcs_kesadaran"].clone());
    props.insert("alergi_data".to_owned(), isi.alergi_data);
    props.insert("tindakan".to_owned(), isi.tindakan);
    props.insert("jenis_diet".to_owned(), isi.jenis_diet);
    props.insert("makanan".to_owned(), isi.makanan);
    props.insert("htt_pemeriksaan".to_owned(), isi.htt_pemeriksaan);
    props.insert("penggunaan_obat".to_owned(), isi.penggunaan_obat);

    Ok(inertia::render("module/pelayanan/soap-dokter/pemeriksaan", props).into_response())
}

/// Simpan SOAP dokter.
pub async fn soap_dokter_simpan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<soap::Masukan>,
) -> laravel::Result<Redirect> {
    soap_dokter::simpan(&pengguna, input).await?;

    Ok(kembali_daftar_soap_dokter("SOAP Dokter berhasil disimpan"))
}

/// Perbarui SOAP dokter `norawat`.
pub async fn soap_dokter_perbarui(
    pengguna: Authenticated<User>,
    Params(norawat): Params<String>,
    Valid(input): Valid<soap::Masukan>,
) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    match soap_dokter::perbarui(&pengguna, &nomor, input).await {
        Ok(()) => Ok(kembali_daftar_soap_dokter("SOAP Dokter berhasil diperbarui").into_response()),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string()).into_response()),
    }
}

/// Dokter menyelesaikan kunjungan (API `/api/pelayanan/selesai-dokter`).
pub async fn selesai_dokter(Params(norawat): Params<String>) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    match soap_dokter::selesai(&nomor).await {
        Ok(()) => Ok(Json(json!({ "success": true, "message": "Pasien berhasil diselesaikan" })).into_response()),
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(500)),
    }
}

/// Daftar SOAP bidan.
pub async fn soap_bidan_daftar(pengguna: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<kunjungan::Saringan>().await?;
    let daftar = soap_bidan::halaman(&saringan, &pengguna).await?;

    let mut props: Props = props! {};
    props.insert("pelayananData".to_owned(), nilai(&daftar));
    props.insert(
        "filters".to_owned(),
        json!({ "search": saringan.search.clone().unwrap_or_default(), "per_page": saringan.per_page.map(u64::from).unwrap_or(kunjungan::BARIS_PER_HALAMAN) }),
    );

    Ok(inertia::render("module/pelayanan/soap-bidan/index", props))
}

/// Halaman pemeriksaan bidan; tahap daftar/perawat yang belum selesai kembali ke daftar.
pub async fn soap_bidan_periksa(Params(norawat): Params<String>) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    let Some(isi) = soap_bidan::pemeriksaan(&nomor).await? else {
        return Ok(kembali_daftar_soap_bidan("Tahap pendaftaran/perawat belum selesai").into_response());
    };

    let mut props: Props = props! {};
    props.insert("pelayanan".to_owned(), nilai(&isi.pelayanan));
    props.insert("soap_dokter".to_owned(), nilai(&isi.soap_dokter));
    props.insert("so_perawat".to_owned(), nilai(&isi.so_perawat));
    props.insert("existing_diet_data".to_owned(), nilai(&isi.existing_diet_data));
    props.insert("saved_icd10".to_owned(), json!(isi.saved_icd10));
    props.insert("saved_icd9".to_owned(), json!(isi.saved_icd9));
    props.insert("tindakan_list_saved".to_owned(), json!(isi.tindakan_list_saved));
    props.insert("obat_saved".to_owned(), nilai(&isi.obat_saved));
    props.insert("norawat".to_owned(), json!(isi.norawat));
    props.insert("pendaftaran_id".to_owned(), json!(pendaftaran_id(&isi.norawat).await?));
    // Master dropdown diet, HTT, dan penggunaan obat dari modul `master`.
    props.insert("jenis_diet".to_owned(), isi.jenis_diet);
    props.insert("makanan".to_owned(), isi.makanan);
    props.insert("htt_pemeriksaan".to_owned(), isi.htt_pemeriksaan);
    props.insert("penggunaan_obat".to_owned(), isi.penggunaan_obat);

    Ok(inertia::render("module/pelayanan/soap-bidan/pemeriksaan", props).into_response())
}

/// Simpan SOAP bidan.
pub async fn soap_bidan_simpan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<soap::Masukan>,
) -> laravel::Result<Redirect> {
    soap_bidan::simpan(&pengguna, input).await?;

    Ok(kembali_daftar_soap_bidan("SOAP Bidan berhasil disimpan"))
}

/// Perbarui SOAP bidan `norawat`.
pub async fn soap_bidan_perbarui(
    pengguna: Authenticated<User>,
    Params(norawat): Params<String>,
    Valid(input): Valid<soap::Masukan>,
) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    match soap_bidan::perbarui(&pengguna, &nomor, input).await {
        Ok(()) => Ok(kembali_daftar_soap_bidan("SOAP Bidan berhasil diperbarui").into_response()),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string()).into_response()),
    }
}

/// Bidan menyelesaikan kunjungan (API `/api/pelayanan/selesai-bidan`).
pub async fn selesai_bidan(Params(norawat): Params<String>) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    match soap_bidan::selesai(&nomor).await {
        Ok(()) => Ok(Json(json!({ "success": true, "message": "Pasien berhasil diselesaikan" })).into_response()),
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(500)),
    }
}

/// Bidan mulai memeriksa (API `/api/pelayanan/hadir-bidan`).
pub async fn hadir_bidan(Params(norawat): Params<String>) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    match soap_bidan::hadir(&nomor).await {
        Ok(()) => {
            Ok(Json(json!({ "success": true, "message": "Pasien dipanggil untuk pemeriksaan bidan" })).into_response())
        }
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(500)),
    }
}

/// Dokter mulai memeriksa (API `/api/pelayanan/hadir-dokter`).
pub async fn hadir_dokter(Params(norawat): Params<String>) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    match kunjungan::hadir_dokter(&nomor).await {
        Ok(()) => Ok(
            Json(json!({ "success": true, "message": "Pasien dipanggil untuk pemeriksaan dokter" })).into_response(),
        ),
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(500)),
    }
}

/// Linimasa CPPT pasien (API `/api/pelayanan/cppt/timeline`).
pub async fn linimasa(Params(no_rm): Params<String>) -> laravel::Result<Response> {
    let entri = kunjungan::linimasa(&no_rm).await?;

    Ok(Json(json!({ "success": true, "entries": entri })).into_response())
}

/// Batalkan kunjungan (API `/api/pelayanan/batal`).
pub async fn batal(Params(norawat): Params<String>) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    match kunjungan::batal(&nomor).await {
        Ok(()) => Ok(
            Json(json!({ "success": true, "message": "Data pelayanan berhasil dibatalkan dan dihapus" }))
                .into_response(),
        ),
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(500)),
    }
}

/// Halaman rujukan dokter maupun bidan; kunjungan yang tidak ada kembali ke daftar.
pub async fn rujukan(Params(norawat): Params<String>) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    let Some(isi) = rujukan::halaman(&nomor).await? else {
        return Ok(kembali_daftar_soap_dokter("Data pasien tidak ditemukan").into_response());
    };

    let mut props: Props = props! {};
    props.insert("pelayanan".to_owned(), nilai(&isi.pelayanan));
    props.insert("spesialis".to_owned(), nilai(&isi.daftar_spesialis));
    props.insert("subspesialis".to_owned(), nilai(&isi.daftar_subspesialis));
    props.insert("sarana".to_owned(), isi.sarana);
    props.insert("existingRujukan".to_owned(), nilai(&isi.existing_rujukan));

    Ok(inertia::render("module/pelayanan/rujukan/rujukan", props).into_response())
}

/// Simpan rujukan baru; ganda menjawab pesan duplikat seperti lama.
pub async fn rujukan_simpan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<rujukan::MasukanSimpan>,
) -> laravel::Result<Response> {
    match rujukan::simpan(&pengguna, input).await {
        Ok(()) => Ok(kembali_daftar_soap_dokter("Rujukan berhasil disimpan ke database").into_response()),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string()).into_response()),
    }
}

/// Revisi rujukan `norawat`.
pub async fn rujukan_perbarui(
    pengguna: Authenticated<User>,
    Params(norawat): Params<String>,
    Valid(input): Valid<rujukan::MasukanPerbarui>,
) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    match rujukan::perbarui(&pengguna, &nomor, input).await {
        Ok(()) => Ok(Redirect::back()
            .with("success", "Rujukan berhasil diperbarui")
            .into_response()),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string()).into_response()),
    }
}

/// Subspesialis dalam satu spesialis (API `/api/pelayanan/get-subspesialis`).
pub async fn subspesialis_poli(Params(id): Params<i64>) -> laravel::Result<Json<Vec<Value>>> {
    let daftar = rujukan::subspesialis_dalam(id).await?;

    Ok(Json(
        daftar
            .iter()
            .map(|s| json!({ "kode": s.kode, "nama": s.nama }))
            .collect::<Vec<Value>>(),
    ))
}

/// Halaman permintaan dokter maupun bidan.
pub async fn permintaan(Params(norawat): Params<String>) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    let Some(isi) = permintaan::halaman(&nomor).await? else {
        return Ok(kembali_daftar_soap_dokter("Data pasien tidak ditemukan").into_response());
    };

    let mut props: Props = props! {};
    props.insert("pelayanan".to_owned(), isi.pelayanan);
    props.insert("norawat".to_owned(), json!(isi.norawat));
    props.insert("radiologiPemeriksaans".to_owned(), isi.pilihan_radiologi);

    Ok(inertia::render("module/pelayanan/permintaan/permintaan", props).into_response())
}

/// Simpan permintaan lewat halaman.
pub async fn permintaan_simpan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<permintaan::MasukanSimpan>,
) -> laravel::Result<Redirect> {
    permintaan::simpan(&pengguna, input).await?;

    Ok(kembali_daftar_soap_dokter("Permintaan berhasil disimpan"))
}

/// Simpan permintaan lewat API (bentuk JSON halaman cetak).
pub async fn permintaan_simpan_api(
    pengguna: Authenticated<User>,
    Valid(input): Valid<permintaan::MasukanSimpan>,
) -> laravel::Result<Response> {
    match permintaan::simpan(&pengguna, input).await {
        Ok(()) => Ok(Json(json!({ "success": true, "message": "Permintaan berhasil disimpan" })).into_response()),
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(500)),
    }
}

/// Perbarui permintaan `norawat`.
pub async fn permintaan_perbarui(
    pengguna: Authenticated<User>,
    Params(norawat): Params<String>,
    Valid(input): Valid<permintaan::MasukanPerbarui>,
) -> laravel::Result<Redirect> {
    let nomor = terjemahkan(&norawat);
    match permintaan::perbarui(&pengguna, &nomor, input).await {
        Ok(()) => Ok(kembali_daftar_soap_dokter("Permintaan berhasil diperbarui")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Data cetak permintaan (API `/api/pelayanan/permintaan/cetak-data`).
pub async fn data_cetak(Params(norawat): Params<String>, request: Request) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    let saringan_jenis = request.query::<permintaan::SaringanJenis>().await?;
    let data = permintaan::data_cetak(&nomor, saringan_jenis.jenis.as_deref()).await?;

    Ok(Json(json!({ "success": true, "data": data })).into_response())
}

/// Tandai jejak cetak sudah dicetak (API `mark-printed`).
pub async fn tandai_cetak(pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Response> {
    match permintaan::tandai_cetak(&Pelaku::from(&*pengguna), id).await {
        Ok(()) => Ok(Json(json!({ "success": true, "message": "Status cetak berhasil diperbarui" })).into_response()),
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(500)),
    }
}

/// Hapus jejak cetak (API `delete-cetak`).
pub async fn hapus_cetak(Params(id): Params<i64>) -> laravel::Result<Response> {
    match permintaan::hapus_cetak(id).await {
        Ok(()) => Ok(Json(json!({ "success": true, "message": "Data cetak berhasil dihapus" })).into_response()),
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(500)),
    }
}

/// Halaman konfirmasi berkas pasca permintaan.
pub async fn konfirmasi(Params(norawat): Params<String>) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    let Some(isi) = permintaan::halaman(&nomor).await? else {
        return Ok(kembali_daftar_soap_dokter("Data pasien tidak ditemukan").into_response());
    };

    let mut props: Props = props! {};
    props.insert("pelayanan".to_owned(), isi.pelayanan);
    props.insert("norawat".to_owned(), json!(isi.norawat));

    Ok(inertia::render("module/pelayanan/soap-dokter/konfirmasi", props).into_response())
}

/// Simpan konfirmasi berkas (API `/api/pelayanan/konfirmasi`).
pub async fn simpan_konfirmasi(
    pengguna: Authenticated<User>,
    Params(norawat): Params<String>,
    Valid(input): Valid<super::konfirmasi::MasukanSimpan>,
) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    match super::konfirmasi::simpan(&nomor, input, &Pelaku::from(&*pengguna)).await {
        Ok(konfirmasi) => {
            let berkas = super::konfirmasi::berkas(&nomor).await?;
            Ok(Json(json!({ "success": true, "message": "Konfirmasi berhasil disimpan", "data": { "konfirmasi": konfirmasi, "files": berkas } })).into_response())
        }
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(500)),
    }
}

/// Daftar berkas konfirmasi (API `/api/pelayanan/konfirmasi/files`).
pub async fn berkas_konfirmasi(Params(norawat): Params<String>) -> laravel::Result<Response> {
    let nomor = terjemahkan(&norawat);
    let berkas = super::konfirmasi::berkas(&nomor).await?;

    Ok(Json(json!({ "success": true, "data": berkas })).into_response())
}

/// Daftar visite.
pub async fn visite_daftar(_pengguna: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<visite::Saringan>().await?;
    let (daftar, pilihan_dokter) = visite::halaman(&saringan).await?;

    let mut props: Props = props! {};
    props.insert("daftar".to_owned(), nilai(&daftar));
    props.insert("dokters".to_owned(), nilai(&pilihan_dokter));
    props.insert(
        "filter".to_owned(),
        json!({ "tanggal": saringan.tanggal.clone().unwrap_or_default(), "q": saringan.q.clone().unwrap_or_default() }),
    );

    Ok(inertia::render("module/visite/index", props))
}

/// Catat visite baru; galat aturan menjadi pesan flash seperti lama.
pub async fn visite_simpan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<visite::Masukan>,
) -> laravel::Result<Redirect> {
    match visite::catat(input, Some(pengguna.id)).await {
        Ok(()) => Ok(Redirect::back().with("success", "Visite berhasil dicatat.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Tandai visite selesai.
pub async fn visite_selesai(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match visite::selesaikan(id).await {
        Ok(()) => Ok(Redirect::back().with("success", "Visite ditandai selesai.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Batalkan visite.
pub async fn visite_batal(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match visite::batalkan(id).await {
        Ok(()) => Ok(Redirect::back().with("success", "Visite dibatalkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Id kunjungan pada modul `pendaftaran` untuk `norawat`; `None` bila tidak ketemu.
async fn pendaftaran_id(norawat: &str) -> laravel::Result<Option<i64>> {
    let kunjungan = Pendaftaran::query()
        .filter(Pendaftaran::nomor_register.eq(norawat))
        .first()
        .await?;

    Ok(kunjungan.map(|k| k.id))
}

/// Serialisasi nilai prop yang pasti terserialisasi.
fn nilai<T: serde::Serialize>(data: &T) -> Value {
    serde_json::to_value(data).expect("prop terserialisasi")
}

/// Kembali ke daftar SO perawat dengan pesan.
fn kembali_daftar_so(pesan: &str) -> Redirect {
    Redirect::to("/pelayanan/so-perawat").with("success", pesan)
}

/// Kembali ke daftar SOAP dokter dengan pesan.
fn kembali_daftar_soap_dokter(pesan: &str) -> Redirect {
    Redirect::to("/pelayanan/soap-dokter").with(
        if pesan.contains("Gagal") || pesan.contains("belum") || pesan.contains("tidak") {
            "error"
        } else {
            "success"
        },
        pesan,
    )
}

/// Kembali ke daftar SOAP bidan dengan pesan.
fn kembali_daftar_soap_bidan(pesan: &str) -> Redirect {
    Redirect::to("/pelayanan/soap-bidan").with(
        if pesan.contains("Gagal") || pesan.contains("belum") || pesan.contains("tidak") {
            "error"
        } else {
            "success"
        },
        pesan,
    )
}

/// Terjemahkan parameter `norawat` base64; yang gagal diteruskan apa adanya (lama
/// `base64_decode`).
fn terjemahkan(norawat: &str) -> String {
    let terbaca = base64::engine::general_purpose::STANDARD
        .decode(norawat)
        .ok()
        .or_else(|| base64::engine::general_purpose::URL_SAFE.decode(norawat).ok())
        .and_then(|isi| String::from_utf8(isi).ok())
        .filter(|teks| !teks.is_empty());
    terbaca.unwrap_or_else(|| norawat.to_owned())
}

/// Rute modul ini. Izinnya mengikuti rute aplikasi lama; modul visite juga dijaga modul aktif.
pub fn routes(route: &mut Router) {
    routes_halaman(route);
    routes_api_so_perawat_dokter(route);
    routes_api_bidan_cetak(route);
    routes_batal_rujukan(route);
    routes_visite(route);

    super::handlers_domain::routes(route);
}

/// Rute halaman pelayanan: dasbor, SO perawat, SOAP, permintaan, dan rujukan.
fn routes_halaman(route: &mut Router) {
    route
        .prefix("/pelayanan")
        .middleware(Authenticate)
        .middleware(can("pelayanan.view".to_owned()))
        .group(|route| {
            route.get("/", dasbor);
            route.get("/so-perawat", so_perawat_daftar);
            route.get("/so-perawat/{norawat}", so_perawat_periksa);
            route.get("/so-perawat/edit/{norawat}", so_perawat_periksa);
            route.post("/so-perawat", so_perawat_simpan);
            route.put("/so-perawat/{norawat}", so_perawat_perbarui);

            route.get("/soap-dokter", soap_dokter_daftar);
            route.get("/soap-dokter/{norawat}", soap_dokter_periksa);
            route.get("/soap-dokter/edit/{norawat}", soap_dokter_periksa);
            route.get("/soap-dokter/konfirmasi/{norawat}", konfirmasi);
            route.get("/soap-dokter/files/{norawat}", berkas_konfirmasi);
            route.post("/soap-dokter/konfirmasi/{norawat}", simpan_konfirmasi);
            route.post("/soap-dokter", soap_dokter_simpan);
            route.put("/soap-dokter/{norawat}", soap_dokter_perbarui);

            route.get("/soap-bidan", soap_bidan_daftar);
            route.get("/soap-bidan/{norawat}", soap_bidan_periksa);
            route.get("/soap-bidan/edit/{norawat}", soap_bidan_periksa);
            route.get("/soap-bidan/konfirmasi/{norawat}", konfirmasi);
            route.get("/soap-bidan/files/{norawat}", berkas_konfirmasi);
            route.post("/soap-bidan/konfirmasi/{norawat}", simpan_konfirmasi);
            route.post("/soap-bidan", soap_bidan_simpan);
            route.put("/soap-bidan/{norawat}", soap_bidan_perbarui);

            route.get("/permintaan/{norawat}", permintaan);
            route.post("/permintaan", permintaan_simpan);
            route.put("/permintaan/{norawat}", permintaan_perbarui);

            route.get("/soap-dokter/rujukan/{norawat}", rujukan);
            route.get("/soap-bidan/rujukan/{norawat}", rujukan);
            route.get("/soap-dokter/permintaan/{norawat}", permintaan);
            route.get("/soap-bidan/permintaan/{norawat}", permintaan);
        });
}

/// Rute API pelayanan untuk SO perawat dan dokter.
fn routes_api_so_perawat_dokter(route: &mut Router) {
    route
        .prefix("/api/pelayanan")
        .middleware(Authenticate)
        .middleware(can("pelayanan.so_perawat".to_owned()))
        .group(|route| {
            route.get("/hadir/{norawat}", so_perawat_hadir);
        });

    route
        .prefix("/api/pelayanan")
        .middleware(Authenticate)
        .middleware(can("pelayanan.view".to_owned()))
        .group(|route| {
            route.get("/cppt/timeline/{nomor_rm}", linimasa);
            route.get("/cetak-data/{norawat}", data_cetak);
            route.post("/permintaan/store", permintaan_simpan_api);
        });

    route
        .prefix("/api/pelayanan")
        .middleware(Authenticate)
        .middleware(can("pelayanan.view".to_owned()))
        .group(|route| {
            route.get("/hadir-dokter/{norawat}", hadir_dokter);
        });

    route
        .prefix("/api/pelayanan")
        .middleware(Authenticate)
        .middleware(can("pelayanan.soap_dokter".to_owned()))
        .group(|route| {
            route.post("/selesai-dokter/{norawat}", selesai_dokter);
        });
}

/// Rute API SOAP bidan dan jejak cetak.
fn routes_api_bidan_cetak(route: &mut Router) {
    route
        .prefix("/api/pelayanan")
        .middleware(Authenticate)
        .middleware(can("pelayanan.soap_bidan".to_owned()))
        .group(|route| {
            route.get("/hadir-bidan/{norawat}", hadir_bidan);
            route.post("/selesai-bidan/{norawat}", selesai_bidan);
        });

    route
        .prefix("/api/pelayanan")
        .middleware(Authenticate)
        .middleware(can("pelayanan.view".to_owned()))
        .group(|route| {
            route.post("/mark-printed/{id}", tandai_cetak);
            route.delete("/delete-cetak/{id}", hapus_cetak);
        });
}

/// Rute batal kunjungan, simpan rujukan, dan subspesialis.
fn routes_batal_rujukan(route: &mut Router) {
    route
        .prefix("/pelayanan")
        .middleware(Authenticate)
        .middleware(can("pelayanan.kunjungan_batal_final".to_owned()))
        .group(|route| {
            route.delete("/api/batal/{norawat}", batal);
        });

    route
        .prefix("/pelayanan")
        .middleware(Authenticate)
        .middleware(can("pelayanan.soap_dokter".to_owned()))
        .group(|route| {
            route.post("/soap-dokter/rujukan", rujukan_simpan);
            route.put("/soap-dokter/rujukan/{norawat}", rujukan_perbarui);
        });

    route
        .prefix("/pelayanan")
        .middleware(Authenticate)
        .middleware(can("pelayanan.soap_bidan".to_owned()))
        .group(|route| {
            route.post("/soap-bidan/rujukan", rujukan_simpan);
            route.put("/soap-bidan/rujukan/{norawat}", rujukan_perbarui);
        });

    route.prefix("/pelayanan").middleware(Authenticate).group(|route| {
        route.get("/api/get-subspesialis/{id}", subspesialis_poli);
    });
}

/// Rute visite.
fn routes_visite(route: &mut Router) {
    route
        .prefix("/visite")
        .middleware(Authenticate)
        .middleware(pastikan_modul("visite".to_owned()))
        .middleware(can("visite.view".to_owned()))
        .group(|route| {
            route.get("/", visite_daftar);
        });

    route
        .prefix("/visite")
        .middleware(Authenticate)
        .middleware(pastikan_modul("visite".to_owned()))
        .middleware(can("visite.catat".to_owned()))
        .group(|route| {
            route.post("/", visite_simpan);
            route.post("/{id}/selesai", visite_selesai);
            route.post("/{id}/batal", visite_batal);
        });
}
