//! Handler layanan khusus: grup `layanan-khusus`, `cssd`, `bank-darah`, `jenazah`, `ambulance`,
//! `laundry`, `icu`, `hd`, `radioterapi`, `forensik`, dan `transplantasi` di `routes/web.php`.

use laravel::auth::Authenticate;
use laravel::http::Query;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::modules::akses::{User, can, pastikan_modul};

use super::{icu_hd, layanan, radio, transplantasi};

/// Masukan serah terima jenazah.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanKeluar {
    #[validate(required, one_of(["diambil", "dimakamkan"]))]
    pub status: String,
}

/// Masukan pencocokan antrean transplantasi.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanCocokkan {
    #[validate(required, one_of(["ginjal", "hati", "jantung", "paru"]))]
    pub organ: String,
    pub gol_darah: Option<String>,
}

/// Masukkan prop bersama halaman daftar: daftar, filters, dan pilihannya.
fn prop_daftar(props: &mut Props, daftar: Value, filters: Value, pilihan: Vec<(&str, Vec<Value>)>) {
    props.insert("daftar".to_owned(), daftar);
    props.insert("filters".to_owned(), filters);
    for (nama, isi) in pilihan {
        props.insert(nama.to_owned(), json!(isi));
    }
}

/// Saringan menjadi prop filters `{"q": ..}` seperti lama.
fn filters(saringan: &layanan::Saringan) -> Value {
    json!({ "q": saringan.q.clone().unwrap_or_default() })
}

/// Pilihan pasien untuk pemilih form.
async fn pilihan_pasien() -> laravel::Result<Vec<Value>> {
    Ok(crate::modules::pasien::Pasien::query()
        .order_by(crate::modules::pasien::Pasien::nama)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|p| json!({ "id": p.id, "nama": p.nama, "no_rm": p.no_rm }))
        .collect())
}

/// Rute modul ini; urutan dan izinnya sama dengan aplikasi lama.
pub fn routes(route: &mut Router) {
    routes_operasional(route);
    routes_icu_hd(route);
    routes_radio(route);
    routes_forensik(route);
    routes_transplantasi(route);
}

/// Rute enam layanan operasional.
fn routes_operasional(route: &mut Router) {
    routes_ruang(route);
    routes_cssd(route);
    routes_bank_darah(route);
    routes_jenazah(route);
    routes_ambulance(route);
    routes_laundry(route);
}

/// Rute ruang layanan khusus.
fn routes_ruang(route: &mut Router) {
    route
        .prefix("/layanan-khusus")
        .middleware(Authenticate)
        .middleware(pastikan_modul("layanan_khusus".to_owned()))
        .middleware(can("layanan_khusus.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_ruang);
        });
    route
        .prefix("/layanan-khusus")
        .middleware(Authenticate)
        .middleware(pastikan_modul("layanan_khusus".to_owned()))
        .middleware(can("layanan_khusus.kelola".to_owned()))
        .group(|route| {
            route.post("/", simpan_ruang);
            route.post("/{id}", ubah_ruang);
            route.delete("/{id}", hapus_ruang);
        });
}

/// Rute CSSD.
fn routes_cssd(route: &mut Router) {
    route
        .prefix("/cssd")
        .middleware(Authenticate)
        .middleware(pastikan_modul("cssd".to_owned()))
        .middleware(can("cssd.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_cssd);
        });
    route
        .prefix("/cssd")
        .middleware(Authenticate)
        .middleware(pastikan_modul("cssd".to_owned()))
        .middleware(can("cssd.kelola".to_owned()))
        .group(|route| {
            route.post("/", simpan_cssd);
            route.post("/{id}", ubah_cssd);
            route.delete("/{id}", hapus_cssd);
        });
}

/// Rute bank darah.
fn routes_bank_darah(route: &mut Router) {
    route
        .prefix("/bank-darah")
        .middleware(Authenticate)
        .middleware(pastikan_modul("bank_darah".to_owned()))
        .middleware(can("bank_darah.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_darah);
        });
    route
        .prefix("/bank-darah")
        .middleware(Authenticate)
        .middleware(pastikan_modul("bank_darah".to_owned()))
        .middleware(can("bank_darah.kelola".to_owned()))
        .group(|route| {
            route.post("/", simpan_darah);
            route.post("/{id}", ubah_darah);
            route.delete("/{id}", hapus_darah);
        });
}

/// Rute jenazah.
fn routes_jenazah(route: &mut Router) {
    route
        .prefix("/jenazah")
        .middleware(Authenticate)
        .middleware(pastikan_modul("jenazah".to_owned()))
        .middleware(can("jenazah.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_jenazah);
        });
    route
        .prefix("/jenazah")
        .middleware(Authenticate)
        .middleware(pastikan_modul("jenazah".to_owned()))
        .middleware(can("jenazah.kelola".to_owned()))
        .group(|route| {
            route.post("/", simpan_jenazah);
            route.post("/{id}", ubah_jenazah);
            route.delete("/{id}", hapus_jenazah);
            route.post("/{id}/keluar", keluarkan_jenazah);
        });
}

/// Rute ambulance.
fn routes_ambulance(route: &mut Router) {
    route
        .prefix("/ambulance")
        .middleware(Authenticate)
        .middleware(pastikan_modul("ambulance".to_owned()))
        .middleware(can("ambulance.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_ambulance);
        });
    route
        .prefix("/ambulance")
        .middleware(Authenticate)
        .middleware(pastikan_modul("ambulance".to_owned()))
        .middleware(can("ambulance.kelola".to_owned()))
        .group(|route| {
            route.post("/", simpan_ambulance);
            route.post("/{id}", ubah_ambulance);
            route.delete("/{id}", hapus_ambulance);
        });
}

/// Rute laundry.
fn routes_laundry(route: &mut Router) {
    route
        .prefix("/laundry")
        .middleware(Authenticate)
        .middleware(pastikan_modul("laundry".to_owned()))
        .middleware(can("laundry.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_laundry);
        });
    route
        .prefix("/laundry")
        .middleware(Authenticate)
        .middleware(pastikan_modul("laundry".to_owned()))
        .middleware(can("laundry.kelola".to_owned()))
        .group(|route| {
            route.post("/", simpan_laundry);
            route.post("/{id}", ubah_laundry);
            route.delete("/{id}", hapus_laundry);
        });
}

/// Rute ICU/HD di balik gerbang modul layanan khusus.
fn routes_icu_hd(route: &mut Router) {
    route
        .prefix("/icu")
        .middleware(Authenticate)
        .middleware(pastikan_modul("layanan_khusus".to_owned()))
        .middleware(can("layanan_khusus.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_icu);
        });
    route
        .prefix("/icu")
        .middleware(Authenticate)
        .middleware(pastikan_modul("layanan_khusus".to_owned()))
        .middleware(can("layanan_khusus.kelola".to_owned()))
        .group(|route| {
            route.post("/", simpan_icu);
        });
    route
        .prefix("/hd")
        .middleware(Authenticate)
        .middleware(pastikan_modul("layanan_khusus".to_owned()))
        .middleware(can("layanan_khusus.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_hd);
        });
    route
        .prefix("/hd")
        .middleware(Authenticate)
        .middleware(pastikan_modul("layanan_khusus".to_owned()))
        .middleware(can("layanan_khusus.kelola".to_owned()))
        .group(|route| {
            route.post("/", simpan_hd);
            route.post("/{id}/selesai", selesai_hd);
            route.post("/{id}/batal", batal_hd);
        });
}

/// Rute radioterapi di balik gerbang modulnya.
fn routes_radio(route: &mut Router) {
    route
        .prefix("/radioterapi")
        .middleware(Authenticate)
        .middleware(pastikan_modul("radioterapi".to_owned()))
        .middleware(can("radioterapi.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_radioterapi);
        });
    route
        .prefix("/radioterapi")
        .middleware(Authenticate)
        .middleware(pastikan_modul("radioterapi".to_owned()))
        .middleware(can("radioterapi.jadwal".to_owned()))
        .group(|route| {
            route.post("/", simpan_radioterapi);
            route.post("/{id}/selesai", selesai_radioterapi);
            route.post("/{id}/batal", batal_radioterapi);
        });
}

/// Rute visum forensik di balik gerbang modulnya.
fn routes_forensik(route: &mut Router) {
    route
        .prefix("/forensik")
        .middleware(Authenticate)
        .middleware(pastikan_modul("forensik".to_owned()))
        .middleware(can("forensik.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_visum);
        });
    route
        .prefix("/forensik")
        .middleware(Authenticate)
        .middleware(pastikan_modul("forensik".to_owned()))
        .middleware(can("forensik.create".to_owned()))
        .group(|route| {
            route.post("/", simpan_visum);
            route.post("/{id}/final", finalkan_visum);
        });
}

/// Rute transplantasi di balik gerbang modulnya.
fn routes_transplantasi(route: &mut Router) {
    route
        .prefix("/transplantasi")
        .middleware(Authenticate)
        .middleware(pastikan_modul("transplantasi".to_owned()))
        .middleware(can("transplantasi.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_transplantasi);
        });
    route
        .prefix("/transplantasi")
        .middleware(Authenticate)
        .middleware(pastikan_modul("transplantasi".to_owned()))
        .middleware(can("transplantasi.create".to_owned()))
        .group(|route| {
            route.post("/", simpan_transplantasi);
            route.post("/cocokkan", cocokkan_transplantasi);
        });
}

/// Halaman ruang layanan khusus; ruangans kosong sampai modul rawat inap tersambung (titik kait).
pub async fn halaman_ruang(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<layanan::Saringan>,
) -> laravel::Result<Page> {
    let mut props = props! {};
    prop_daftar(
        &mut props,
        json!(layanan::halaman_ruang(&saringan).await?),
        filters(&saringan),
        vec![("ruangans", Vec::new())],
    );
    Ok(inertia::render("module/layanan-khusus/index", props))
}

pub async fn simpan_ruang(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<layanan::MasukanRuang>,
) -> laravel::Result<Redirect> {
    layanan::tambah_ruang(&masukan).await?;
    Ok(Redirect::back().with("success", "Ruang layanan khusus berhasil ditambahkan."))
}

pub async fn ubah_ruang(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(masukan): Valid<layanan::MasukanRuang>,
) -> laravel::Result<Redirect> {
    layanan::ubah_ruang(id, &masukan).await?;
    Ok(Redirect::back().with("success", "Ruang layanan khusus berhasil diperbarui."))
}

pub async fn hapus_ruang(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    layanan::hapus_ruang(id).await?;
    Ok(Redirect::back().with("success", "Ruang layanan khusus berhasil dihapus."))
}

pub async fn halaman_cssd(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<layanan::Saringan>,
) -> laravel::Result<Page> {
    let mut props = props! {};
    prop_daftar(
        &mut props,
        json!(layanan::halaman_cssd(&saringan).await?),
        filters(&saringan),
        vec![],
    );
    Ok(inertia::render("module/cssd/index", props))
}

pub async fn simpan_cssd(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<layanan::MasukanCssd>,
) -> laravel::Result<Redirect> {
    layanan::tambah_cssd(&masukan).await?;
    Ok(Redirect::back().with("success", "Paket CSSD berhasil ditambahkan."))
}

pub async fn ubah_cssd(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(masukan): Valid<layanan::MasukanCssd>,
) -> laravel::Result<Redirect> {
    layanan::ubah_cssd(id, &masukan).await?;
    Ok(Redirect::back().with("success", "Paket CSSD berhasil diperbarui."))
}

pub async fn hapus_cssd(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    layanan::hapus_cssd(id).await?;
    Ok(Redirect::back().with("success", "Paket CSSD berhasil dihapus."))
}

pub async fn halaman_darah(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<layanan::Saringan>,
) -> laravel::Result<Page> {
    let mut props = props! {};
    prop_daftar(
        &mut props,
        json!(layanan::halaman_darah(&saringan).await?),
        filters(&saringan),
        vec![],
    );
    Ok(inertia::render("module/bank-darah/index", props))
}

pub async fn simpan_darah(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<layanan::MasukanDarah>,
) -> laravel::Result<Redirect> {
    layanan::tambah_darah(&masukan).await?;
    Ok(Redirect::back().with("success", "Stok bank darah berhasil ditambahkan."))
}

pub async fn ubah_darah(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(masukan): Valid<layanan::MasukanDarah>,
) -> laravel::Result<Redirect> {
    layanan::ubah_darah(id, &masukan).await?;
    Ok(Redirect::back().with("success", "Stok bank darah berhasil diperbarui."))
}

pub async fn hapus_darah(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    layanan::hapus_darah(id).await?;
    Ok(Redirect::back().with("success", "Stok bank darah berhasil dihapus."))
}

/// Halaman jenazah: daftar dan pilihan pasien; ruangans kosong (titik kait rawat inap).
pub async fn halaman_jenazah(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<layanan::Saringan>,
) -> laravel::Result<Page> {
    let daftar = layanan::halaman_jenazah(&saringan).await?;
    let daftar_pasien: Vec<Value> = crate::modules::pasien::Pasien::query()
        .order_by(crate::modules::pasien::Pasien::nama)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|p| json!({ "id": p.id, "nama": p.nama, "no_rm": p.no_rm }))
        .collect();
    let mut props = props! {};
    prop_daftar(
        &mut props,
        json!(daftar),
        filters(&saringan),
        vec![("pasiens", daftar_pasien), ("ruangans", Vec::new())],
    );
    Ok(inertia::render("module/jenazah/index", props))
}

pub async fn simpan_jenazah(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<layanan::MasukanJenazah>,
) -> laravel::Result<Redirect> {
    layanan::tambah_jenazah(&masukan).await?;
    Ok(Redirect::back().with("success", "Data penitipan jenazah berhasil ditambahkan."))
}

pub async fn ubah_jenazah(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(masukan): Valid<layanan::MasukanJenazah>,
) -> laravel::Result<Redirect> {
    layanan::ubah_jenazah(id, &masukan).await?;
    Ok(Redirect::back().with("success", "Data penitipan jenazah berhasil diperbarui."))
}

pub async fn hapus_jenazah(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    layanan::hapus_jenazah(id).await?;
    Ok(Redirect::back().with("success", "Data penitipan jenazah berhasil dihapus."))
}

pub async fn keluarkan_jenazah(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(masukan): Valid<MasukanKeluar>,
) -> laravel::Result<Redirect> {
    layanan::keluarkan_jenazah(id, &masukan.status).await?;
    Ok(Redirect::back().with("success", "Jenazah dicatat keluar."))
}

/// Halaman ambulance: daftar dan pilihan pegawai sebagai supir.
pub async fn halaman_ambulance(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<layanan::Saringan>,
) -> laravel::Result<Page> {
    let supirs: Vec<Value> = crate::modules::sdm_payroll::Staff::query()
        .order_by(crate::modules::sdm_payroll::Staff::nama)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|s| json!({ "id": s.id, "nama": s.nama }))
        .collect();
    let mut props = props! {};
    prop_daftar(
        &mut props,
        json!(layanan::halaman_ambulance(&saringan).await?),
        filters(&saringan),
        vec![("supirs", supirs)],
    );
    Ok(inertia::render("module/ambulance/index", props))
}

pub async fn simpan_ambulance(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<layanan::MasukanAmbulance>,
) -> laravel::Result<Redirect> {
    match layanan::tambah_ambulance(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Armada ambulance berhasil ditambahkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn ubah_ambulance(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(masukan): Valid<layanan::MasukanAmbulance>,
) -> laravel::Result<Redirect> {
    match layanan::ubah_ambulance(id, &masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Armada ambulance berhasil diperbarui.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn hapus_ambulance(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    layanan::hapus_ambulance(id).await?;
    Ok(Redirect::back().with("success", "Armada ambulance berhasil dihapus."))
}

pub async fn halaman_laundry(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<layanan::Saringan>,
) -> laravel::Result<Page> {
    let mut props = props! {};
    prop_daftar(
        &mut props,
        json!(layanan::halaman_laundry(&saringan).await?),
        filters(&saringan),
        vec![],
    );
    Ok(inertia::render("module/laundry/index", props))
}

pub async fn simpan_laundry(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<layanan::MasukanLaundry>,
) -> laravel::Result<Redirect> {
    layanan::tambah_laundry(&masukan).await?;
    Ok(Redirect::back().with("success", "Catatan laundry berhasil ditambahkan."))
}

pub async fn ubah_laundry(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(masukan): Valid<layanan::MasukanLaundry>,
) -> laravel::Result<Redirect> {
    layanan::ubah_laundry(id, &masukan).await?;
    Ok(Redirect::back().with("success", "Catatan laundry berhasil diperbarui."))
}

pub async fn hapus_laundry(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    layanan::hapus_laundry(id).await?;
    Ok(Redirect::back().with("success", "Catatan laundry berhasil dihapus."))
}

/// Halaman penilaian ICU.
pub async fn halaman_icu(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (daftar, ruangs) = icu_hd::halaman_icu().await?;
    let daftar_pasien = pilihan_pasien().await?;
    Ok(inertia::render(
        "module/icu/index",
        props! { "daftar" => daftar, "ruangs" => ruangs, "pasiens" => daftar_pasien },
    ))
}

pub async fn simpan_icu(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<icu_hd::MasukanIcu>,
) -> laravel::Result<Redirect> {
    match icu_hd::nilai_icu(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Penilaian ICU berhasil disimpan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Halaman jadwal HD.
pub async fn halaman_hd(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (daftar, ruangs) = icu_hd::halaman_hd().await?;
    let daftar_pasien = pilihan_pasien().await?;
    Ok(inertia::render(
        "module/hd/index",
        props! { "daftar" => daftar, "ruangs" => ruangs, "pasiens" => daftar_pasien },
    ))
}

pub async fn simpan_hd(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<icu_hd::MasukanHd>,
) -> laravel::Result<Redirect> {
    match icu_hd::jadwalkan_hd(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Jadwal HD berhasil dibuat.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn selesai_hd(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match icu_hd::selesaikan_hd(id).await {
        Ok(()) => Ok(Redirect::back().with("success", "Jadwal HD ditandai selesai.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn batal_hd(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match icu_hd::batalkan_hd(id).await {
        Ok(()) => Ok(Redirect::back().with("success", "Jadwal HD dibatalkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Halaman fraksi radioterapi.
pub async fn halaman_radioterapi(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let daftar_pasien = pilihan_pasien().await?;
    Ok(inertia::render(
        "module/radioterapi/index",
        props! { "daftar" => radio::halaman_radioterapi().await?, "pasiens" => daftar_pasien },
    ))
}

pub async fn simpan_radioterapi(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<radio::MasukanRadioterapi>,
) -> laravel::Result<Redirect> {
    match radio::jadwalkan(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Jadwal radioterapi berhasil dibuat.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn selesai_radioterapi(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match radio::selesaikan(id).await {
        Ok(()) => Ok(Redirect::back().with("success", "Fraksi radioterapi ditandai selesai.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn batal_radioterapi(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match radio::batalkan(id).await {
        Ok(()) => Ok(Redirect::back().with("success", "Fraksi radioterapi dibatalkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Halaman surat visum forensik.
pub async fn halaman_visum(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let daftar_pasien = pilihan_pasien().await?;
    let daftar_dokter: Vec<Value> = crate::modules::sdm_payroll::Dokter::query()
        .order_by(crate::modules::sdm_payroll::Dokter::nama)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|d| json!({ "id": d.id, "nama": d.nama }))
        .collect();
    Ok(inertia::render(
        "module/forensik/index",
        props! { "daftar" => radio::halaman_visum().await?, "pasiens" => daftar_pasien, "dokters" => daftar_dokter },
    ))
}

pub async fn simpan_visum(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<radio::MasukanVisum>,
) -> laravel::Result<Redirect> {
    match radio::buat_visum(&masukan).await {
        Ok(()) => Ok(Redirect::back().with("success", "Visum berhasil dibuat.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

pub async fn finalkan_visum(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    match radio::finalkan(id).await {
        Ok(()) => Ok(Redirect::back().with("success", "Visum difinalkan dan terkunci.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Halaman antrean transplantasi.
pub async fn halaman_transplantasi(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let daftar_pasien = pilihan_pasien().await?;
    Ok(inertia::render(
        "module/transplantasi/index",
        props! { "antreans" => transplantasi::halaman().await?, "pasiens" => daftar_pasien },
    ))
}

pub async fn simpan_transplantasi(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<transplantasi::Masukan>,
) -> laravel::Result<Redirect> {
    transplantasi::daftar(&masukan).await?;
    Ok(Redirect::back().with("success", "Antrean transplantasi berhasil ditambahkan."))
}

pub async fn cocokkan_transplantasi(
    _pengguna: Authenticated<User>,
    Valid(masukan): Valid<MasukanCocokkan>,
) -> laravel::Result<Redirect> {
    match transplantasi::cocokkan(&masukan.organ, masukan.gol_darah.as_deref()).await? {
        None => Ok(Redirect::back().with("error", "Tidak ada antrean yang cocok.")),
        Some(_) => Ok(Redirect::back().with("success", "Antrean cocok ditemukan.")),
    }
}
