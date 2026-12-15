//! Handler sdm_payroll: menerjemahkan HTTP menjadi panggilan aksi. Path, prop, dan balasannya
//! sama dengan aplikasi lama (grup `sdm`, `residensi`, `penelitian` di `routes/web.php`, dan
//! `/datamaster/medis/subspesialis-mapping*`).

use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::{Valid, ValidRequest, invalid};
use serde_json::{Value, json};

use super::models::{Dokter, Staff};
use crate::adaptor::waktu::sekarang;
use crate::kernel::waktu::{setempat, tanggal};
use crate::modules::akses::{
    Posker, User, can, daftar_semua_izin, izin_dasar_pengguna, izin_pengguna, pastikan_modul, simpan_override_izin,
};

use super::baris::{Saringan, pilihan_pegawai};
use super::{dokter, jadwal, lisensi, payroll, pegawai, pemetaan, penelitian, perawat, residensi};

/// Halaman daftar staff.
pub async fn halaman_staff(request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<Saringan>().await?;
    let (staffs, statistik) = pegawai::halaman(&saringan).await?;

    let mut props: Props = props! {};
    isi_pilihan(&mut props, pilihan_pegawai().await?);
    let mut nilai = serde_json::to_value(&statistik).expect("statistik terserialisasi");
    nilai["staffs"] = serde_json::to_value(&staffs).expect("halaman terserialisasi");
    isi_prop(&mut props, nilai);

    Ok(inertia::render("module/sdm/staff/index", props))
}

/// Halaman daftar dokter.
pub async fn halaman_dokter(request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<Saringan>().await?;
    let (dokters, statistik) = dokter::halaman(&saringan).await?;

    let mut props: Props = props! {};
    let mut pilihan = pilihan_pegawai().await?;
    let poli: Vec<Value> = crate::modules::master::Poli::query()
        .order_by(crate::modules::master::Poli::nama)
        .get()
        .await?
        .into_iter()
        .map(|p| json!({ "id": p.id, "nama": p.nama }))
        .collect();
    pilihan["poli"] = json!(poli);
    isi_pilihan(&mut props, pilihan);
    let mut nilai = serde_json::to_value(&statistik).expect("statistik terserialisasi");
    nilai["dokters"] = serde_json::to_value(&dokters).expect("halaman terserialisasi");
    isi_prop(&mut props, nilai);

    Ok(inertia::render("module/sdm/dokter/index", props))
}

/// Halaman daftar perawat.
pub async fn halaman_perawat(request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<Saringan>().await?;
    let (perawats, statistik) = perawat::halaman(&saringan).await?;

    let mut props: Props = props! {};
    isi_pilihan(&mut props, pilihan_pegawai().await?);
    let mut nilai = serde_json::to_value(&statistik).expect("statistik terserialisasi");
    nilai["perawats"] = serde_json::to_value(&perawats).expect("halaman terserialisasi");
    isi_prop(&mut props, nilai);

    Ok(inertia::render("module/sdm/perawat/index", props))
}

/// Tambahkan, ubah, hapus staff; pesannya sama untuk ketiganya seperti lama.
pub async fn simpan_staff(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<pegawai::Masukan>,
) -> laravel::Result<Redirect> {
    pegawai::tambah(input).await?;
    Ok(Redirect::back().with("success", "Data staff berhasil ditambahkan!"))
}

pub async fn ubah_staff(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<pegawai::Masukan>,
) -> laravel::Result<Redirect> {
    pegawai::perbarui(id, input).await?;
    Ok(Redirect::back().with("success", "Data staff berhasil diperbarui!"))
}

pub async fn hapus_staff(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    pegawai::hapus(id).await?;
    Ok(Redirect::back().with("success", "Data staff berhasil dihapus!"))
}

/// Akses akun staff untuk modal atur akses: akun tertaut, posker, peran, izin dasar, izin
/// efektifnya sekarang, dan seluruh izin yang ada.
pub async fn akses_staff(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    let semua = daftar_semua_izin().await?;
    let Some(staff) = Staff::find(id).await? else {
        return Ok(Json(json!({
            "akun": null, "posker": null, "peran": Vec::<String>::new(),
            "izin_dasar": Vec::<String>::new(), "izin_efektif": Vec::<String>::new(), "semua_izin": semua,
            "pesan": "Data staff tidak ditemukan.",
        })));
    };

    let posker = match staff.status_pegawaian {
        Some(posker_id) => Posker::find(posker_id).await?.map(|p| p.nama),
        None => None,
    };
    let (akun, peran, dasar, efektif) = match staff.user_id {
        Some(user_id) => {
            let pengguna = User::find(user_id).await?;
            let izin = izin_pengguna(user_id).await?;
            let akun =
                pengguna.map(|u| json!({ "id": u.id, "name": u.name, "username": u.username, "email": u.email }));
            (
                akun,
                izin.peran().to_vec(),
                izin_dasar_pengguna(user_id).await?,
                izin.daftar().map(ToOwned::to_owned).collect::<Vec<String>>(),
            )
        }
        None => (None, Vec::new(), Vec::new(), Vec::new()),
    };

    Ok(Json(json!({
        "akun": akun, "posker": posker, "peran": peran,
        "izin_dasar": dasar, "izin_efektif": efektif, "semua_izin": semua,
    })))
}

/// Simpan izin efektif akun staff sebagai override atas izin dasar poskernya.
pub async fn simpan_akses_staff(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<pegawai::MasukanAkses>,
) -> laravel::Result<Json<Value>> {
    let Some(staff) = Staff::find(id).await? else {
        invalid!(msg => "Data staff tidak ditemukan.");
    };
    let Some(user_id) = staff.user_id else {
        invalid!(msg => "Staff ini belum memiliki akun pengguna.");
    };
    simpan_override_izin(user_id, &input.izin).await?;

    Ok(Json(json!({ "ok": true })))
}

/// Tambahkan, ubah, hapus, dan verifikasi dokter; pesannya sama seperti lama.
pub async fn simpan_dokter(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<dokter::Masukan>,
) -> laravel::Result<Redirect> {
    dokter::tambah(input).await?;
    Ok(Redirect::back().with(
        "success",
        "Data dokter berhasil ditambahkan, namun masih perlu dilengkapi!",
    ))
}

pub async fn ubah_dokter(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<dokter::Masukan>,
) -> laravel::Result<Redirect> {
    let status = dokter::perbarui(id, input).await?;
    let pesan = if status == super::kelengkapan::VerifikasiDokter::Lengkap {
        "Data dokter berhasil diperbarui dan terverifikasi!"
    } else {
        "Data dokter berhasil diperbarui, namun masih perlu dilengkapi!"
    };
    Ok(Redirect::back().with("success", pesan))
}

pub async fn hapus_dokter(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    dokter::hapus(id).await?;
    Ok(Redirect::back().with("success", "Data dokter berhasil dihapus!"))
}

pub async fn verifikasi_dokter(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<dokter::MasukanVerifikasiDokter>,
) -> laravel::Result<Redirect> {
    dokter::verifikasi(input).await?;
    Ok(Redirect::back().with("success", "Data verifikasi dokter berhasil disimpan."))
}

/// Jadwal dokter; jam yang tidak sah menjawab pesan galat seperti lama. Pemanggil JSON
/// (modal kalender) menerima balasan JSON langsung agar galatnya tidak tertelan redirect.
pub async fn simpan_jadwal(
    _pengguna: Authenticated<User>,
    input: ValidRequest<jadwal::Masukan>,
) -> laravel::Result<Response> {
    let (input, request) = input.into_parts();
    // `accepts` bernilai true bila Accept absen; `prefers` None — form biasa harus redirect.
    let terima_json = request.prefers(&["application/json"]).is_some();
    match jadwal::simpan(input).await? {
        Ok(()) => {
            if terima_json {
                Ok(Json(json!({
                    "success": true,
                    "message": "Jadwal dokter berhasil disimpan.",
                }))
                .into_response())
            } else {
                Ok(Redirect::back()
                    .with("success", "Jadwal dokter berhasil disimpan.")
                    .into_response())
            }
        }
        Err(pesan) => {
            if terima_json {
                Ok(Json(json!({ "success": false, "message": pesan }))
                    .with_status(422)
                    .into_response())
            } else {
                Ok(Redirect::back().with("error", pesan).into_response())
            }
        }
    }
}

pub async fn hapus_jadwal(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<jadwal::MasukanHapus>,
) -> laravel::Result<Redirect> {
    jadwal::hapus(input.dokter_id, &input.hari).await?;
    Ok(Redirect::back().with("success", "Jadwal dokter dihapus."))
}

/// Tambahkan, ubah, hapus, dan verifikasi perawat; pesannya sama seperti lama.
pub async fn simpan_perawat(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<perawat::Masukan>,
) -> laravel::Result<Redirect> {
    perawat::tambah(input).await?;
    Ok(Redirect::back().with("success", "Data perawat berhasil ditambahkan!"))
}

pub async fn ubah_perawat(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<perawat::Masukan>,
) -> laravel::Result<Redirect> {
    perawat::perbarui(id, input).await?;
    Ok(Redirect::back().with("success", "Data perawat berhasil diperbarui!"))
}

pub async fn hapus_perawat(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    perawat::hapus(id).await?;
    Ok(Redirect::back().with("success", "Data perawat berhasil dihapus!"))
}

pub async fn verifikasi_perawat(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<perawat::MasukanVerifikasi>,
) -> laravel::Result<Redirect> {
    perawat::verifikasi(input).await?;
    Ok(Redirect::back().with("success", "Data verifikasi perawat berhasil disimpan."))
}

/// Halaman lisensi.
pub async fn halaman_lisensi(request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<lisensi::Saringan>().await?;
    let isi = lisensi::halaman(&saringan, tanggal(sekarang()).expect("tanggal sah")).await?;

    let mut props: Props = props! {};
    isi_prop(&mut props, serde_json::to_value(&isi).expect("lisensi terserialisasi"));
    Ok(inertia::render("module/sdm/lisensi/index", props))
}

/// Catat lisensi baru; pesannya memakai nomor dan nama dokternya seperti lama.
pub async fn simpan_lisensi(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<lisensi::Masukan>,
) -> laravel::Result<Redirect> {
    let nama = Dokter::find(input.dokter_id).await?.map(|d| d.nama).unwrap_or_default();
    let nomor = input.nomor.clone();
    lisensi::simpan(input).await?;
    Ok(Redirect::back().with("success", format!("Lisensi {nomor} tercatat untuk {nama}.")))
}

/// Halaman pemetaan dokter ke subspesialis.
pub async fn halaman_pemetaan() -> laravel::Result<Page> {
    let isi = pemetaan::halaman().await?;
    let mut props: Props = props! {};
    isi_prop(&mut props, serde_json::to_value(&isi).expect("pemetaan terserialisasi"));
    Ok(inertia::render("module/master/medis/subspesialis/index", props))
}

/// Pasang dan lepas dokter dari subspesialis; pesannya sama seperti lama.
pub async fn pasang_pemetaan(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<pemetaan::MasukanPasang>,
) -> laravel::Result<Redirect> {
    pemetaan::pasang(input).await?;
    Ok(Redirect::back().with("success", "Dokter berhasil dipasang ke subspesialis"))
}

pub async fn lepas_pemetaan(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<pemetaan::MasukanLepas>,
) -> laravel::Result<Redirect> {
    pemetaan::lepas(input).await?;
    Ok(Redirect::back().with("success", "Dokter berhasil dilepas dari subspesialis"))
}

/// Halaman payroll.
pub async fn halaman_payroll(pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let isi = payroll::halaman(pengguna.id, tanggal(sekarang()).expect("tanggal sah")).await?;
    let mut props: Props = props! {};
    isi_prop(&mut props, serde_json::to_value(&isi).expect("payroll terserialisasi"));
    Ok(inertia::render("module/payroll/index", props))
}

/// Pegajian gaji; selesai tanpa pesan seperti lama.
pub async fn simpan_gaji(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<payroll::MasukanPegajian>,
) -> laravel::Result<Redirect> {
    payroll::pegajian(input).await?;
    Ok(Redirect::back())
}

/// Absen masuk atau keluar.
pub async fn catat_absensi(
    pengguna: Authenticated<User>,
    Valid(input): Valid<payroll::MasukanAbsensi>,
) -> laravel::Result<Redirect> {
    let saat = sekarang();
    payroll::absensi(
        pengguna.id,
        &input.jenis,
        input.waktu.as_deref(),
        tanggal(saat).expect("tanggal sah"),
        setempat(saat).expect("zona sah").time(),
    )
    .await?;
    Ok(Redirect::back())
}

/// Ajukan cuti; selesai tanpa pesan seperti lama.
pub async fn simpan_cuti(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<payroll::MasukanCuti>,
) -> laravel::Result<Redirect> {
    payroll::cuti_tambah(input).await?;
    Ok(Redirect::back())
}

/// Setujui atau tolak cuti; penolakan aturan menjawab pesan galat seperti lama.
pub async fn verifikasi_cuti(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<payroll::MasukanVerifikasiCuti>,
) -> laravel::Result<Redirect> {
    let status = input.status.clone();
    let hasil = payroll::cuti_verifikasi(id, input).await?;
    match hasil {
        Ok(()) => Ok(Redirect::back().with("success", format!("Cuti {status}."))),
        Err(pesan) => Ok(Redirect::back().with("error", pesan)),
    }
}

/// Rekonsiliasi PPh 21; hasilnya disampaikan lewat pesan sukses atau galat.
pub async fn rekonsiliasi(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<payroll::MasukanRekonsiliasi>,
) -> laravel::Result<Redirect> {
    let hasil = payroll::rekonsiliasi(input.user_id, input.tahun, tanggal(sekarang()).expect("tanggal sah")).await?;
    match hasil {
        Ok(pesan) => Ok(Redirect::back().with("success", pesan)),
        Err(pesan) => Ok(Redirect::back().with("error", pesan)),
    }
}

/// Tutup periode payroll; rutenya ada seperti lama meski tidak dipanggil UI.
pub async fn tutup_periode(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    payroll::tutup(id).await?;
    Ok(Redirect::back())
}

/// Halaman residensi.
pub async fn halaman_residensi() -> laravel::Result<Page> {
    let isi = residensi::halaman().await?;
    let mut props: Props = props! {};
    props.insert(
        "jadwals".to_owned(),
        serde_json::to_value(&isi).expect("jadwal terserialisasi"),
    );
    Ok(inertia::render("module/residensi/index", props))
}

/// Jadwalkan residen; bentrok menjawab pesan galat seperti lama.
pub async fn simpan_residensi(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<residensi::Masukan>,
) -> laravel::Result<Redirect> {
    let hasil = residensi::jadwalkan(input).await?;
    match hasil {
        Ok(()) => Ok(Redirect::back().with("success", "Jadwal residensi berhasil dibuat.")),
        Err(pesan) => Ok(Redirect::back().with("error", pesan)),
    }
}

/// Sahkan logbook residen.
pub async fn verifikasi_logbook(pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let hasil = residensi::verifikasi_logbook(id, pengguna.id).await?;
    match hasil {
        Ok(()) => Ok(Redirect::back().with("success", "Logbook berhasil diverifikasi.")),
        Err(pesan) => Ok(Redirect::back().with("error", pesan)),
    }
}

/// Halaman penelitian.
pub async fn halaman_penelitian() -> laravel::Result<Page> {
    let isi = penelitian::halaman().await?;
    let mut props: Props = props! {};
    props.insert(
        "penelitians".to_owned(),
        serde_json::to_value(&isi).expect("penelitian terserialisasi"),
    );
    Ok(inertia::render("module/penelitian/index", props))
}

/// Buat usulan penelitian; pesannya sama seperti lama.
pub async fn simpan_penelitian(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<penelitian::MasukanBuat>,
) -> laravel::Result<Redirect> {
    penelitian::buat(input).await?;
    Ok(Redirect::back().with("success", "Penelitian berhasil dibuat."))
}

/// Ubah status penelitian; alur yang tidak sah menjawab pesan galat seperti lama.
pub async fn ubah_status_penelitian(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<penelitian::MasukanStatus>,
) -> laravel::Result<Redirect> {
    let hasil = penelitian::ubah_status(id, input).await?;
    match hasil {
        Ok(()) => Ok(Redirect::back().with("success", "Status penelitian berhasil diubah.")),
        Err(pesan) => Ok(Redirect::back().with("error", pesan)),
    }
}

/// disajikan framework di `/storage/..` dari disk `public`, seperti simbol tautan lama.
pub fn routes(route: &mut Router) {
    routes_halaman(route);
    routes_pegawai(route);
    routes_payroll(route);
    routes_lainnya(route);
}

/// Halaman-halaman yang cukup dengan izin lihat.
fn routes_halaman(route: &mut Router) {
    route
        .prefix("/sdm")
        .middleware(Authenticate)
        .middleware(can("sdm.view".to_owned()))
        .group(|route| {
            route.get("/staff", halaman_staff);
            route.get("/dokter", halaman_dokter);
            route.get("/perawat", halaman_perawat);
            route.get("/lisensi", halaman_lisensi);
        });
    // Halaman payroll memakai izin `sdm.view` saja seperti lama; tidak ada gerbang modulnya.
    route
        .prefix("/sdm")
        .middleware(Authenticate)
        .middleware(can("sdm.view".to_owned()))
        .group(|route| {
            route.get("/payroll", halaman_payroll);
        });
}

/// Rute mengubah data staff, dokter, perawat, dan lisensi.
fn routes_pegawai(route: &mut Router) {
    route
        .prefix("/sdm")
        .middleware(Authenticate)
        .middleware(can("sdm.staff".to_owned()))
        .group(|route| {
            route.post("/staff", simpan_staff);
            route.post("/staff/{id}", ubah_staff);
            route.delete("/staff/{id}", hapus_staff);
            route.get("/staff/{id}/akses", akses_staff);
            route.post("/staff/{id}/akses", simpan_akses_staff);
        });
    route
        .prefix("/sdm")
        .middleware(Authenticate)
        .middleware(can("sdm.dokter".to_owned()))
        .group(|route| {
            route.post("/dokter", simpan_dokter);
            route.post("/dokter/{id}", ubah_dokter);
            route.delete("/dokter/{id}", hapus_dokter);
            route.post("/dokter/verifikasi", verifikasi_dokter);
            route.post("/dokter/jadwal", simpan_jadwal);
            route.delete("/dokter/jadwal", hapus_jadwal);
        });
    route
        .prefix("/sdm")
        .middleware(Authenticate)
        .middleware(can("sdm.perawat".to_owned()))
        .group(|route| {
            route.post("/perawat", simpan_perawat);
            route.post("/perawat/{id}", ubah_perawat);
            route.delete("/perawat/{id}", hapus_perawat);
            route.post("/perawat/verifikasi", verifikasi_perawat);
        });
    route
        .prefix("/sdm")
        .middleware(Authenticate)
        .middleware(can("sdm.lisensi".to_owned()))
        .group(|route| {
            route.post("/lisensi", simpan_lisensi);
        });
}

/// Rute payroll: pegajian gaji, kehadiran, cuti, rekonsiliasi, dan penutupan periode.
fn routes_payroll(route: &mut Router) {
    route
        .prefix("/sdm")
        .middleware(Authenticate)
        .middleware(can("sdm.payroll".to_owned()))
        .group(|route| {
            route.post("/payroll", simpan_gaji);
            route.post("/payroll/absensi", catat_absensi);
            route.post("/payroll/cuti", simpan_cuti);
            route.post("/payroll/cuti/{id}/verifikasi", verifikasi_cuti);
            route.post("/payroll/rekonsiliasi", rekonsiliasi);
            route.post("/payroll/{id}/tutup", tutup_periode);
        });
}

/// Rute pemetaan subspesialis, residensi, dan penelitian.
fn routes_lainnya(route: &mut Router) {
    routes_pemetaan(route);
    routes_residensi(route);
    routes_penelitian(route);
}

/// Rute pemetaan dokter ke subspesialis.
fn routes_pemetaan(route: &mut Router) {
    route
        .prefix("/datamaster/medis")
        .middleware(Authenticate)
        .middleware(can("master_data.view".to_owned()))
        .group(|route| {
            route.get("/subspesialis-mapping", halaman_pemetaan);
        });
    route
        .prefix("/datamaster/medis")
        .middleware(Authenticate)
        .middleware(can("master_data.medis".to_owned()))
        .group(|route| {
            route.post("/subspesialis-mapping/pasang", pasang_pemetaan);
            route.delete("/subspesialis-mapping/lepas", lepas_pemetaan);
        });
}

/// Rute residensi: jadwal per izinnya di balik gerbang modul.
fn routes_residensi(route: &mut Router) {
    route
        .prefix("/residensi")
        .middleware(Authenticate)
        .middleware(pastikan_modul("residensi".to_owned()))
        .middleware(can("residensi.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_residensi);
        });
    route
        .prefix("/residensi")
        .middleware(Authenticate)
        .middleware(pastikan_modul("residensi".to_owned()))
        .middleware(can("residensi.create".to_owned()))
        .group(|route| {
            route.post("/", simpan_residensi);
        });
    route
        .prefix("/residensi")
        .middleware(Authenticate)
        .middleware(pastikan_modul("residensi".to_owned()))
        .middleware(can("residensi.verifikasi".to_owned()))
        .group(|route| {
            route.post("/logbook/{id}/verifikasi", verifikasi_logbook);
        });
}

/// Rute penelitian: usulan dan alur statusnya di balik gerbang modul.
fn routes_penelitian(route: &mut Router) {
    route
        .prefix("/penelitian")
        .middleware(Authenticate)
        .middleware(pastikan_modul("penelitian".to_owned()))
        .middleware(can("penelitian.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_penelitian);
        });
    route
        .prefix("/penelitian")
        .middleware(Authenticate)
        .middleware(pastikan_modul("penelitian".to_owned()))
        .middleware(can("penelitian.create".to_owned()))
        .group(|route| {
            route.post("/", simpan_penelitian);
            route.post("/{id}/status", ubah_status_penelitian);
        });
}
/// Masukkan seluruh kunci objek sebagai prop.
fn isi_prop(props: &mut Props, nilai: Value) {
    if let Some(objek) = nilai.as_object() {
        for (kunci, isi) in objek {
            props.insert(kunci.clone(), isi.clone());
        }
    }
}

/// Masukkan seluruh pilihan sebagai prop.
fn isi_pilihan(props: &mut Props, pilihan: Value) {
    isi_prop(props, pilihan);
}
