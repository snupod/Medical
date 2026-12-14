//! Handler proses domain baru modul `pelayanan`: surat, skala penilaian, CPPT, triase,
//! operasi bedah, dan obstetri. Handler tipis — menerjemahkan HTTP menjadi panggilan aksi.

use laravel::auth::Authenticate;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::Router;
use laravel::validation::Valid;
use serde_json::json;

use crate::modules::akses::{User, can};

use std::collections::BTreeMap;

use super::models::{AuditBundle, AuditBundleItem, Cppt, Operasi, Triase};
use super::{audit, bedah, cppt, obstetri, penilaian, surat, triase};

/// Saringan halaman surat: pilihan kunjungan.
#[laravel::query]
#[derive(serde::Serialize)]
pub struct SaringanSurat {
    pub pendaftaran_id: Option<i64>,
}

/// Saringan daftar triase: pilihan tingkat.
#[laravel::query]
#[derive(serde::Serialize)]
pub struct SaringanTingkat {
    pub tingkat: Option<String>,
}

/// Saringan halaman audit: pilihan paket.
#[laravel::query]
#[derive(serde::Serialize)]
pub struct SaringanAudit {
    pub bundle_id: Option<i64>,
}

/// Seluruh rute proses domain baru.
pub fn routes(route: &mut Router) {
    rute_surat(route);
    rute_penilaian(route);
    rute_cppt(route);
    rute_triase(route);
    rute_operasi(route);
    rute_obstetri(route);
    rute_audit(route);
}

/// Rute surat medis (`surat.view`, `surat.terbitkan`).
fn rute_surat(route: &mut Router) {
    route
        .prefix("/pelayanan/surat")
        .middleware(Authenticate)
        .middleware(can("surat.view".to_owned()))
        .group(|route| {
            route.get("/", surat_daftar);
        });
    route
        .prefix("/pelayanan/surat")
        .middleware(Authenticate)
        .middleware(can("surat.terbitkan".to_owned()))
        .group(|route| {
            route.post("/", surat_terbit);
        });
}

/// Halaman daftar surat; saring `pendaftaran_id` bila dikirim.
pub async fn surat_daftar(_pengguna: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<SaringanSurat>().await?;
    let daftar = surat::halaman(saringan.pendaftaran_id).await?;

    Ok(inertia::render(
        "module/pelayanan/surat/index",
        props! {
            surats => serde_json::to_value(&daftar).expect("surats terserialisasi"),
        },
    ))
}

/// Terbitkan surat baru.
pub async fn surat_terbit(
    pengguna: Authenticated<User>,
    Valid(input): Valid<surat::MasukanTerbit>,
) -> laravel::Result<Response> {
    match surat::terbitkan(&pengguna, input).await {
        Ok(surat) => Ok(Json(json!({
            "success": true,
            "message": format!("Surat {} diterbitkan.", surat.nomor),
            "data": surat,
        }))
        .into_response()),
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(422)),
    }
}

/// Rute skala penilaian (`pelayanan.skala_create`).
fn rute_penilaian(route: &mut Router) {
    route
        .prefix("/pelayanan/penilaian")
        .middleware(Authenticate)
        .middleware(can("pelayanan.view".to_owned()))
        .group(|route| {
            route.get("/{pendaftaran_id}", penilaian_daftar);
        });
    route
        .prefix("/pelayanan/penilaian")
        .middleware(Authenticate)
        .middleware(can("pelayanan.skala_create".to_owned()))
        .group(|route| {
            route.post("/", penilaian_catat);
        });
}

/// Daftar penilaian satu kunjungan (API).
pub async fn penilaian_daftar(Params(pendaftaran_id): Params<i64>) -> laravel::Result<Response> {
    Ok(Json(penilaian::daftar(pendaftaran_id).await?).into_response())
}

/// Catat skala penilaian atas satu kunjungan (API).
pub async fn penilaian_catat(
    pengguna: Authenticated<User>,
    Valid(input): Valid<penilaian::MasukanCatat>,
) -> laravel::Result<Response> {
    match penilaian::catat(&pengguna, input).await {
        Ok(baris) => {
            let pesan = baris.skor.map_or_else(
                || {
                    format!(
                        "Penilaian {} disimpan (skala ini belum punya aturan skor otomatis).",
                        baris.jenis_skala
                    )
                },
                |skor| format!("Penilaian {} disimpan dengan skor {skor}.", baris.jenis_skala),
            );
            Ok(Json(json!({ "success": true, "message": pesan, "data": baris })).into_response())
        }
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(422)),
    }
}

/// Rute CPPT (baca `pelayanan.view`, tulis `pelayanan.soap_dokter` seperti lama).
fn rute_cppt(route: &mut Router) {
    route
        .prefix("/pelayanan/cppt")
        .middleware(Authenticate)
        .middleware(can("pelayanan.view".to_owned()))
        .group(|route| {
            route.get("/linimasa/{pendaftaran_id}", cppt_linimasa);
        });
    route
        .prefix("/pelayanan/cppt")
        .middleware(Authenticate)
        .middleware(can("pelayanan.soap_dokter".to_owned()))
        .group(|route| {
            route.post("/", cppt_simpan);
            route.put("/{id}", cppt_ubah);
            route.post("/{id}/final", cppt_final);
            route.post("/{id}/verifikasi", cppt_verifikasi);
            route.post("/{id}/koreksi", cppt_koreksi);
        });
}

/// Linimasa CPPT satu kunjungan (API).
pub async fn cppt_linimasa(Params(pendaftaran_id): Params<i64>) -> laravel::Result<Response> {
    Ok(Json(cppt::linimasa(pendaftaran_id).await?).into_response())
}

/// Simpan entri CPPT baru (API).
pub async fn cppt_simpan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<cppt::Masukan>,
) -> laravel::Result<Response> {
    balas(cppt::simpan(&pengguna, input).await, "Entri CPPT tersimpan.")
}

/// Ubah entri CPPT yang masih draf (API).
pub async fn cppt_ubah(
    pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<cppt::Masukan>,
) -> laravel::Result<Response> {
    let cppt_baris = muat_cppt(id).await?;
    balas(cppt::ubah(&pengguna, cppt_baris, input).await, "Entri CPPT diperbarui.")
}

/// Finalkan entri CPPT (API).
pub async fn cppt_final(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Response> {
    let cppt_baris = muat_cppt(id).await?;
    balas(cppt::finalkan(cppt_baris).await, "Entri CPPT difinalkan.")
}

/// Verifikasi entri CPPT oleh DPJP (API).
pub async fn cppt_verifikasi(pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Response> {
    let cppt_baris = muat_cppt(id).await?;
    balas(
        cppt::verifikasi(&pengguna, cppt_baris).await,
        "Entri CPPT diverifikasi.",
    )
}

/// Koreksi entri CPPT final dengan entri baru (API).
pub async fn cppt_koreksi(
    pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<cppt::Masukan>,
) -> laravel::Result<Response> {
    let cppt_baris = muat_cppt(id).await?;
    balas(
        cppt::koreksi(&pengguna, &cppt_baris, input).await,
        "Koreksi CPPT tersimpan.",
    )
}

/// Muat entri CPPT `id` atau jawab 404.
async fn muat_cppt(id: i64) -> laravel::Result<Cppt> {
    Cppt::find(id).await?.ok_or_else(|| laravel::abort(404))
}

/// Bentuk balasan JSON dari hasil aksi.
fn balas<T: serde::Serialize>(hasil: laravel::Result<T>, pesan: &str) -> laravel::Result<Response> {
    match hasil {
        Ok(data) => Ok(Json(json!({ "success": true, "message": pesan, "data": data })).into_response()),
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(422)),
    }
}

/// Kandidat kunjungan hari ini untuk form triase/persalinan: id pendaftaran beserta
/// nomor register dan nama pasiennya.
async fn kandidat_kunjungan() -> laravel::Result<Vec<serde_json::Value>> {
    use crate::modules::pendaftaran::Pendaftaran;

    let hari = crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang())
        .expect("zona Jakarta")
        .to_string();
    let semua = Pendaftaran::query()
        .with(Pendaftaran::pasien)
        .order_by(Pendaftaran::created_at.desc())
        .limit(200)
        .get()
        .await?;

    Ok(semua
        .iter()
        .filter(|p| p.tanggal_kujungan.starts_with(&hari))
        .take(100)
        .map(|p| {
            json!({
                "id": p.id,
                "nomor_register": p.nomor_register,
                "nomor_rm": p.nomor_rm,
                "nama": p.pasien.try_loaded().and_then(Option::as_ref).map(|x| x.nama.clone()).unwrap_or_default(),
                "perawatan": p.perawatan,
            })
        })
        .collect())
}

/// Peta id pendaftaran ke (nama pasien, nomor register) untuk pengayaan daftar.
async fn peta_kunjungan(ids: &[i64]) -> BTreeMap<i64, (String, String)> {
    use crate::modules::pendaftaran::Pendaftaran;

    if ids.is_empty() {
        return BTreeMap::new();
    }
    match Pendaftaran::query()
        .with(Pendaftaran::pasien)
        .filter(Pendaftaran::id.is_in(ids))
        .get()
        .await
    {
        Ok(baris) => baris
            .iter()
            .map(|p| {
                (
                    p.id,
                    (
                        p.pasien
                            .try_loaded()
                            .and_then(Option::as_ref)
                            .map(|x| x.nama.clone())
                            .unwrap_or_default(),
                        p.nomor_register.clone(),
                    ),
                )
            })
            .collect(),
        Err(_) => BTreeMap::new(),
    }
}

/// Pilihan pendaftaran terbaru untuk pemilih halaman operasi/obstetri/triase:
/// `{id, nomor_register, pasien: {id, nama, no_rm} | null}`.
async fn pilihan_pendaftaran() -> laravel::Result<Vec<serde_json::Value>> {
    use crate::modules::pendaftaran::Pendaftaran;

    let semua = Pendaftaran::query()
        .with(Pendaftaran::pasien)
        .order_by(Pendaftaran::created_at.desc())
        .order_by(Pendaftaran::id.desc())
        .limit(50)
        .get()
        .await?;

    Ok(semua
        .iter()
        .map(|p| {
            json!({
                "id": p.id,
                "nomor_register": p.nomor_register,
                "pasien": p.pasien.try_loaded().and_then(Option::as_ref).map(|x| json!({
                    "id": x.id,
                    "nama": x.nama,
                    "no_rm": x.no_rm,
                })),
            })
        })
        .collect())
}

/// Halaman triase IGD: daftar triase apa adanya dan pemilih pendaftaran.
/// Prop `kunjungan` lama dipertahankan untuk halaman sebelumnya.
pub async fn triase_halaman(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let mut props: Props = props! {};
    props.insert("daftar".to_owned(), triase::daftar(None).await?);
    props.insert("pendaftarans".to_owned(), json!(pilihan_pendaftaran().await?));
    props.insert("kunjungan".to_owned(), json!(kandidat_kunjungan().await?));
    Ok(inertia::render("module/igd/triase/index", props))
}

/// Halaman persalinan obstetri: pemeriksaan, persalinan beserta kelahirannya, dan pemilih
/// pendaftaran. Tiap persalinan juga diperkaya `nama_pasien`, `nomor_register`, dan
/// `jumlah_bayi` seperti halaman sebelumnya; prop `kunjungan` lama dipertahankan.
pub async fn obstetri_halaman(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let mentah = obstetri::daftar_persalinan().await?;
    let ids: Vec<i64> = mentah.iter().filter_map(|b| b["pendaftaran_id"].as_i64()).collect();
    let peta = peta_kunjungan(&ids).await;
    let daftar: Vec<serde_json::Value> = mentah
        .into_iter()
        .map(|mut b| {
            let (nama, nomor) = b["pendaftaran_id"]
                .as_i64()
                .and_then(|id| peta.get(&id).cloned())
                .unwrap_or_default();
            b["nama_pasien"] = json!(nama);
            b["nomor_register"] = json!(nomor);
            b["jumlah_bayi"] = json!(b["kelahirans"].as_array().map_or(0, Vec::len));
            b
        })
        .collect();

    let mut props: Props = props! {};
    props.insert(
        "periksas".to_owned(),
        serde_json::to_value(&obstetri::daftar_periksa().await?).expect("periksas terserialisasi"),
    );
    props.insert("persalinans".to_owned(), json!(daftar));
    props.insert("pendaftarans".to_owned(), json!(pilihan_pendaftaran().await?));
    props.insert("kunjungan".to_owned(), json!(kandidat_kunjungan().await?));
    Ok(inertia::render("module/obstetri/persalinan/index", props))
}

/// Rute triase IGD (`pelayanan.view`, `pelayanan.triase`).
fn rute_triase(route: &mut Router) {
    // Halaman triase (tujuan pendaftaran IGD).
    route
        .prefix("/igd")
        .middleware(Authenticate)
        .middleware(can("pelayanan.view".to_owned()))
        .group(|route| {
            route.get("/triase", triase_halaman);
        });
    route
        .prefix("/pelayanan/triase")
        .middleware(Authenticate)
        .middleware(can("pelayanan.view".to_owned()))
        .group(|route| {
            route.get("/", triase_daftar);
        });
    route
        .prefix("/pelayanan/triase")
        .middleware(Authenticate)
        .middleware(can("pelayanan.triase".to_owned()))
        .group(|route| {
            route.post("/", triase_catat);
            route.post("/{id}/final", triase_final);
        });
}

/// Daftar triase, saring tingkat bila dikirim (API).
pub async fn triase_daftar(_pengguna: Authenticated<User>, request: Request) -> laravel::Result<Response> {
    let saringan = request.query::<SaringanTingkat>().await?;
    Ok(Json(triase::daftar(saringan.tingkat.as_deref()).await?).into_response())
}

/// Catat triase baru (API); tingkat yang tidak didukung tanda vital ditolak 422.
pub async fn triase_catat(
    pengguna: Authenticated<User>,
    Valid(input): Valid<triase::MasukanCatat>,
) -> laravel::Result<Response> {
    balas(triase::catat(&pengguna, input).await, "Triase tersimpan.")
}

/// Finalkan triase (API).
pub async fn triase_final(pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Response> {
    let triase_baris = Triase::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    balas(triase::finalkan(&pengguna, triase_baris).await, "Triase difinalkan.")
}

/// Rute operasi bedah (`bedah.operasi_*`, `bedah.laporan_operasi`).
fn rute_operasi(route: &mut Router) {
    // Halaman operasi: daftar operasi dan pemilih pendaftaran (baca `pelayanan.view`).
    route
        .prefix("/pelayanan/operasi")
        .middleware(Authenticate)
        .middleware(can("pelayanan.view".to_owned()))
        .group(|route| {
            route.get("/", operasi_halaman);
        });
    route
        .prefix("/pelayanan/operasi")
        .middleware(Authenticate)
        .middleware(can("bedah.operasi_create".to_owned()))
        .group(|route| {
            route.post("/", operasi_jadwalkan);
        });
    route
        .prefix("/pelayanan/operasi")
        .middleware(Authenticate)
        .middleware(can("bedah.operasi_update".to_owned()))
        .group(|route| {
            route.post("/{id}/mulai", operasi_mulai);
            route.post("/{id}/selesai", operasi_selesai);
        });
    route
        .prefix("/pelayanan/operasi")
        .middleware(Authenticate)
        .middleware(can("bedah.operasi_batal".to_owned()))
        .group(|route| {
            route.post("/{id}/batal", operasi_batal);
        });
}

/// Halaman operasi: daftar operasi terbaru dan pemilih pendaftaran.
pub async fn operasi_halaman(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let mut props: Props = props! {};
    props.insert(
        "daftar".to_owned(),
        serde_json::to_value(&bedah::daftar().await?).expect("daftar terserialisasi"),
    );
    props.insert("pendaftarans".to_owned(), json!(pilihan_pendaftaran().await?));
    Ok(inertia::render("module/pelayanan/operasi/index", props))
}

/// Jadwalkan operasi baru (API).
pub async fn operasi_jadwalkan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<bedah::MasukanJadwal>,
) -> laravel::Result<Response> {
    balas(bedah::jadwalkan(&pengguna, input).await, "Operasi dijadwalkan.")
}

/// Mulai operasi (API).
pub async fn operasi_mulai(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Response> {
    let operasi = muat_operasi(id).await?;
    balas(bedah::mulai(operasi).await, "Operasi dimulai.")
}

/// Selesaikan operasi dengan laporannya (API).
pub async fn operasi_selesai(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<bedah::MasukanSelesai>,
) -> laravel::Result<Response> {
    let operasi = muat_operasi(id).await?;
    balas(bedah::selesaikan(operasi, input).await, "Operasi diselesaikan.")
}

/// Batalkan operasi (API).
pub async fn operasi_batal(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<bedah::MasukanBatal>,
) -> laravel::Result<Response> {
    let operasi = muat_operasi(id).await?;
    balas(bedah::batalkan(operasi, input).await, "Operasi dibatalkan.")
}

/// Muat operasi `id` atau jawab 404.
async fn muat_operasi(id: i64) -> laravel::Result<Operasi> {
    Operasi::find(id).await?.ok_or_else(|| laravel::abort(404))
}

/// Rute obstetri (`obstetri.pemeriksaan`, `obstetri.persalinan`, `obstetri.kelahiran`).
fn rute_obstetri(route: &mut Router) {
    // Halaman persalinan (tujuan pendaftaran ranap kebidanan).
    route
        .prefix("/obstetri")
        .middleware(Authenticate)
        .middleware(can("obstetri.persalinan".to_owned()))
        .group(|route| {
            route.get("/persalinan", obstetri_halaman);
        });
    route
        .prefix("/pelayanan/obstetri")
        .middleware(Authenticate)
        .middleware(can("obstetri.pemeriksaan".to_owned()))
        .group(|route| {
            route.post("/pemeriksaan", obstetri_periksa);
        });
    route
        .prefix("/pelayanan/obstetri")
        .middleware(Authenticate)
        .middleware(can("obstetri.persalinan".to_owned()))
        .group(|route| {
            route.post("/persalinan", obstetri_persalinan);
        });
    route
        .prefix("/pelayanan/obstetri")
        .middleware(Authenticate)
        .middleware(can("obstetri.kelahiran".to_owned()))
        .group(|route| {
            route.post("/kelahiran", obstetri_kelahiran);
        });
}

/// Catat pemeriksaan kehamilan (API).
pub async fn obstetri_periksa(
    pengguna: Authenticated<User>,
    Valid(input): Valid<obstetri::MasukanPeriksa>,
) -> laravel::Result<Response> {
    balas(
        obstetri::catat_pemeriksaan(&pengguna, input).await,
        "Pemeriksaan kehamilan tersimpan.",
    )
}

/// Catat persalinan (API).
pub async fn obstetri_persalinan(
    pengguna: Authenticated<User>,
    Valid(input): Valid<obstetri::MasukanPersalinan>,
) -> laravel::Result<Response> {
    balas(
        obstetri::catat_persalinan(&pengguna, input).await,
        "Persalinan tersimpan.",
    )
}

/// Catat kelahiran satu bayi (API).
pub async fn obstetri_kelahiran(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<obstetri::MasukanKelahiran>,
) -> laravel::Result<Response> {
    balas(obstetri::catat_kelahiran(input).await, "Kelahiran tersimpan.")
}

/// Rute audit bundle keselamatan (`audit_keselamatan.view`, `audit_keselamatan.create`), jalur
/// `keamanan/audit-bundle` aplikasi lama.
fn rute_audit(route: &mut Router) {
    route
        .prefix("/keamanan/audit-bundle")
        .middleware(Authenticate)
        .middleware(can("audit_keselamatan.view".to_owned()))
        .group(|route| {
            route.get("/", audit_halaman);
        });
    route
        .prefix("/keamanan/audit-bundle")
        .middleware(Authenticate)
        .middleware(can("audit_keselamatan.create".to_owned()))
        .group(|route| {
            route.post("/", audit_catat);
            route.post("/paket", audit_paket_baru);
            route.put("/paket/{id}", audit_paket_ubah);
            route.post("/butir", audit_butir_baru);
            route.put("/butir/{id}", audit_butir_ubah);
            route.delete("/butir/{id}", audit_butir_hapus);
        });
}

/// Halaman audit bundle: paket aktif beserta butirnya dan hasil terakhir yang tersaring.
pub async fn audit_halaman(_pengguna: Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let saringan = request.query::<SaringanAudit>().await?;
    let (daftar, hasils) = audit::halaman(saringan.bundle_id).await?;

    let mut props: Props = props! {};
    props.insert(
        "daftar".to_owned(),
        serde_json::to_value(&daftar).expect("daftar terserialisasi"),
    );
    props.insert(
        "hasils".to_owned(),
        serde_json::to_value(&hasils).expect("hasils terserialisasi"),
    );
    props.insert(
        "filter".to_owned(),
        json!({ "bundle_id": saringan.bundle_id.unwrap_or_default() }),
    );

    Ok(inertia::render("module/keamanan/audit/index", props))
}

/// Catat hasil audit; skor persennya dihitung server (lama `audit.store`).
pub async fn audit_catat(
    pengguna: Authenticated<User>,
    Valid(input): Valid<audit::MasukanHasil>,
) -> laravel::Result<Response> {
    match audit::catat_hasil(&pengguna, input).await {
        Ok(hasil) => Ok(Json(json!({
            "success": true,
            "message": format!("Audit keselamatan tersimpan dengan skor {} persen.", hasil.skor_persen),
            "data": hasil,
        }))
        .into_response()),
        Err(galat) => Ok(Json(json!({ "success": false, "message": galat.to_string() })).with_status(422)),
    }
}

/// Tambah paket audit baru (API).
pub async fn audit_paket_baru(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<audit::MasukanPaket>,
) -> laravel::Result<Response> {
    balas(audit::tambah_paket(input).await, "Paket audit ditambahkan.")
}

/// Ubah paket audit (API).
pub async fn audit_paket_ubah(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<audit::MasukanPaket>,
) -> laravel::Result<Response> {
    let paket = AuditBundle::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    balas(audit::ubah_paket(paket, input).await, "Paket audit diperbarui.")
}

/// Tambah butir pertanyaan satu paket (API).
pub async fn audit_butir_baru(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<audit::MasukanButir>,
) -> laravel::Result<Response> {
    balas(audit::tambah_butir(input).await, "Butir audit ditambahkan.")
}

/// Ubah satu butir pertanyaan (API).
pub async fn audit_butir_ubah(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<audit::MasukanButir>,
) -> laravel::Result<Response> {
    let butir = AuditBundleItem::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    balas(audit::ubah_butir(butir, input).await, "Butir audit diperbarui.")
}

/// Hapus satu butir pertanyaan (API).
pub async fn audit_butir_hapus(_pengguna: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Response> {
    let butir = AuditBundleItem::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    balas(audit::hapus_butir(butir).await, "Butir audit dihapus.")
}
