//! Handler modul `pendaftaran`: menerjemahkan HTTP menjadi panggilan aksi. Path, prop, dan
//! balasannya sama dengan aplikasi lama (`routes/web.php` dan `routes/api.php`).

use laravel::auth::Authenticate;
use laravel::http::Json;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::Router;
use laravel::validation::Valid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::modules::akses::{User, can};
use crate::modules::master::{
    Agama, Asuransi, Bahasa, Bangsa, Goldar, Kelamin, Pekerjaan, Pendidikan, Pernikahan, Suku,
};
use crate::modules::sdm_payroll::Dokter;

use super::actions::{self, SaringanPapan};
use super::anjungan;
use super::finalisasi::{self, MasukanBatalFinal, MasukanFinal};
use super::monitor;
use super::online;
use super::realtime;

/// Halaman pendaftaran: data induk untuk form pasien dan pendaftarannya, seperti lama.
pub async fn halaman(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    macro_rules! pilihan {
        ($model:ident, $kunci:literal) => {
            $model::query()
                .order_by($model::id)
                .get()
                .await?
                .iter()
                .map(|b| json!({ "id": b.id, $kunci: b.nama }))
                .collect::<Vec<Value>>()
        };
    }

    // Pilihan data induk form pasien; kuncinya sama dengan prop halaman lama. Halaman lama
    // membaca nama pekerjaan dari kunci `name`.
    let pekerjaan = Pekerjaan::query()
        .order_by(Pekerjaan::id)
        .get()
        .await?
        .iter()
        .map(|p| json!({ "id": p.id, "name": p.nama }))
        .collect::<Vec<Value>>();
    let goldar = Goldar::query()
        .order_by(Goldar::id)
        .get()
        .await?
        .iter()
        .map(|g| json!({ "id": g.id, "nama": g.nama, "rhesus": g.rhesus }))
        .collect::<Vec<Value>>();

    let pilihan = json!({
        "provinsi": crate::modules::master::wilayah::provinsi().await?,
        "kelamin": pilihan!(Kelamin, "nama"),
        "goldar": goldar,
        "pernikahan": pilihan!(Pernikahan, "nama"),
        "agama": pilihan!(Agama, "nama"),
        "pendidikan": pilihan!(Pendidikan, "nama"),
        "pekerjaan": pekerjaan,
        "suku": pilihan!(Suku, "nama"),
        "bangsa": pilihan!(Bangsa, "nama"),
        "bahasa": pilihan!(Bahasa, "nama"),
        "asuransi": pilihan!(Asuransi, "nama"),
    });

    let mut props: Props = props! {};
    for (kunci, nilai) in pilihan.as_object().expect("objek pilihan") {
        props.insert(kunci.clone(), nilai.clone());
    }

    Ok(inertia::render("module/pendaftaran/index", props))
}

/// Simpan kunjungan baru; responsnya JSON dengan nomor register, nomor antrian, dan halaman
/// tujuan, seperti aplikasi lama.
pub async fn simpan(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<actions::MasukanSimpan>,
) -> laravel::Result<Response> {
    match actions::simpan(input).await {
        Ok(kunjungan) => Ok(Json(json!({
            "success": true,
            "message": "Pendaftaran berhasil disimpan",
            "data": {
                "nomor_register": kunjungan.nomor_register,
                "antrian": kunjungan.antrian,
                "tujuan": kunjungan.tujuan,
            },
        }))
        .into_response()),
        Err(galat) => Ok(balasan_galat_json(galat, 422)),
    }
}

/// Papan kunjungan harian (`?tanggal=`) untuk halaman pendaftaran.
pub async fn papan(_pengguna: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    let saringan = request.query::<SaringanPapan>().await?;

    Ok(Json(actions::papan(&saringan).await?))
}

/// Tandai kunjungan hadir.
pub async fn hadir(_pengguna: Authenticated<User>, Valid(input): Valid<MasukanHadir>) -> laravel::Result<Response> {
    match actions::hadir(input.hadirid_delete).await {
        Ok(()) => {
            Ok(Json(json!({ "success": true, "message": "Status kehadiran berhasil diupdate." })).into_response())
        }
        Err(galat) => Ok(balasan_galat_json(galat, 404)),
    }
}

/// Masukan tandai hadir; nama field-nya mengikuti form lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanHadir {
    #[validate(required)]
    pub hadirid_delete: i64,
}

/// Masukan batal pendaftaran; nama field-nya mengikuti form lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanBatal {
    #[validate(required)]
    pub batalid_delete: i64,
}

/// Masukan perubahan dokter pada kunjungan.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanUbahDokter {
    #[validate(required, exists(super::models::Pendaftaran::id))]
    pub rubahdokter_id: i64,
    #[validate(required, exists(Dokter::id))]
    pub dokter_id_update: i64,
}

/// Batalkan pendaftaran; kunjungan yang tidak dikenal menjawab pesan lama dengan status 200.
pub async fn batal(_pengguna: Authenticated<User>, Valid(input): Valid<MasukanBatal>) -> laravel::Result<Response> {
    match actions::batal(input.batalid_delete).await {
        Ok(None) => Ok(Json(json!({ "success": true, "message": "Pendaftaran berhasil dibatalkan." })).into_response()),
        Ok(Some(galat)) => Ok(Json(json!({ "success": false, "message": galat.pesan })).into_response()),
        Err(galat) => Ok(balasan_galat_json(galat, 500)),
    }
}

/// Ganti dokter pada kunjungan; kunjungan atau dokter yang tidak dikenal menjawab 404.
pub async fn ubah_dokter(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanUbahDokter>,
) -> laravel::Result<Response> {
    match actions::ubah_dokter(input.rubahdokter_id, input.dokter_id_update).await {
        Ok(()) => Ok(Json(json!({ "success": true, "message": "Dokter berhasil diupdate" })).into_response()),
        Err(galat) => Ok(balasan_galat_json(galat, 404)),
    }
}

// ---- Dropdown data induk halaman pendaftaran ----

/// Saringan pencarian pasien pada dropdown.
#[laravel::query]
#[derive(Serialize)]
pub struct SaringanPasien {
    pub search: Option<String>,
    pub per_page: Option<u64>,
    pub limit: Option<i64>,
}

pub async fn daftar_pasien(Query(saringan): Query<SaringanPasien>) -> laravel::Result<Json<Value>> {
    Ok(Json(actions::daftar_pasien(saringan.search, saringan.per_page).await?))
}

pub async fn cari_pasien(Query(saringan): Query<SaringanPasien>) -> laravel::Result<Json<Value>> {
    Ok(Json(actions::cari_pasien(saringan.search, saringan.limit).await?))
}

pub async fn daftar_poli() -> laravel::Result<Json<Value>> {
    Ok(Json(actions::daftar_poli().await?))
}

pub async fn daftar_penjamin() -> laravel::Result<Json<Value>> {
    Ok(Json(actions::daftar_penjamin().await?))
}

pub async fn daftar_hari() -> laravel::Result<Json<Value>> {
    Ok(Json(actions::daftar_hari().await?))
}

/// Masukan pencarian dokter per poli.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanDokterPoli {
    #[validate(required)]
    pub poli_id: i64,
    #[validate(required, max_length(20))]
    pub hari: String,
    #[validate(required, max_length(20))]
    pub jam: String,
}

pub async fn dokter_pada_poli(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanDokterPoli>,
) -> laravel::Result<Json<Value>> {
    Ok(Json(
        actions::dokter_pada_poli(input.poli_id, input.hari, input.jam).await?,
    ))
}

// ---- Finalisasi kunjungan ----

/// Seluruh temuan gerbang keselamatan untuk layar konfirmasi.
pub async fn periksa_final(
    baris: super::models::Pendaftaran,
    _pengguna: Authenticated<User>,
) -> laravel::Result<Response> {
    let hasil = match finalisasi::periksa(&baris).await {
        Ok(hasil) => hasil,
        Err(galat) => return Ok(balasan_galat_json(galat, 500)),
    };
    let (memblokir, temuan) = hasil;

    Ok(Json(json!({
        "success": true,
        "memblokir": memblokir,
        "temuan": temuan.iter().map(super::domain::Temuan::ke_json).collect::<Vec<Value>>(),
    }))
    .into_response())
}

/// Finalkan kunjungan; pelanggaran keselamatan dijawab 405 seperti SIMGOS.
pub async fn finalkan(
    pengguna: Authenticated<User>,
    baris: super::models::Pendaftaran,
    Valid(input): Valid<MasukanFinal>,
) -> laravel::Result<Response> {
    let mut kunjungan = baris;

    match finalisasi::finalkan(&mut kunjungan, pengguna.id, input).await {
        Ok(stok) => Ok(Json(json!({
            "success": true,
            "message": "Kunjungan difinalkan.",
            "stok_dikurangi": stok,
        }))
        .into_response()),
        Err(galat) => Ok(balasan_galat_json(galat, 405)),
    }
}

/// Batalkan finalisasi; pelanggarannya juga dijawab 405.
pub async fn batal_final(
    pengguna: Authenticated<User>,
    baris: super::models::Pendaftaran,
    Valid(input): Valid<MasukanBatalFinal>,
) -> laravel::Result<Response> {
    let mut kunjungan = baris;

    match finalisasi::batal_finalkan(&mut kunjungan, pengguna.id, input).await {
        Ok(stok) => Ok(Json(json!({
            "success": true,
            "message": "Finalisasi kunjungan dibatalkan.",
            "stok_dikembalikan": stok,
        }))
        .into_response()),
        Err(galat) => Ok(balasan_galat_json(galat, 405)),
    }
}

// ---- Monitor antrean ----

/// Halaman kelola loket monitor.
pub async fn halaman_loket(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let isi = monitor::halaman_loket().await?;
    let mut props: Props = props! {};
    for (kunci, nilai) in isi.as_object().expect("objek loket") {
        props.insert(kunci.clone(), nilai.clone());
    }

    Ok(inertia::render("module/monitor/loket/index", props))
}

pub async fn tambah_loket(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<monitor::MasukanLoket>,
) -> laravel::Result<Redirect> {
    monitor::tambah_loket(input).await?;

    Ok(Redirect::back().with("success", "Loket berhasil ditambahkan"))
}

pub async fn ubah_loket(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<monitor::MasukanLoket>,
) -> laravel::Result<Redirect> {
    monitor::ubah_loket(id, input).await?;

    Ok(Redirect::back().with("success", "Loket berhasil diperbarui"))
}

pub async fn nonaktifkan_loket(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    monitor::nonaktifkan_loket(id).await?;

    Ok(Redirect::back().with("success", "Loket berhasil dinonaktifkan"))
}

/// Halaman tampilan monitor satu kategori (tanpa auth, seperti lama).
pub async fn halaman_monitor(Params(kategori): Params<String>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "module/antrian/monitor",
        monitor::halaman_monitor(&kategori).await?,
    ))
}

/// Aliran SSE layar monitor publik tanpa login; token instalasinya diperiksa di `realtime`.
pub async fn aliran_monitor_publik(
    Query(saringan): Query<realtime::SaringanAliran>,
) -> laravel::Result<laravel::http::sse::EventStream> {
    realtime::aliran_publik(saringan).await
}

/// Data papan antrian publik bertoken dengan nama pasien dibuang.
pub async fn data_monitor_publik(Query(saringan): Query<monitor::SaringanMonitor>) -> laravel::Result<Json<Value>> {
    Ok(Json(monitor::data_antrian_publik(&saringan).await?))
}

pub async fn data_antrian(_pengguna: Authenticated<User>, request: Request) -> laravel::Result<Json<Value>> {
    let saringan = request.query::<monitor::SaringanLoket>().await?;

    Ok(Json(monitor::data_antrian(&saringan).await?))
}

pub async fn statistik_antrian(_pengguna: Authenticated<User>) -> laravel::Result<Json<Value>> {
    Ok(Json(monitor::statistik_antrian().await?))
}

pub async fn reset_harian(_pengguna: Authenticated<User>) -> laravel::Result<Json<Value>> {
    Ok(Json(monitor::reset_harian().await))
}

pub async fn panggil_antrian(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<monitor::MasukanPanggil>,
) -> laravel::Result<Json<Value>> {
    Ok(Json(monitor::panggil(input).await?))
}

pub async fn panggil_ulang(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanPanggilUlang>,
) -> laravel::Result<Json<Value>> {
    Ok(Json(monitor::panggil_ulang(input.nomor_register).await?))
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanPanggilUlang {
    pub nomor_register: Option<String>,
}

// ---- Anjungan mandiri ----

pub async fn anjungan_index(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let isi = anjungan::halaman().await?;
    let mut props: Props = props! {};
    for (kunci, nilai) in isi.as_object().expect("objek anjungan") {
        props.insert(kunci.clone(), nilai.clone());
    }

    Ok(inertia::render("module/anjungan/index", props))
}

pub async fn anjungan_simpan(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanAnjungan>,
) -> laravel::Result<Redirect> {
    anjungan::daftar(input.jenis, input.no_rm, input.nama_pasien, input.poli_id).await?;

    Ok(Redirect::back().with("success", "Panggilan anjungan tersimpan."))
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanAnjungan {
    #[validate(required)]
    pub jenis: String,
    #[validate(max_length(20))]
    pub no_rm: Option<String>,
    #[validate(max_length(120))]
    pub nama_pasien: Option<String>,
    #[validate(exists(crate::modules::master::Poli::id))]
    pub poli_id: Option<i64>,
}

pub async fn anjungan_checkin(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanCheckin>,
) -> laravel::Result<Redirect> {
    match anjungan::checkin(input.no_rm.clone(), input.jenis.clone(), input.poli_id).await {
        Ok(aksi) => Ok(Redirect::back().with(
            "success",
            format!("Check-in berhasil. Nomor Anda {}.", aksi.kode_panggil),
        )),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanCheckin {
    #[validate(required, max_length(20))]
    pub no_rm: String,
    #[validate(required)]
    pub jenis: String,
    #[validate(exists(crate::modules::master::Poli::id))]
    pub poli_id: Option<i64>,
}

pub async fn anjungan_berikutnya(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanBerikutnya>,
) -> laravel::Result<Redirect> {
    match anjungan::panggil_berikutnya(input.jenis.clone(), input.poli_id).await {
        Ok(aksi) => Ok(Redirect::back().with("success", format!("Memanggil {}.", aksi.kode_panggil))),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanBerikutnya {
    pub jenis: Option<String>,
    pub poli_id: Option<i64>,
}

pub async fn anjungan_panggil(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    anjungan::panggil(id).await?;

    Ok(Redirect::back().with("success", "Antrian dipanggil."))
}

pub async fn anjungan_batal(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match anjungan::batalkan(id).await {
        Ok(_) => Ok(Redirect::back().with("success", "Panggilan dibatalkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

pub async fn anjungan_selesai(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match anjungan::selesaikan(id).await {
        Ok(_) => Ok(Redirect::back().with("success", "Panggilan selesai.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

pub async fn anjungan_posisi(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let aksi = anjungan::ambil(id).await?;
    let posisi = anjungan::posisi(&aksi).await?;

    Ok(Redirect::back().with("success", format!("Posisi antrean: {posisi}.")))
}

pub async fn anjungan_setting(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanSettingan>,
) -> laravel::Result<Redirect> {
    anjungan::simpan_settingan(input.kunci, input.nilai).await?;

    Ok(Redirect::back().with("success", "Pengaturan anjungan tersimpan."))
}

#[laravel::input]
#[validate(anyone)]
pub struct MasukanSettingan {
    #[validate(required, max_length(60))]
    pub kunci: String,
    pub nilai: Option<String>,
}

// ---- Pendaftaran online ----

pub async fn online_index() -> laravel::Result<Page> {
    let isi = online::halaman().await?;
    let mut props: Props = props! {};
    for (kunci, nilai) in isi.as_object().expect("objek online") {
        props.insert(kunci.clone(), nilai.clone());
    }

    Ok(inertia::render("module/pendaftaran-online/index", props))
}

pub async fn online_ambil_antrian(Valid(input): Valid<online::MasukanAntrian>) -> laravel::Result<Redirect> {
    match online::ambil_antrian(input).await? {
        Ok(hasil) => Ok(Redirect::back()
            .with("success", "Nomor antrian berhasil dibuat.")
            .with("nomor_antrian", hasil.nomor_antrian)
            .with("no_rm", hasil.no_rm)
            .with("tanggal_daftar", hasil.tanggal_daftar)
            .with("poli_nama", hasil.poli_nama.unwrap_or_default())
            .with("dokter_nama", hasil.dokter_nama.unwrap_or_default())
            .with("penjamin", hasil.penjamin)),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

/// Saringan cetak nomor antrean online; bentuknya sama dengan kueri halaman lama.
#[laravel::query]
#[derive(Serialize)]
pub struct SaringanCetakAntrian {
    pub no_rm: Option<String>,
    pub nomor_antrian: Option<String>,
    pub tanggal_daftar: Option<String>,
    pub poli: Option<String>,
    pub dokter: Option<String>,
}

/// Halaman cetak nomor antrean online; peramban mencetaknya sendiri pada kertas kecil.
pub async fn online_cetak_antrian(Query(saringan): Query<SaringanCetakAntrian>) -> laravel::Result<Page> {
    let cetak = online::data_cetak_antrian(
        saringan.no_rm,
        saringan.nomor_antrian,
        saringan.tanggal_daftar,
        saringan.poli,
        saringan.dokter,
    )
    .await?;

    Ok(inertia::render(
        "module/pendaftaran-online/cetak",
        json!({ "cetak": cetak }),
    ))
}

pub async fn online_daftar_baru(Valid(input): Valid<online::MasukanBaru>) -> laravel::Result<Redirect> {
    let (_pasien, nomor_antrian) = online::daftar_baru(input).await?;

    Ok(Redirect::back()
        .with("success", "Pasien berhasil didaftarkan atau diperbarui!")
        .with("nomor_antrian", nomor_antrian))
}

/// Keadaan galat JSON dengan status sesuai kategorinya; aturan bisnis finalisasi memakai status
/// bawaan pemanggilnya (405), seperti aplikasi lama.
fn balasan_galat_json(galat: crate::kernel::galat::Galat, bawaan: u16) -> Response {
    let status = match galat.jenis {
        crate::kernel::galat::JenisGalat::TidakAda => 404,
        crate::kernel::galat::JenisGalat::TidakBerizin => 403,
        crate::kernel::galat::JenisGalat::AturanBisnis => bawaan,
        crate::kernel::galat::JenisGalat::TidakValid => 422,
        crate::kernel::galat::JenisGalat::Konflik | crate::kernel::galat::JenisGalat::KunciSibuk => 409,
        crate::kernel::galat::JenisGalat::Sistem => 500,
    };

    Json(json!({ "success": false, "message": galat.pesan })).with_status(status)
}

/// Prop halaman tampilan monitor; pemakaiannya dari [`super::monitor`].
pub fn props_monitor(
    identitas: Option<&crate::modules::pengaturan::WebSetting>,
    kategori: &str,
    label: &str,
    filter: &str,
) -> Props {
    let settings = match identitas {
        Some(pengaturan) => json!({
            "nama": pengaturan.nama.clone().unwrap_or_else(|| "Medisarva".to_owned()),
            "alamat": pengaturan.alamat.clone().unwrap_or_default(),
            "video_id": pengaturan.video_youtube.clone().and_then(super::monitor::video_id),
        }),
        None => json!({ "nama": "Medisarva", "alamat": "", "video_id": Value::Null }),
    };

    props! {
        "settings" => settings,
        "category" => kategori,
        "category_label" => label,
        "loket_filter" => filter,
    }
}

/// Rute modul ini. Izin dan path mengikuti aplikasi lama; monitor tampilan publik tanpa auth.
pub fn routes(route: &mut Router) {
    routes_halaman(route);
    routes_api_pendaftaran(route);
    routes_monitor(route);
    routes_anjungan(route);
    routes_online(route);
}

/// Halaman yang cukup dengan login dan izin lihat.
fn routes_halaman(route: &mut Router) {
    route
        .prefix("/pendaftaran")
        .middleware(Authenticate)
        .middleware(can("pendaftaran.view".to_owned()))
        .group(|route| {
            route.get("/", halaman);
        });

    // Kelola loket monitor memakai izin data umum, seperti `can:master_data.umum` lama.
    route
        .prefix("/loket")
        .middleware(Authenticate)
        .middleware(can("master_data.umum".to_owned()))
        .group(|route| {
            route.get("/", halaman_loket);
            route.post("/", tambah_loket);
            route.put("/{id}", ubah_loket);
            route.delete("/{id}", nonaktifkan_loket);
        });
}

/// Endpoint `/api/pendaftaran/*` dan `/api/master/*` yang dipakai halaman pendaftaran.
fn routes_api_pendaftaran(route: &mut Router) {
    route
        .prefix("/api/pendaftaran")
        .middleware(Authenticate)
        .group(|route| {
            route.get("/data", papan);
            route.get("/aliran", realtime::aliran);
            route.post("/", simpan);
            route.post("/hadir", hadir);
            route.post("/dokter/update", ubah_dokter);
            route.post("/batal", batal);
        });

    // Finalisasi memakai izin kunjungan final milik domain pelayanan, seperti lama.
    route
        .prefix("/api/pendaftaran")
        .middleware(Authenticate)
        .middleware(can("pelayanan.kunjungan_final".to_owned()))
        .group(|route| {
            route.get("/{pendaftaran}/periksa-final", periksa_final);
            route.post("/{pendaftaran}/final", finalkan);
        });

    route
        .prefix("/api/pendaftaran")
        .middleware(Authenticate)
        .middleware(can("pelayanan.kunjungan_batal_final".to_owned()))
        .group(|route| {
            route.post("/{pendaftaran}/batal-final", batal_final);
        });

    // Dropdown master data untuk form pendaftaran.
    route.prefix("/api/master").middleware(Authenticate).group(|route| {
        route.get("/pasien", daftar_pasien);
        route.get("/poli", daftar_poli);
        route.get("/penjamin", daftar_penjamin);
        route.get("/hari", daftar_hari);
        route.get("/pasien/search", cari_pasien);
        route.post("/dokter/by-poli", dokter_pada_poli);
    });
}

/// Monitor antrean: papan data yang diautentikasi dan layar tampilan publik per kategori.
fn routes_monitor(route: &mut Router) {
    route.prefix("/api/antrian").middleware(Authenticate).group(|route| {
        route.get("/data", data_antrian);
        route.get("/stats", statistik_antrian);
        route
            .post("/panggil", panggil_antrian)
            .middleware(can("pendaftaran.view".to_owned()));
        route
            .post("/panggil-ulang", panggil_ulang)
            .middleware(can("pendaftaran.view".to_owned()));
        route
            .post("/reset-daily", reset_harian)
            .middleware(can("pendaftaran.update".to_owned()));
    });

    // Aliran dan data monitor publik bertoken untuk layar TV tanpa login; muatannya tanpa nama pasien.
    route.get("/monitor/aliran", aliran_monitor_publik);
    route.get("/monitor/data", data_monitor_publik);

    route.get("/monitor/{kategori}", halaman_monitor);
}

/// Anjungan mandiri; izinnya mengikuti aplikasi lama (`pasien.view`, pengaturan lewat
/// `settings.update`).
fn routes_anjungan(route: &mut Router) {
    route
        .prefix("/anjungan")
        .middleware(Authenticate)
        .middleware(can("pasien.view".to_owned()))
        .group(|route| {
            route.get("/", anjungan_index);
            route.post("/", anjungan_simpan);
            route.post("/checkin", anjungan_checkin);
            route.post("/berikutnya", anjungan_berikutnya);
            route.get("/{id}/posisi", anjungan_posisi);
            route.post("/{id}/panggil", anjungan_panggil);
            route.post("/{id}/batal", anjungan_batal);
            route.post("/{id}/selesai", anjungan_selesai);
        });

    route
        .prefix("/anjungan")
        .middleware(Authenticate)
        .middleware(can("settings.update".to_owned()))
        .group(|route| {
            route.post("/setting", anjungan_setting);
        });
}

/// Pendaftaran online publik dengan batas laju 30 permintaan per menit, seperti lama.
fn routes_online(route: &mut Router) {
    route.get("/pendaftaran-online", online_index);
    route.get("/pendaftaran-online/cetak-antrian", online_cetak_antrian);
    route.post("/pendaftaran-online/ambil-antrian", online_ambil_antrian);
    route.post("/pendaftaran-online/add", online_daftar_baru);
}
