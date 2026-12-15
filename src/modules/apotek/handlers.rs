//! Handler apotek: menerjemahkan HTTP menjadi panggilan aksi. Path, prop, dan balasannya sama
//! dengan aplikasi lama (grup `apotek`, `apotek/resep`, `depo` di `routes/web.php`, dan
//! `/api/apotek/*` di `routes/api.php`).

use laravel::auth::Authenticate;
use laravel::http::Query;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::modules::akses::{User, can, pastikan_modul};

use super::{depo, faktur, monitor, resep, stok, verifikasi};

/// Halaman utama apotek: stok, pilihan induk, dan stok terbuka.
pub async fn halaman(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (stok, _klinik) = stok::halaman().await?;
    let terbuka = stok::daftar_terbuka().await?;
    let mut props = props! {
        "title" => "Apotek",
        "dokter" => dokter_json().await?,
        "poli" => poli_json().await?,
        "penjamin" => penjamin_json().await?,
        "stok" => stok,
        "stok_terbuka" => terbuka,
    };
    // Titik kait modul `gudang`: embalase, daftar obat, dan satuan barang berasal dari tabel
    // gudang; selama modul itu belum tersambung prop-nya dikirim kosong seperti titik kait.
    props.insert("embalase".to_owned(), Value::Null);
    props.insert("obat".to_owned(), json!([]));
    props.insert("satuan".to_owned(), json!([]));
    Ok(inertia::render("module/apotek/index", props))
}

/// Antrean resep dari episode pelayanan; kosong sampai modul `pelayanan` tersambung (titik kait).
pub async fn cari_pasien(_pengguna: Authenticated<User>) -> laravel::Result<Json<Value>> {
    Ok(Json(json!({
        "data": [],
        "current_page": 1,
        "last_page": 1,
        "total": 0,
        "per_page": 10,
    })))
}

/// Terbitkan faktur apotek; pembayarannya milik kasir.
pub async fn terbit_faktur(
    pengguna: Authenticated<User>,
    Valid(input): Valid<faktur::Masukan>,
) -> laravel::Result<Redirect> {
    match faktur::terbit(&input, pengguna.id).await {
        Ok(_) => Ok(Redirect::back().with(
            "success",
            "Data berhasil disimpan. Silakan verifikasi di kasir sebelum pengambilan obat.",
        )),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Halaman stok terbuka BHP.
pub async fn halaman_stok_terbuka(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "module/apotek/stok-terbuka-bhp/index",
        props! { "stok_terbuka" => stok::daftar_terbuka().await?, "obat" => json!([]) },
    ))
}

/// Buka satu obat menjadi stok terbuka.
pub async fn simpan_stok_terbuka(
    pengguna: Authenticated<User>,
    Valid(input): Valid<stok::MasukanTerbuka>,
) -> laravel::Result<Json<Value>> {
    let terbuka = stok::buka(&input, pengguna.id).await?;
    Ok(Json(json!({
        "status": "success",
        "message": "Stok terbuka berhasil ditambahkan",
        "data": { "id": terbuka.id },
    })))
}

/// Perbarui satu stok terbuka.
pub async fn ubah_stok_terbuka(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<stok::MasukanTerbukaUbah>,
) -> laravel::Result<Json<Value>> {
    stok::perbarui(id, &input).await?;
    Ok(Json(
        json!({ "status": "success", "message": "Stok terbuka berhasil diperbarui", "data": {} }),
    ))
}

/// Isi ulang satu stok terbuka; habis stok menjawab peringatan seperti lama.
pub async fn isi_ulang(pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    match stok::isi_ulang(id, pengguna.id).await? {
        None => Ok(Json(
            json!({ "status": "success", "message": "Stok terbuka berhasil diisi ulang", "data": {} }),
        )),
        Some(p) => Ok(Json(p)),
    }
}

/// Hapus satu stok terbuka.
pub async fn hapus_stok_terbuka(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<Value>> {
    stok::hapus(id).await?;
    Ok(Json(
        json!({ "status": "success", "message": "Stok terbuka berhasil dihapus" }),
    ))
}

/// Halaman stok apotek.
pub async fn halaman_stok(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (stok_apotek, stok_klinik) = stok::halaman().await?;
    Ok(inertia::render(
        "module/apotek/stok-apotek/index",
        props! { "stok_apotek" => stok_apotek, "stok_obat_klinik" => stok_klinik },
    ))
}

/// Tambah batch stok apotek.
pub async fn simpan_stok(
    pengguna: Authenticated<User>,
    Valid(input): Valid<stok::MasukanTambah>,
) -> laravel::Result<Redirect> {
    let nama = input.nama_obat.clone();
    let satuan = input.satuan.clone();
    let qty = input.qty;
    stok::tambah(&input, Some(pengguna.id)).await?;
    Ok(Redirect::back().with(
        "success",
        format!("Berhasil menambahkan {qty} {satuan} {nama} ke stok apotek!"),
    ))
}

/// Saringan viewer salinan resep.
#[laravel::query]
pub struct SaringanViewer {
    pub no_rawat: Option<String>,
}

/// Viewer salinan resep; pasien aktif dari monitor bila tidak menyebut id.
pub async fn viewer(_pengguna: Authenticated<User>, Query(saringan): Query<SaringanViewer>) -> laravel::Result<Page> {
    let patient = monitor::pasien_aktif(saringan.no_rawat.clone()).await?;
    let mut props: laravel::inertia::Props = props! { "title" => "Copy Resep Viewer" };
    if let Some(patient) = patient {
        props.insert("patient".to_owned(), patient);
    }
    Ok(inertia::render("module/apotek/copy-resep-viewer", props))
}

/// Atur pasien aktif monitor beserta tanda tangannya.
pub async fn atur_pasien_aktif(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanMonitor>,
) -> laravel::Result<Json<Value>> {
    monitor::atur(
        input.no_rawat.clone(),
        input.signature.clone(),
        input.statements.clone(),
    )
    .await?;
    Ok(Json(json!({ "status": "success" })))
}

/// Masukan monitor pasien aktif; bentuknya sama dengan `set-active-patient` lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanMonitor {
    pub no_rawat: Option<String>,
    pub signature: Option<String>,
    pub statements: Option<Value>,
}

/// Saringan daftar resep; bentuknya sama dengan kueri halaman lama.
#[laravel::query]
pub struct SaringanResep {
    pub status: Option<String>,
    pub episode_id: Option<i64>,
}

/// Daftar resep berpaginasi dengan saringan status.
pub async fn resep_index(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<SaringanResep>,
) -> laravel::Result<Page> {
    let reseps = resep::daftar(saringan.status.clone()).await?;
    Ok(inertia::render(
        "module/apotek/resep/index",
        props! { "reseps" => reseps, "filters" => json!({ "status": saringan.status, "episode_id": saringan.episode_id.unwrap_or(0) }) },
    ))
}

/// Formulir resep baru: pilihan frekuensi aturan (master), dokter, pasien, dan kunjungan.
pub async fn resep_buat(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let props = props! {
        "frekuensi_resep" => json!([]),
        "dokters" => dokter_json().await?,
        "pasiens" => pasien_json().await?,
        "pendaftarans" => pendaftaran_json().await?,
    };
    Ok(inertia::render("module/apotek/resep/create", props))
}

/// Pilihan pasien untuk pemilih resep: id, nama, dan nomor rekam medis.
async fn pasien_json() -> laravel::Result<Vec<Value>> {
    Ok(crate::modules::pasien::Pasien::query()
        .order_by(crate::modules::pasien::Pasien::nama)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|p| json!({ "id": p.id, "nama": p.nama, "no_rm": p.no_rm }))
        .collect())
}

/// Pilihan kunjungan untuk pemilih episode resep: 50 terbaru beserta pasiennya.
async fn pendaftaran_json() -> laravel::Result<Vec<Value>> {
    Ok(crate::modules::pendaftaran::Pendaftaran::query()
        .order_by(crate::modules::pendaftaran::Pendaftaran::id.desc())
        .limit(50)
        .get()
        .await?
        .iter()
        .map(|k| {
            json!({
                "id": k.id,
                "nomor_register": k.nomor_register,
                "nomor_rm": k.nomor_rm,
                "tanggal_kujungan": k.tanggal_kujungan,
                "pasien_id": k.pasien_id,
            })
        })
        .collect())
}

/// Simpan resep draf beserta peringatan tingkat pertamanya.
pub async fn resep_simpan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<resep::Masukan>,
) -> laravel::Result<Redirect> {
    let resep = resep::tulis(input, pengguna.id).await?;
    let peringatan = verifikasi::peringatan(resep.id, None).await?;
    Ok(Redirect::to(format!("/apotek/resep/{}", resep.id))
        .with("success", format!("Resep {} disimpan sebagai draf.", resep.id))
        .with("peringatan", json!(peringatan)))
}

/// Detail resep beserta temuan gerbang.
pub async fn resep_detail(pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    let resep = resep::detail(id, None).await?;
    let izin = crate::modules::akses::izin_pengguna(pengguna.id).await?;
    let mut props = props! { "resep" => resep };
    props.insert(
        "permissions".to_owned(),
        json!({
            "verify": izin.boleh("apotek.resep_verify"),
            "bypass": izin.boleh("apotek.resep_bypass"),
            "batal": izin.boleh("apotek.resep_batal"),
        }),
    );
    props.insert(
        "sudahMempotongStok".to_owned(),
        json!(super::pengurang::sudah_mempotong("apotek_resep", id).await?),
    );
    Ok(inertia::render("module/apotek/resep/show", props))
}

/// Verifikasi resep; galat gerbang menjawab pesan lama.
pub async fn resep_verifikasi(
    pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<verifikasi::Masukan>,
) -> laravel::Result<Redirect> {
    // Izin dilewati dicek terpisah dari verifikasi agar petugas yang berwenang memverifikasi
    // tidak otomatis boleh melewati aturan.
    let boleh_bypass = crate::modules::akses::izin_pengguna(pengguna.id)
        .await?
        .boleh("apotek.resep_bypass");
    match verifikasi::verifikasi(id, pengguna.id, &input, boleh_bypass, None).await {
        Ok(_) => Ok(Redirect::back().with("success", "Resep diverifikasi.")),
        Err(galat) => Ok(Redirect::back().with("error", pesan(galat))),
    }
}

/// Batalkan resep; bila obat sudah diserahkan stoknya dikembalikan.
pub async fn resep_batal(
    pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<resep::MasukanBatal>,
) -> laravel::Result<Redirect> {
    match resep::batalkan(id, pengguna.id, &input.catatan).await {
        Ok(0) => Ok(Redirect::back().with("success", "Resep dibatalkan.")),
        Ok(jumlah) => Ok(Redirect::back().with(
            "success",
            format!("Resep dibatalkan dan stok obat dikembalikan ke {jumlah} batch."),
        )),
        Err(galat) => Ok(Redirect::back().with("error", pesan(galat))),
    }
}

/// Halaman depo farmasi.
pub async fn depo_index(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (daftar, ruangans) = depo::halaman().await?;
    Ok(inertia::render(
        "module/depo/index",
        props! { "daftar" => daftar, "ruangans" => ruangans },
    ))
}

/// Catat depo farmasi baru.
pub async fn depo_simpan(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<depo::Masukan>,
) -> laravel::Result<Redirect> {
    match depo::tambah(&input).await {
        Ok(()) => Ok(Redirect::back().with("success", "Depo farmasi ditambahkan.")),
        Err(galat) => Ok(Redirect::back().with("error", pesan(galat))),
    }
}

/// Tambah stok barang ke satu depo.
pub async fn depo_stok(
    _pengguna: Authenticated<User>,
    Params(depo_id): Params<i64>,
    Valid(input): Valid<depo::MasukanStok>,
) -> laravel::Result<Redirect> {
    depo::cari(depo_id).await?;
    match depo::tambah_stok(depo_id, &input).await {
        Ok(()) => Ok(Redirect::back().with("success", "Stok depo ditambahkan.")),
        Err(galat) => Ok(Redirect::back().with("error", pesan(galat))),
    }
}

/// Distribusikan stok keluar dari satu depo.
pub async fn depo_distribusi(
    _pengguna: Authenticated<User>,
    Params(depo_id): Params<i64>,
    Valid(input): Valid<depo::MasukanDistribusi>,
) -> laravel::Result<Redirect> {
    depo::cari(depo_id).await?;
    match depo::distribusi(depo_id, &input).await {
        Ok(sisa) => Ok(Redirect::back().with("success", format!("Stok didistribusikan. Sisa: {}.", format_sisa(sisa)))),
        Err(galat) => Ok(Redirect::back().with("error", pesan(galat))),
    }
}

/// API kode faktur resep.
pub async fn api_kode_faktur(_pengguna: Authenticated<User>) -> laravel::Result<Json<Value>> {
    Ok(Json(faktur::kode_faktur().await?))
}

/// API nomor pasien beli bebas.
pub async fn api_beli_bebas(_pengguna: Authenticated<User>) -> laravel::Result<Json<Value>> {
    Ok(Json(faktur::no_rm_bebas().await?))
}

/// API kode faktur beli bebas.
pub async fn api_kode_faktur_bebas(_pengguna: Authenticated<User>) -> laravel::Result<Json<Value>> {
    Ok(Json(faktur::kode_faktur_bebas().await?))
}

/// API harga obat per penjamin; harga jual klinik berasal dari gudang (titik kait).
pub async fn api_kode_obat(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanObat>,
) -> laravel::Result<Json<Value>> {
    let _ = &input;
    Ok(Json(
        json!({ "kode": Value::Null, "harga": Value::Null, "sumber_harga": "dasar", "nomor_sk_margin": Value::Null, "tanggal_sk_margin": Value::Null }),
    ))
}

/// Saringan obat tersedia untuk pemilih resep SOAP.
#[laravel::query]
pub struct MasukanObatTersedia {
    pub search: Option<String>,
    pub limit: Option<u64>,
}

/// API obat tersedia untuk pemilih resep SOAP; limit bawaan 20, paling banyak 50.
pub async fn api_obat_tersedia(
    _pengguna: Authenticated<User>,
    Query(input): Query<MasukanObatTersedia>,
) -> laravel::Result<Json<Value>> {
    let limit = input.limit.unwrap_or(20).min(50);
    let rows = stok::tersedia(input.search.as_deref(), limit).await?;

    Ok(Json(json!({ "success": true, "data": rows })))
}

/// Masukan pencarian harga; bentuknya sama dengan lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanObat {
    pub nama: Option<String>,
    pub penjamin: Option<String>,
    pub kode: Option<String>,
}

/// Sisa stok terformat seperti `LayananDepo` lama.
fn format_sisa(nilai: f64) -> String {
    let mut teks = format!("{nilai:.2}");
    while teks.ends_with('0') {
        teks.pop();
    }
    if teks.ends_with('.') {
        teks.pop();
    }
    teks
}

/// Pesan galat untuk flash `error`; detail pelanggaran tetap terbaca pengguna.
fn pesan(galat: laravel::Error) -> String {
    galat.to_string()
}

/// Pilihan dokter untuk halaman dan picker resep.
async fn dokter_json() -> laravel::Result<Vec<Value>> {
    Ok(crate::modules::sdm_payroll::Dokter::query()
        .order_by(crate::modules::sdm_payroll::Dokter::nama)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|d| json!({ "id": d.id, "nama": d.nama }))
        .collect())
}

/// Pilihan poli master.
async fn poli_json() -> laravel::Result<Vec<Value>> {
    Ok(crate::modules::master::Poli::query()
        .order_by(crate::modules::master::Poli::nama)
        .get()
        .await?
        .iter()
        .map(|p| json!({ "id": p.id, "nama": p.nama }))
        .collect())
}

/// Pilihan penjamin master.
async fn penjamin_json() -> laravel::Result<Vec<Value>> {
    Ok(crate::modules::master::Penjamin::query()
        .order_by(crate::modules::master::Penjamin::nama)
        .get()
        .await?
        .iter()
        .map(|p| json!({ "id": p.id, "nama": p.nama }))
        .collect())
}

/// Saringan cetak resep; `no_rawat` pada monitor adalah id resep domain apotek.
#[laravel::query]
pub struct SaringanPrintResep {
    pub no_rawat: Option<String>,
}

/// Data cetak salinan resep dari pasien aktif monitor; resep tak dikenal menjawab galat.
pub async fn api_print_resep(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<SaringanPrintResep>,
) -> laravel::Result<Json<Value>> {
    match monitor::pasien_aktif(saringan.no_rawat).await? {
        Some(patient) => Ok(Json(json!({ "status": "success", "data": patient }))),
        None => Ok(Json(json!({ "status": "error", "message": "Resep tidak ditemukan." }))),
    }
}

/// Halaman cetak salinan resep satu resep; peramban mencetaknya sendiri.
pub async fn resep_cetak(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    let patient = monitor::pasien_aktif(Some(id.to_string()))
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    Ok(inertia::render(
        "module/apotek/resep/cetak",
        props! { "patient" => patient },
    ))
}

/// Rute modul ini; urutannya sama dengan aplikasi lama.
pub fn routes(route: &mut Router) {
    route.prefix("/apotek").middleware(Authenticate).group(|route| {
        route.get("/", halaman);
        route.get("/pasien", cari_pasien);
    });
    route
        .prefix("/apotek")
        .middleware(Authenticate)
        .middleware(can("apotek.resep_create".to_owned()))
        .group(|route| {
            route.post("/add", terbit_faktur);
        });
    route.prefix("/apotek").middleware(Authenticate).group(|route| {
        route.get("/stok-bhp", halaman_stok_terbuka);
        route.post("/stok-terbuka", simpan_stok_terbuka);
        route.put("/stok-terbuka/{id}", ubah_stok_terbuka);
        route.post("/stok-terbuka/{id}/isi-ulang", isi_ulang);
        route.delete("/stok-terbuka/{id}", hapus_stok_terbuka);
        route.get("/copy-resep-viewer", viewer);
        route.post("/set-active-patient", atur_pasien_aktif);
    });

    route
        .prefix("/apotek")
        .middleware(Authenticate)
        .middleware(pastikan_modul("stok_apotek".to_owned()))
        .group(|route| {
            route.get("/stok-apotek", halaman_stok);
        });
    route
        .prefix("/apotek")
        .middleware(Authenticate)
        .middleware(pastikan_modul("stok_apotek".to_owned()))
        .middleware(can("apotek.stok_create".to_owned()))
        .group(|route| {
            route.post("/stok-apotek", simpan_stok);
        });

    routes_resep(route);
    routes_depo(route);
    routes_api(route);
}

/// Rute resep domain di balik gerbang modul `stok_apotek`, seperti grup lama.
fn routes_resep(route: &mut Router) {
    route
        .prefix("/apotek/resep")
        .middleware(Authenticate)
        .middleware(pastikan_modul("stok_apotek".to_owned()))
        .middleware(can("apotek.view".to_owned()))
        .group(|route| {
            route.get("/", resep_index);
            route.get("/{id}", resep_detail);
            route.get("/{id}/cetak", resep_cetak);
        });
    route
        .prefix("/apotek/resep")
        .middleware(Authenticate)
        .middleware(pastikan_modul("stok_apotek".to_owned()))
        .middleware(can("apotek.resep_create".to_owned()))
        .group(|route| {
            route.get("/create", resep_buat);
            route.post("/", resep_simpan);
        });
    route
        .prefix("/apotek/resep")
        .middleware(Authenticate)
        .middleware(pastikan_modul("stok_apotek".to_owned()))
        .middleware(can("apotek.resep_verify".to_owned()))
        .group(|route| {
            route.post("/{id}/verifikasi", resep_verifikasi);
        });
    route
        .prefix("/apotek/resep")
        .middleware(Authenticate)
        .middleware(pastikan_modul("stok_apotek".to_owned()))
        .middleware(can("apotek.resep_batal".to_owned()))
        .group(|route| {
            route.post("/{id}/batal", resep_batal);
        });
}

/// Rute depo farmasi di balik gerbang modul `depo_farmasi`.
fn routes_depo(route: &mut Router) {
    route
        .prefix("/depo")
        .middleware(Authenticate)
        .middleware(pastikan_modul("depo_farmasi".to_owned()))
        .middleware(can("depo.view".to_owned()))
        .group(|route| {
            route.get("/", depo_index);
        });
    route
        .prefix("/depo")
        .middleware(Authenticate)
        .middleware(pastikan_modul("depo_farmasi".to_owned()))
        .middleware(can("depo.kelola".to_owned()))
        .group(|route| {
            route.post("/", depo_simpan);
            route.post("/{depo_id}/stok", depo_stok);
        });
    route
        .prefix("/depo")
        .middleware(Authenticate)
        .middleware(pastikan_modul("depo_farmasi".to_owned()))
        .middleware(can("depo.distribusi".to_owned()))
        .group(|route| {
            route.post("/{depo_id}/distribusi", depo_distribusi);
        });
}

/// Rute `/api/apotek/*` yang diautentikasi dengan sesi (R-03).
fn routes_api(route: &mut Router) {
    route.prefix("/api/apotek").middleware(Authenticate).group(|route| {
        route.post("/kodeFaktur", api_kode_faktur);
        route.get("/BeliBebas", api_beli_bebas);
        route.get("/KodeFakturBeliBebas", api_kode_faktur_bebas);
        route.post("/kodeObat", api_kode_obat);
        route.get("/obat-tersedia", api_obat_tersedia);
        route.post("/hargaBebas", api_kode_obat);
        route.get("/print-resep", api_print_resep);
    });
}
