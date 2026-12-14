//! Handler modul `bridging`: rute `/sep` dan pendukungnya, panel `/bridging` per kunjungan,
//! RL 4 Kemenkes, izin sama seperti aplikasi lama (`sep.view|terbit|update|hapus|kirim`,
//! `bridging_satusehat.*`), di belakang middleware modul aktif `modul:sep` untuk SEP.

use laravel::auth::Authenticate;
use laravel::http::Json;
use laravel::http::Query;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::adaptor::galat::ke_galat_framework;
use crate::kernel::galat::Galat;
use crate::modules::akses::{User, can, pastikan_modul, periksa_izin};

use super::{inacbg, jejak, kemkes, klaim, kunjungan, pencarian, satusehat, sep};

/// Halaman SEP: daftar dengan saring, pilihan pasien, dan pilihan kunjungan. Izin aksi
/// petugas mengikuti pemeriksaan izin per permintaan, sama seperti `hasIzin` aplikasi lama.
pub async fn halaman_sep(pengguna: Authenticated<User>, Query(saring): Query<sep::Saring>) -> laravel::Result<Page> {
    let daftar = sep::halaman(&saring, saring.pendaftaran).await?;
    let mut props: Props = props! {};
    props.insert(
        "daftar".to_owned(),
        serde_json::to_value(&daftar).expect("SEP terserialisasi"),
    );
    props.insert(
        "pendaftaranTerpilih".to_owned(),
        saring.pendaftaran.map(Value::from).unwrap_or(Value::Null),
    );
    props.insert("saring".to_owned(), json!({ "q": saring.q }));
    props.insert(
        "pasiens".to_owned(),
        serde_json::to_value(&sep::pasien_pilihan().await?).expect("pasien terserialisasi"),
    );
    props.insert(
        "pendaftarans".to_owned(),
        serde_json::to_value(kunjungans_pilihan().await?).expect("kunjungan terserialisasi"),
    );
    props.insert(
        "izin".to_owned(),
        json!({
            "sepTerbit": izin(&pengguna, "sep.terbit").await,
            "sepKirim": izin(&pengguna, "sep.kirim").await,
            "satusehatSinkron": izin(&pengguna, "bridging_satusehat.sinkronisasi").await,
        }),
    );

    Ok(inertia::render("module/sep/index", props))
}

/// Cek satu izin pengguna tanpa menggagalkan halaman.
async fn izin(pengguna: &User, nama: &str) -> bool {
    crate::modules::akses::periksa_izin(pengguna.id, nama).await.is_ok()
}

/// Terbitkan SEP baru; galat bisnis kembali ke halaman dengan pesan lama.
pub async fn simpan_sep(
    pengguna: Authenticated<User>,
    Valid(input): Valid<sep::MasukanSep>,
) -> laravel::Result<Redirect> {
    match sep::terbitkan(Some(pengguna.id), input).await {
        Ok(_) => Ok(Redirect::back().with("success", "SEP berhasil diterbitkan.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

/// Ubah SEP yang belum dihapus.
pub async fn ubah_sep(
    _pengguna: Authenticated<User>,
    Params(sep_id): Params<i64>,
    Valid(input): Valid<sep::MasukanSep>,
) -> laravel::Result<Redirect> {
    let sep = sep::baca(sep_id).await.map_err(kirim_bisnis)?;
    match sep::perbarui(sep, input).await {
        Ok(_) => Ok(Redirect::back().with("success", "SEP diperbarui.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

/// Hapus SEP lunak; bila diminta, batalkan juga di BPJS lebih dulu.
pub async fn hapus_sep(
    pengguna: Authenticated<User>,
    Params(sep_id): Params<i64>,
    Valid(input): Valid<MasukanHapusBpjs>,
) -> laravel::Result<Redirect> {
    let pelaku = crate::kernel::pelaku::Pelaku::from(&*pengguna);
    let sep = sep::baca(sep_id).await.map_err(kirim_bisnis)?;

    if input.hapus_bpjs == Some(true)
        && let Err(galat) = sep::hapus_di_bpjs(Some(&pelaku), sep.clone()).await
    {
        return Ok(Redirect::back().with("error", galat.pesan));
    }

    match sep::hapuskan(sep).await {
        Ok(_) => Ok(Redirect::back().with("success", "SEP dihapus.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

/// Kirim SEP ke VClaim.
pub async fn kirim_sep(pengguna: Authenticated<User>, Params(sep_id): Params<i64>) -> laravel::Result<Redirect> {
    let pelaku = crate::kernel::pelaku::Pelaku::from(&*pengguna);
    let sep = sep::baca(sep_id).await.map_err(kirim_bisnis)?;

    match sep::kirim(Some(&pelaku), sep).await {
        Ok(hasil) => {
            let (pesan, salah) = match super::domain::StatusBridging::dari_kode(&hasil.status_bridging) {
                Some(super::domain::StatusBridging::Sukses) => ("SEP terkirim ke BPJS.", false),
                Some(super::domain::StatusBridging::Menunggu) => (
                    "Kredensial BPJS belum dikonfigurasi; SEP tersimpan menunggu kirim.",
                    false,
                ),
                Some(super::domain::StatusBridging::Terkirim) => ("SEP terkirim ke BPJS.", false),
                _ => ("Pengiriman SEP ke BPJS gagal; periksa jejak bridging.", true),
            };

            if salah {
                Ok(Redirect::back().with("error", pesan))
            } else {
                Ok(Redirect::back().with("success", pesan))
            }
        }
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

/// Kirim pembaruan SEP yang sudah pernah sukses terkirim.
pub async fn perbarui_bpjs_sep(
    pengguna: Authenticated<User>,
    Params(sep_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let pelaku = crate::kernel::pelaku::Pelaku::from(&*pengguna);
    let sep = sep::baca(sep_id).await.map_err(kirim_bisnis)?;

    match sep::perbarui_bpjs(Some(&pelaku), sep).await {
        Ok(_) => Ok(Redirect::back().with("success", "Pembaruan SEP terkirim ke BPJS.")),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

/// Cari peserta VClaim; galat jawab JSON 422 seperti aplikasi lama.
pub async fn cari_peserta(
    Params(kartu): Params<String>,
    Query(saring): Query<TanggalOpsi>,
) -> laravel::Result<Json<Value>> {
    match pencarian::peserta(&kartu, saring.tanggal.as_deref()).await {
        Ok(peserta) => Ok(Json(json!({ "data": peserta }))),
        Err(galat) => Err(laravel::abort_with(422, galat.pesan)),
    }
}

/// Cari rujukan VClaim; galat jawab JSON 422 seperti aplikasi lama.
pub async fn cari_rujukan(Params(no_rujukan): Params<String>) -> laravel::Result<Json<Value>> {
    match pencarian::rujukan(&no_rujukan).await {
        Ok(rujukan) => Ok(Json(json!({ "data": rujukan }))),
        Err(galat) => Err(laravel::abort_with(422, galat.pesan)),
    }
}

/// Halaman antrean sinkronisasi Satu Sehat: daftar kemkes laporan dan antrean pasien.
pub async fn halaman_satu_sehat(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let antrean = kemkes::halaman().await?;
    let mut props: Props = props! {};
    props.insert(
        "antrean".to_owned(),
        serde_json::to_value(&antrean).expect("antrean terserialisasi"),
    );
    props.insert("token".to_owned(), json!(satusehat::token().await.is_ok()));

    Ok(inertia::render("module/integrasi/satusehat/index", props))
}

/// Antrikan pasien untuk sinkronisasi Patient.
pub async fn antri_pasien(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<MasukanAntriPasien>,
) -> laravel::Result<Redirect> {
    let pasien = crate::modules::pasien::Pasien::query()
        .filter(crate::modules::pasien::Pasien::id.eq(input.pasien_id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Pasien tidak ditemukan."))?;
    satusehat::antri_pasien(&pasien).await?;

    Ok(Redirect::back().with("success", "Pasien diantrikan untuk sinkronisasi Satu Sehat."))
}

/// Antrikan satu laporan periode Kemenkes.
pub async fn susun_kemkes(
    pengguna: Authenticated<User>,
    Valid(input): Valid<kemkes::MasukanSusun>,
) -> laravel::Result<Redirect> {
    kemkes::susun(Some(pengguna.id), input).await.map_err(kirim_bisnis)?;

    Ok(Redirect::back().with("success", "Antrean laporan Kemenkes disusun."))
}

/// Kirim satu antrean laporan Kemenkes.
pub async fn kirim_kemkes(pengguna: Authenticated<User>, Params(antrean_id): Params<i64>) -> laravel::Result<Redirect> {
    let pelaku = crate::kernel::pelaku::Pelaku::from(&*pengguna);
    let antrean = kemkes::baca(antrean_id).await.map_err(kirim_bisnis)?;
    let hasil = kemkes::kirim(Some(&pelaku), antrean).await.map_err(kirim_bisnis)?;

    Ok(Redirect::back().with("success", format!("Antrean berstatus {}.", hasil.status_request)))
}

/// Halaman grouping INA-CBG.
pub async fn halaman_inacbg(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let groupings = inacbg::halaman().await?;
    let mut props: Props = props! {};
    props.insert(
        "groupings".to_owned(),
        serde_json::to_value(&groupings).expect("grouping terserialisasi"),
    );
    let tagihan_terkunci = crate::modules::kasir::Tagihan::query()
        .filter(crate::modules::kasir::Tagihan::terkunci.eq(true))
        .order_by(crate::modules::kasir::Tagihan::id.desc())
        .limit(100)
        .get()
        .await?
        .iter()
        .map(|t| {
            json!({
                "id": t.id,
                "nomor": t.nomor,
                "total": t.total.to_f64().unwrap_or(0.0),
            })
        })
        .collect::<Vec<_>>();
    props.insert("tagihans".to_owned(), json!(tagihan_terkunci));
    props.insert(
        "pendaftarans".to_owned(),
        serde_json::to_value(kunjungans_pilihan().await?).expect("kunjungan terserialisasi"),
    );

    Ok(inertia::render("module/pembayaran/grouping/index", props))
}

/// Kelompokkan tagihan terkunci ke kode CBG.
pub async fn simpan_grouping(
    pengguna: Authenticated<User>,
    Valid(input): Valid<inacbg::MasukanGrouping>,
) -> laravel::Result<Redirect> {
    let grouping = inacbg::kelompokkan(Some(pengguna.id), input)
        .await
        .map_err(kirim_bisnis)?;

    Ok(Redirect::back().with(
        "success",
        format!(
            "Grouping {} selesai: tarif {:.2}, tanggungan pasien {:.2}.",
            grouping.inacbg,
            grouping.tarif_inacbg.to_f64().unwrap_or(0.0),
            grouping.sisa_pasien.to_f64().unwrap_or(0.0)
        ),
    ))
}

/// Muat katalog tarif INA-CBG dari isi berkas CSV yang dikirim form.
pub async fn impor_katalog(Valid(input): Valid<MasukanKatalog>) -> laravel::Result<Redirect> {
    let (benar, salah) = inacbg::muat_katalog(&input.isi_csv, input.beri_sisa == Some(true))
        .await
        .map_err(kirim_bisnis)?;
    if salah > 0 {
        return Ok(Redirect::back().with("error", format!("Impor katalog: {benar} baris masuk, {salah} gagal.")));
    }

    Ok(Redirect::back().with("success", format!("Katalog INA-CBG dimuat: {benar} baris.")))
}

/// Halaman berkas klaim JKN.
pub async fn halaman_klaim(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let berkas = klaim::halaman().await?;
    let mut props: Props = props! {};
    props.insert(
        "berkas".to_owned(),
        serde_json::to_value(&berkas).expect("berkas terserialisasi"),
    );

    Ok(inertia::render("module/pembayaran/berkas-klaim/index", props))
}

/// Himpun berkas klaim satu periode.
pub async fn himpun_klaim(Valid(input): Valid<klaim::MasukanHimpun>) -> laravel::Result<Redirect> {
    let berkas = klaim::himpun(input).await.map_err(kirim_bisnis)?;

    Ok(Redirect::back().with(
        "success",
        format!(
            "Berkas {}-{} dihimpun ({} SEP).",
            berkas.tahun, berkas.bulan, berkas.jumlah_sep
        ),
    ))
}

/// Tandai berkas dikirim.
pub async fn kirim_berkas(pengguna: Authenticated<User>, Params(berkas_id): Params<i64>) -> laravel::Result<Redirect> {
    let berkas = klaim::baca(berkas_id).await.map_err(kirim_bisnis)?;
    klaim::tandai_dikirim(Some(pengguna.id), berkas)
        .await
        .map_err(kirim_bisnis)?;

    Ok(Redirect::back().with("success", "Berkas ditandai dikirim."))
}

/// Tandai berkas diterima.
pub async fn terima_berkas(Params(berkas_id): Params<i64>) -> laravel::Result<Redirect> {
    let berkas = klaim::baca(berkas_id).await.map_err(kirim_bisnis)?;
    klaim::tandai_diterima(berkas).await.map_err(kirim_bisnis)?;

    Ok(Redirect::back().with("success", "Berkas ditandai diterima."))
}

/// Halaman jejak bridging.
pub async fn halaman_jejak(_pengguna: Authenticated<User>, Query(saring): Query<SaringJejak>) -> laravel::Result<Page> {
    let daftar = jejak::daftar(saring.sistem.as_deref()).await?;
    let mut props: Props = props! {};
    props.insert(
        "daftar".to_owned(),
        serde_json::to_value(&daftar).expect("jejak terserialisasi"),
    );
    props.insert("saring".to_owned(), json!({ "sistem": saring.sistem }));

    Ok(inertia::render("module/integrasi/jejak/index", props))
}

/// Saring halaman jejak.
#[laravel::query]
pub struct SaringJejak {
    pub sistem: Option<String>,
}

/// Tanggal SEP opsional pada pencarian peserta.
#[laravel::query]
pub struct TanggalOpsi {
    pub tanggal: Option<String>,
}

/// Masukan hapus SEP dengan opsi pembatalan di BPJS.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanHapusBpjs {
    pub hapus_bpjs: Option<bool>,
}

/// Masukan pilihan pasien untuk antrean Satu Sehat.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanAntriPasien {
    #[validate(required, min_value(1))]
    pub pasien_id: i64,
}

/// Masukan muat katalog INA-CBG.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanKatalog {
    #[validate(required, max_length(5_000_000))]
    pub isi_csv: String,
    pub beri_sisa: Option<bool>,
}

/// Halaman panel kunjungan bridging: satu baris per kunjungan dengan status SEP dan Satu Sehat.
/// Izin panel mengikuti lama: `sep.view` atau `bridging_satusehat.view`.
pub async fn halaman_kunjungan(
    pengguna: Authenticated<User>,
    Query(saring): Query<SaringKunjungan>,
) -> laravel::Result<Page> {
    if !izinkan_panel(&pengguna).await {
        return Err(laravel::abort_with(403, "Tanpa izin bridging kunjungan."));
    }

    let daftar = kunjungan::halaman(&kunjungan::Saringan {
        tanggal: saring.tanggal.clone(),
        q: saring.q.clone().unwrap_or_default(),
    })
    .await?;

    let mut props: Props = props! {};
    props.insert(
        "daftar".to_owned(),
        serde_json::to_value(&daftar).expect("kunjungan terserialisasi"),
    );
    props.insert("saring".to_owned(), json!({ "q": saring.q, "tanggal": saring.tanggal }));
    props.insert(
        "izin".to_owned(),
        json!({
            "sepTerbit": izin(&pengguna, "sep.terbit").await,
            "sepKirim": izin(&pengguna, "sep.kirim").await,
            "satusehatSinkron": izin(&pengguna, "bridging_satusehat.sinkronisasi").await,
        }),
    );

    Ok(inertia::render("module/bridging-kunjungan/index", props))
}

/// Saring halaman panel kunjungan.
#[laravel::query]
pub struct SaringKunjungan {
    /// Teks `YYYY-MM-DD`; kosong berarti hari ini.
    pub tanggal: Option<String>,
    pub q: Option<String>,
}

/// Izin panel: salah satu dari `sep.view` atau `bridging_satusehat.view`, seperti
/// `abort_unless(.. || ..)` aplikasi lama.
async fn izinkan_panel(pengguna: &User) -> bool {
    periksa_izin(pengguna.id, "sep.view").await.is_ok()
        || periksa_izin(pengguna.id, "bridging_satusehat.view").await.is_ok()
}

/// Izin sinkron: salah satu dari `bridging_satusehat.sinkronisasi` atau `.send`.
async fn izinkan_sinkron(pengguna: &User) -> bool {
    periksa_izin(pengguna.id, "bridging_satusehat.sinkronisasi")
        .await
        .is_ok()
        || periksa_izin(pengguna.id, "bridging_satusehat.send").await.is_ok()
}

/// Sinkronkan Satu Sehat untuk satu kunjungan; hasil digabung jadi pesan flash seperti lama.
pub async fn sinkron_kunjungan(
    pengguna: Authenticated<User>,
    Params(kunjungan_id): Params<i64>,
) -> laravel::Result<Redirect> {
    if !izinkan_sinkron(&pengguna).await {
        return Ok(Redirect::back().with("error", "Tanpa izin sinkronisasi Satu Sehat."));
    }

    let pelaku = crate::kernel::pelaku::Pelaku::from(&*pengguna);
    match kunjungan::sinkronkan(&pelaku, kunjungan_id).await {
        Ok((sukses, pesan)) => Ok(Redirect::back().with(if sukses { "success" } else { "error" }, pesan)),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

/// Antrikan RL 4a (operasi) atau RL 4b (kelahiran) untuk satu periode; barisnya dihitung modul
/// `pelayanan`, pengirimannya lewat antrean laporan yang sudah ada.
pub async fn susun_rl4(pengguna: Authenticated<User>, Valid(input): Valid<MasukanRl4>) -> laravel::Result<Redirect> {
    let hasil = match input.jenis.as_str() {
        "rl4a" => kemkes::susun_rl4a(Some(pengguna.id), &input.dari, &input.sampai).await,
        "rl4b" => kemkes::susun_rl4b(Some(pengguna.id), &input.dari, &input.sampai).await,
        lain => {
            return Ok(Redirect::back().with(
                "error",
                format!("Jenis RL 4 `{lain}` tidak dikenal; yang sah rl4a dan rl4b."),
            ));
        }
    };

    match hasil {
        Ok(_) => Ok(Redirect::back().with(
            "success",
            format!(
                "Antrean {} periode {}–{} disusun.",
                input.jenis, input.dari, input.sampai
            ),
        )),
        Err(galat) => Ok(Redirect::back().with("error", galat.pesan)),
    }
}

/// Masukan penyusunan RL 4.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanRl4 {
    /// `rl4a` (operasi) atau `rl4b` (kelahiran).
    #[validate(required)]
    pub jenis: String,
    /// Teks `YYYY-MM-DD`.
    #[validate(required)]
    pub dari: String,
    /// Teks `YYYY-MM-DD`.
    #[validate(required)]
    pub sampai: String,
}

/// Galat inti menjadi flash galat.
fn kirim_bisnis(galat: Galat) -> laravel::Error {
    ke_galat_framework(galat)
}

/// Pilihan kunjungan untuk picker halaman SEP: 100 terbaru seperti halaman lama.
async fn kunjungans_pilihan() -> laravel::Result<Vec<crate::modules::pendaftaran::Pendaftaran>> {
    crate::modules::pendaftaran::Pendaftaran::query()
        .order_by(crate::modules::pendaftaran::Pendaftaran::id.desc())
        .limit(100)
        .get()
        .await
}

/// Rute modul bridging: halaman dan API, izin sama seperti aplikasi lama.
pub fn routes(route: &mut Router) {
    // Panel kunjungan bridging; izin per aksi diperiksa di handler karena bentuknya "atau"
    // (sep.view atau bridging_satusehat.view, dan seterusnya) seperti aplikasi lama.
    route.prefix("/bridging").middleware(Authenticate).group(|route| {
        route.get("/", halaman_kunjungan);
        route.post("/{kunjungan}/sinkron", sinkron_kunjungan);
    });

    rute_sep(route);
    rute_integrasi(route);
    rute_inacbg(route);
    rute_berkas_klaim(route);
}

/// Rute SEP: daftar, terbit, ubah, hapus, kirim ke BPJS, dan pembaruan balikannya.
fn rute_sep(route: &mut Router) {
    route
        .prefix("/sep")
        .middleware(Authenticate)
        .middleware(pastikan_modul("sep".to_owned()))
        .middleware(can("sep.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_sep);
            route.get("/peserta/{kartu}", cari_peserta);
            route.get("/rujukan/{noRujukan}", cari_rujukan);
        });

    route
        .prefix("/sep")
        .middleware(Authenticate)
        .middleware(pastikan_modul("sep".to_owned()))
        .middleware(can("sep.terbit".to_owned()))
        .group(|route| {
            route.post("/", simpan_sep);
        });

    route
        .prefix("/sep")
        .middleware(Authenticate)
        .middleware(pastikan_modul("sep".to_owned()))
        .middleware(can("sep.update".to_owned()))
        .group(|route| {
            route.put("/{sep}", ubah_sep);
        });

    route
        .prefix("/sep")
        .middleware(Authenticate)
        .middleware(pastikan_modul("sep".to_owned()))
        .middleware(can("sep.hapus".to_owned()))
        .group(|route| {
            route.delete("/{sep}", hapus_sep);
        });

    route
        .prefix("/sep")
        .middleware(Authenticate)
        .middleware(pastikan_modul("sep".to_owned()))
        .middleware(can("sep.kirim".to_owned()))
        .group(|route| {
            route.post("/{sep}/kirim", kirim_sep);
            route.put("/{sep}/bpjs", perbarui_bpjs_sep);
        });
}

/// Rute integrasi: panel Satu Sehat, antrean Kemenkes, dan jejak bridging.
fn rute_integrasi(route: &mut Router) {
    route
        .prefix("/integrasi")
        .middleware(Authenticate)
        .middleware(can("bridging_satusehat.view".to_owned()))
        .group(|route| {
            route.get("/satu-sehat", halaman_satu_sehat);
            route.post("/satu-sehat/pasien", antri_pasien);
            route.get("/jejak-bridging", halaman_jejak);
        });

    route
        .prefix("/integrasi")
        .middleware(Authenticate)
        .middleware(can("bridging_satusehat.sinkronisasi".to_owned()))
        .group(|route| {
            route.post("/satu-sehat/antrean", susun_kemkes);
            route.post("/satu-sehat/antrean/rl4", susun_rl4);
            route.post("/satu-sehat/antrean/{antrean}/kirim", kirim_kemkes);
        });
}

/// Rute INA-CBG: halaman grouping dan impor katalog tarif.
fn rute_inacbg(route: &mut Router) {
    route
        .prefix("/inacbg")
        .middleware(Authenticate)
        .middleware(can("inacbg.view".to_owned()))
        .group(|route| {
            route.get("/grouping", halaman_inacbg);
        });

    route
        .prefix("/inacbg")
        .middleware(Authenticate)
        .middleware(can("inacbg.grouping".to_owned()))
        .group(|route| {
            route.post("/grouping", simpan_grouping);
        });

    route
        .prefix("/inacbg")
        .middleware(Authenticate)
        .middleware(can("inacbg.katalog".to_owned()))
        .group(|route| {
            route.post("/katalog", impor_katalog);
        });
}

/// Rute berkas klaim: halaman, himpun, dan status kirim/terima BPJS.
fn rute_berkas_klaim(route: &mut Router) {
    route
        .prefix("/berkas-klaim")
        .middleware(Authenticate)
        .middleware(can("berkas_klaim.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_klaim);
        });

    route
        .prefix("/berkas-klaim")
        .middleware(Authenticate)
        .middleware(can("berkas_klaim.submit".to_owned()))
        .group(|route| {
            route.post("/himpun", himpun_klaim);
            route.post("/{berkas}/dikirim", kirim_berkas);
            route.post("/{berkas}/diterima", terima_berkas);
        });
}
