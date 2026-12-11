//! Handler modul `penunjang`: menerjemahkan HTTP menjadi panggilan aksi. Path, halaman Inertia,
//! prop, dan balasannya sama dengan aplikasi lama (`/pelayanan-penunjang`, `/gizi`, `/prog/gizi`).

use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::{Valid, invalid};
use serde_json::json;

use crate::modules::akses::{User, can, pastikan_modul, periksa_izin};

use super::domain::StatusOrderLab;
use super::gizi as gizi_aksi;
use super::lab as lab_aksi;
use super::models::{LabHasil, LabOrder, LabOrderItem, LabParameter, LabRentangRujukan, RadiologiOrder};
use super::parameter as parameter_aksi;
use super::radiologi as radiologi_aksi;

// ---------------------------------------------------------------------------
// Laboratorium
// ---------------------------------------------------------------------------

/// Halaman daftar order laboratorium.
pub async fn laboratorium(_pengguna: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<lab_aksi::Saringan>().await?;
    let orders = lab_aksi::halaman(&saringan).await?;

    Ok(inertia::render(
        "module/pelayanan-penunjang/laboratorium/index",
        props! {
            orders => serde_json::to_value(&orders).expect("orders terserialisasi"),
            filters => json!({
                "status": saringan.status.clone().unwrap_or_default(),
                "cari": saringan.cari.clone().unwrap_or_default(),
            }),
        },
    ))
}

/// Formulir order baru.
pub async fn laboratorium_form(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (pilihan_pendaftaran, parameters) = lab_aksi::formulir().await?;
    let group_lab = lab_aksi::group_lab().await?;

    Ok(inertia::render(
        "module/pelayanan-penunjang/laboratorium/create",
        props! {
            "pendaftarans" => serde_json::to_value(&pilihan_pendaftaran).expect("pilihan terserialisasi"),
            parameters => serde_json::to_value(&parameters).expect("parameters terserialisasi"),
            group_lab => group_lab,
        },
    ))
}

/// Simpan order baru; kembali ke detailnya dengan pesan nomor order.
pub async fn laboratorium_simpan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<lab_aksi::MasukanOrder>,
) -> laravel::Result<Redirect> {
    let order = lab_aksi::buat(input, pengguna.id).await?;

    Ok(
        Redirect::to(format!("/pelayanan-penunjang/laboratorium/{}", order.id)).with(
            "success",
            format!("Order laboratorium {} berhasil disimpan.", order.nomor),
        ),
    )
}

/// Detail order beserta hasil; prop `canInput` dan `canFinal` dipakai frontend.
pub async fn laboratorium_show(pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    let Some(order) = LabOrder::find(id).await? else {
        return Err(laravel::abort(404));
    };
    let detail = lab_aksi::detail(order).await?;

    Ok(inertia::render(
        "module/pelayanan-penunjang/laboratorium/show",
        props! {
            order => serde_json::to_value(&detail).expect("order terserialisasi"),
            canInput => periksa_izin(pengguna.id, "lab.hasil_create").await.is_ok(),
            canFinal => periksa_izin(pengguna.id, "lab.hasil_final").await.is_ok(),
        },
    ))
}

/// Alih status order.
pub async fn laboratorium_status(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<MasukanStatus>,
) -> laravel::Result<Redirect> {
    let Some(order) = LabOrder::find(id).await? else {
        return Err(laravel::abort(404));
    };
    let Some(tujuan) = StatusOrderLab::dari(&input.status) else {
        return Ok(Redirect::back().with("error", "Status tidak dikenal."));
    };
    lab_aksi::ubah_status(order, tujuan).await?;

    Ok(Redirect::back().with("success", format!("Status order diubah ke {}.", tujuan.label())))
}

/// Masukan perpindahan status order.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanStatus {
    #[validate(required)]
    pub status: String,
}

/// Simpan hasil untuk satu parameter pada satu item order.
pub async fn laboratorium_hasil(
    pengguna: Authenticated<User>,
    Params((id_order, id_item)): Params<(i64, i64)>,
    Valid(input): Valid<lab_aksi::MasukanHasil>,
) -> laravel::Result<Redirect> {
    let Some(order) = LabOrder::find(id_order).await? else {
        return Err(laravel::abort(404));
    };
    let Some(item) = LabOrderItem::find(id_item).await? else {
        return Err(laravel::abort(404));
    };
    // Item harus benar-benar milik order pada URL.
    if item.lab_order_id != order.id {
        return Err(laravel::abort(404));
    }
    let Some(parameter) = LabParameter::find(input.lab_parameter_id).await? else {
        return Err(laravel::abort(404));
    };

    match lab_aksi::simpan_hasil(&item, &parameter, &input, pengguna.id).await {
        Ok(hasil) => {
            let kritis = super::domain::BenderaNilai::dari(&hasil.bendera).is_some_and(|b| b.kritis());
            let pesan = if kritis {
                format!(
                    "Nilai kritis terdeteksi ({}). Segera verifikasi.",
                    super::domain::BenderaNilai::dari(&hasil.bendera)
                        .map(|b| b.label())
                        .unwrap_or_default()
                )
            } else {
                "Hasil laboratorium tersimpan.".to_owned()
            };

            Ok(Redirect::back().with("success", pesan))
        }
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

/// Finalkan hasil.
pub async fn laboratorium_final(
    pengguna: Authenticated<User>,
    Params((id_order, id_hasil)): Params<(i64, i64)>,
) -> laravel::Result<Redirect> {
    let Some(order) = LabOrder::find(id_order).await? else {
        return Err(laravel::abort(404));
    };
    let Some(hasil) = LabHasil::find(id_hasil).await? else {
        return Err(laravel::abort(404));
    };
    if hasil.lab_order_id != order.id {
        return Err(laravel::abort(404));
    }

    match lab_aksi::finalkan(hasil, pengguna.id).await {
        Ok(_) => Ok(Redirect::back().with("success", "Hasil laboratorium difinalkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

/// Halaman master parameter untuk petugas: seluruh parameter dengan rentangnya.
pub async fn laboratorium_parameter(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let parameters = parameter_aksi::parameter().await?;

    Ok(inertia::render(
        "module/pelayanan-penunjang/laboratorium/parameter",
        props! { parameters => serde_json::to_value(&parameters).expect("parameters terserialisasi") },
    ))
}

// ---------------------------------------------------------------------------
// Master parameter dan rentang rujukan
// ---------------------------------------------------------------------------

/// Halaman pengelolaan master parameter.
pub async fn master(pengguna: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<parameter_aksi::Saringan>().await?;
    let parameters = parameter_aksi::halaman(&saringan).await?;

    Ok(inertia::render(
        "module/pelayanan-penunjang/laboratorium/master/index",
        props! {
            parameters => serde_json::to_value(&parameters).expect("parameters terserialisasi"),
            filters => json!({ "cari": saringan.cari.clone().unwrap_or_default() }),
            canManage => parameter_aksi::dapat_mengelola(pengguna.id).await,
            dapatVerifikasi => parameter_aksi::dapat_verifikasi(pengguna.id).await,
        },
    ))
}

/// Simpan parameter baru.
pub async fn master_simpan(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<parameter_aksi::MasukanParameter>,
) -> laravel::Result<Redirect> {
    parameter_aksi::simpan_parameter(input).await?;

    Ok(Redirect::back().with("success", "Parameter laboratorium berhasil ditambahkan."))
}

/// Ubah parameter yang sudah ada.
pub async fn master_ubah(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<parameter_aksi::MasukanParameter>,
) -> laravel::Result<Redirect> {
    let Some(parameter) = LabParameter::find(id).await? else {
        return Err(laravel::abort(404));
    };
    parameter_aksi::ubah_parameter(parameter, input).await?;

    Ok(Redirect::back().with("success", "Parameter laboratorium berhasil diperbarui."))
}

/// Hapus parameter; bila masih dirujuk, nonaktifkan dengan pesan penjelasnya.
pub async fn master_hapus(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let Some(parameter) = LabParameter::find(id).await? else {
        return Err(laravel::abort(404));
    };
    let pesan = parameter_aksi::hapus_parameter(parameter).await?;

    Ok(Redirect::back().with("success", pesan))
}

/// Simpan rentang rujukan baru.
pub async fn master_rentang_simpan(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<parameter_aksi::MasukanRentang>,
) -> laravel::Result<Redirect> {
    parameter_aksi::simpan_rentang(input).await?;

    Ok(Redirect::back().with("success", "Rentang rujukan berhasil disimpan."))
}

/// Ubah rentang rujukan.
pub async fn master_rentang_ubah(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<parameter_aksi::MasukanRentang>,
) -> laravel::Result<Redirect> {
    let Some(rentang) = LabRentangRujukan::find(id).await? else {
        return Err(laravel::abort(404));
    };
    parameter_aksi::ubah_rentang(rentang, input).await?;

    Ok(Redirect::back().with("success", "Rentang rujukan berhasil diperbarui."))
}

/// Hapus rentang rujukan; bila sudah dipakai menilai hasil, nonaktifkan.
pub async fn master_rentang_hapus(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Redirect> {
    let Some(rentang) = LabRentangRujukan::find(id).await? else {
        return Err(laravel::abort(404));
    };
    let pesan = parameter_aksi::hapus_rentang(rentang).await?;

    Ok(Redirect::back().with("success", pesan))
}

/// Tandai rentang terverifikasi kepala laboratorium.
pub async fn master_rentang_verifikasi(
    pengguna: Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Redirect> {
    let Some(rentang) = LabRentangRujukan::find(id).await? else {
        return Err(laravel::abort(404));
    };
    parameter_aksi::verifikasi_rentang(rentang, pengguna.id).await?;

    Ok(Redirect::back().with(
        "success",
        "Rentang rujukan ditandai terverifikasi dan kini dipakai menilai hasil.",
    ))
}

/// Cabut penanda verifikasi rentang.
pub async fn master_rentang_verifikasi_cabut(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Redirect> {
    let Some(rentang) = LabRentangRujukan::find(id).await? else {
        return Err(laravel::abort(404));
    };
    parameter_aksi::cabut_verifikasi_rentang(rentang).await?;

    Ok(Redirect::back().with(
        "success",
        "Penanda verifikasi dicabut. Rentang tidak lagi dipakai menilai hasil.",
    ))
}

// ---------------------------------------------------------------------------
// Radiologi
// ---------------------------------------------------------------------------

/// Halaman daftar order radiologi.
pub async fn radiologi(_pengguna: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<radiologi_aksi::Saringan>().await?;
    let orders = radiologi_aksi::halaman(&saringan).await?;

    Ok(inertia::render(
        "module/pelayanan-penunjang/radiologi/index",
        props! {
            orders => serde_json::to_value(&orders).expect("orders terserialisasi"),
            filters => json!({
                "status": saringan.status.clone().unwrap_or_default(),
                "prioritas": saringan.prioritas.clone().unwrap_or_default(),
                "episode_id": saringan.episode_id.unwrap_or(0),
            }),
            antreanTerlambat => radiologi_aksi::antrean_terlambat().await?,
        },
    ))
}

/// Formulir order radiologi baru.
pub async fn radiologi_form(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (pilihan_pendaftaran, pilihan_dokter, daftar_jenis, radiologi_pemeriksaan) = radiologi_aksi::formulir().await?;

    Ok(inertia::render(
        "module/pelayanan-penunjang/radiologi/create",
        props! {
            "pendaftarans" => serde_json::to_value(&pilihan_pendaftaran).expect("pilihan terserialisasi"),
            "dokters" => serde_json::to_value(&pilihan_dokter).expect("pilihan terserialisasi"),
            "radiologiJenis" => daftar_jenis,
            "radiologiPemeriksaans" => radiologi_pemeriksaan,
        },
    ))
}

/// Simpan order sebagai draf.
pub async fn radiologi_simpan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<radiologi_aksi::MasukanOrder>,
) -> laravel::Result<Redirect> {
    let order = radiologi_aksi::buat(input, pengguna.id).await?;

    Ok(
        Redirect::to(format!("/pelayanan-penunjang/radiologi/{}", order.id)).with(
            "success",
            format!("Order radiologi #{} disimpan sebagai draf.", order.id),
        ),
    )
}

/// Detail order radiologi; prop `permissions` dipakai frontend.
pub async fn radiologi_show(pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    let Some(order) = RadiologiOrder::find(id).await? else {
        return Err(laravel::abort(404));
    };
    let detail = radiologi_aksi::detail(order).await?;

    Ok(inertia::render(
        "module/pelayanan-penunjang/radiologi/show",
        props! {
            order => serde_json::to_value(&detail).expect("order terserialisasi"),
            "permissions" => json!({
                "verifikasi": periksa_izin(pengguna.id, "radiologi.verifikasi").await.is_ok(),
                "baca": periksa_izin(pengguna.id, "radiologi.baca").await.is_ok(),
                "batal": periksa_izin(pengguna.id, "radiologi.order_batal").await.is_ok(),
            }),
        },
    ))
}

/// Verifikasi order.
pub async fn radiologi_verifikasi(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Redirect> {
    let Some(order) = RadiologiOrder::find(id).await? else {
        return Err(laravel::abort(404));
    };

    match radiologi_aksi::verifikasi(order).await {
        Ok(_) => Ok(Redirect::back().with("success", "Order diverifikasi dan masuk antrean baca.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

/// Simpan bacaan radiolog.
pub async fn radiologi_baca(
    pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<radiologi_aksi::MasukanBaca>,
) -> laravel::Result<Redirect> {
    let Some(order) = RadiologiOrder::find(id).await? else {
        return Err(laravel::abort(404));
    };

    match radiologi_aksi::baca(order, input, pengguna.id).await {
        Ok(_) => Ok(Redirect::back().with("success", "Hasil radiologi tersimpan dan order ditutup.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

/// Batalkan order; keterangan wajib minimal 5 karakter.
pub async fn radiologi_batal(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<radiologi_aksi::MasukanBatal>,
) -> laravel::Result<Redirect> {
    if input.catatan.trim().chars().count() < 5 {
        invalid!(catatan => "Keterangan pembatalan minimal 5 karakter.");
    }
    let Some(order) = RadiologiOrder::find(id).await? else {
        return Err(laravel::abort(404));
    };

    match radiologi_aksi::batalkan(order, input).await {
        Ok(_) => Ok(Redirect::back().with("success", "Order radiologi dibatalkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

// ---------------------------------------------------------------------------
// Gizi
// ---------------------------------------------------------------------------

/// Halaman pesanan makan pasien hari ini.
pub async fn gizi(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let halaman = gizi_aksi::halaman_pesan().await?;

    Ok(inertia::render(
        "module/gizi/index",
        props! {
            menus => serde_json::to_value(&halaman.menus).expect("menus terserialisasi"),
            haris => serde_json::to_value(&halaman.haris).expect("haris terserialisasi"),
            daftar => serde_json::to_value(&halaman.daftar).expect("daftar terserialisasi"),
            "pasiens" => serde_json::to_value(&halaman.pilihan_pasien).expect("pilihan terserialisasi"),
        },
    ))
}

/// Catat pesanan makan.
pub async fn gizi_simpan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<gizi_aksi::MasukanPesan>,
) -> laravel::Result<Redirect> {
    gizi_aksi::pesan(input, pengguna.id).await?;

    Ok(Redirect::back())
}

/// Halaman penimbangan balita posyandu.
pub async fn prog_gizi(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let halaman = gizi_aksi::halaman_timbang().await?;

    Ok(inertia::render(
        "module/prog/gizi/index",
        props! {
            daftar => serde_json::to_value(&halaman.daftar).expect("daftar terserialisasi"),
            acuans => serde_json::to_value(&halaman.acuans).expect("acuans terserialisasi"),
            petugas => serde_json::to_value(&halaman.petugas).expect("petugas terserialisasi"),
        },
    ))
}

/// Catat penimbangan balita; status gizinya dihitung server.
pub async fn prog_gizi_timbang(Valid(input): Valid<gizi_aksi::MasukanTimbang>) -> laravel::Result<Redirect> {
    match gizi_aksi::timbang(input).await {
        Ok(_) => Ok(Redirect::back().with("success", "Penimbangan balita berhasil dicatat.")),
        // Galat validasi diteruskan sebagai error bag field, bukan pesan sesi.
        Err(galat) if galat.is::<laravel::validation::InvalidInput>() => Err(galat),
        Err(galat) => Ok(Redirect::back().with("error", galat.to_string())),
    }
}

/// Simpan atau perbarui acuan median satu bulan usia.
pub async fn prog_gizi_acuan(Valid(input): Valid<gizi_aksi::MasukanAcuan>) -> laravel::Result<Redirect> {
    gizi_aksi::kelola_acuan(input).await?;

    Ok(Redirect::back().with("success", "Acuan gizi berhasil disimpan."))
}

// ---------------------------------------------------------------------------
// Rute
// ---------------------------------------------------------------------------

/// Rute modul ini; izin per rute mengikuti `Gate::authorize` aplikasi lama dan seluruh grup
/// penunjang berada di belakang modul aktif `laboratorium` seperti grup lamanya.
pub fn routes(route: &mut Router) {
    route
        .prefix("/pelayanan-penunjang")
        .middleware(Authenticate)
        .middleware(pastikan_modul("laboratorium".to_owned()))
        .group(|route| {
            routes_laboratorium(route);
            routes_master_parameter(route);
            routes_radiologi(route);
        });
    routes_gizi(route);
    routes_prog_gizi(route);
}

/// Rute order dan hasil laboratorium di dalam grup penunjang.
fn routes_laboratorium(route: &mut Router) {
    route.middleware(can("lab.hasil_view".to_owned())).group(|route| {
        route.get("/laboratorium", laboratorium);
        route.get("/laboratorium/{laboratorium}", laboratorium_show);
        route.get("/laboratorium-parameter", laboratorium_parameter);
    });

    route.middleware(can("lab.order".to_owned())).group(|route| {
        route.get("/laboratorium/create", laboratorium_form);
        route.post("/laboratorium", laboratorium_simpan);
        route.put("/laboratorium/{laboratorium}/status", laboratorium_status);
    });

    route.middleware(can("lab.hasil_create".to_owned())).group(|route| {
        route.post("/laboratorium/{laboratorium}/item/{item}/hasil", laboratorium_hasil);
    });

    route.middleware(can("lab.hasil_final".to_owned())).group(|route| {
        route.post("/laboratorium/{laboratorium}/hasil/{hasil}/final", laboratorium_final);
    });
}

/// Rute master parameter dan rentang rujukan laboratorium.
fn routes_master_parameter(route: &mut Router) {
    route
        .prefix("/laboratorium-master")
        .middleware(can("lab.parameter_view".to_owned()))
        .group(|route| {
            route.get("/", master);
        });
    route
        .prefix("/laboratorium-master")
        .middleware(can("lab.parameter_manage".to_owned()))
        .group(|route| {
            route.post("/parameter", master_simpan);
            route.put("/parameter/{parameter}", master_ubah);
            route.delete("/parameter/{parameter}", master_hapus);
            route.post("/rentang", master_rentang_simpan);
            route.put("/rentang/{rentang}", master_rentang_ubah);
            route.delete("/rentang/{rentang}", master_rentang_hapus);
        });
    route
        .prefix("/laboratorium-master")
        .middleware(can("lab.rentang_verify".to_owned()))
        .group(|route| {
            route.post("/rentang/{rentang}/verifikasi", master_rentang_verifikasi);
            route.delete("/rentang/{rentang}/verifikasi", master_rentang_verifikasi_cabut);
        });
}

/// Rute radiologi di dalam grup penunjang.
fn routes_radiologi(route: &mut Router) {
    route
        .prefix("/radiologi")
        .middleware(can("radiologi.hasil_view".to_owned()))
        .group(|route| {
            route.get("/", radiologi);
            route.get("/{radiologi}", radiologi_show);
        });
    route
        .prefix("/radiologi")
        .middleware(can("radiologi.order".to_owned()))
        .group(|route| {
            route.get("/create", radiologi_form);
            route.post("/", radiologi_simpan);
        });
    route
        .prefix("/radiologi")
        .middleware(can("radiologi.verifikasi".to_owned()))
        .group(|route| {
            route.post("/{radiologi}/verifikasi", radiologi_verifikasi);
        });
    route
        .prefix("/radiologi")
        .middleware(can("radiologi.baca".to_owned()))
        .group(|route| {
            route.post("/{radiologi}/baca", radiologi_baca);
        });
    route
        .prefix("/radiologi")
        .middleware(can("radiologi.order_batal".to_owned()))
        .group(|route| {
            route.post("/{radiologi}/batal", radiologi_batal);
        });
}

/// Rute pesanan makan pasien.
fn routes_gizi(route: &mut Router) {
    // Pesanan makan pasien; URL top-level dengan izin data induk seperti aplikasi lama.
    route
        .prefix("/gizi")
        .middleware(Authenticate)
        .middleware(can("master_data.view".to_owned()))
        .group(|route| {
            route.get("/", gizi);
            route.post("/", gizi_simpan);
        });
}

/// Rute penimbangan balita posyandu.
fn routes_prog_gizi(route: &mut Router) {
    // Penimbangan balita posyandu; modulnya `gizi`.
    route
        .prefix("/prog/gizi")
        .middleware(Authenticate)
        .middleware(pastikan_modul("gizi".to_owned()))
        .group(|route| {
            route.middleware(can("gizi.view".to_owned())).group(|route| {
                route.get("/", prog_gizi);
            });
            route.middleware(can("gizi.timbang".to_owned())).group(|route| {
                route.post("/", prog_gizi_timbang);
            });
            route.middleware(can("gizi.create".to_owned())).group(|route| {
                route.post("/acuan", prog_gizi_acuan);
            });
        });
}
