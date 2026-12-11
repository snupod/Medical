//! Proses `bridging_kunjungan`: satu panel per kunjungan berisi status SEP BPJS dan Satu Sehat
//! beserta aksinya (perilaku `BridgingKunjungan_Controller` aplikasi lama).
//!
//! Data kunjungan dibaca lewat API publik modul `pendaftaran`, `master`, `pasien`, dan
//! `sdm_payroll` — bukan SQL langsung ke tabelnya. Aksi sinkronisasi Satu Sehat mengantrikan
//! Patient dan Encounter lalu mengirim keduanya; SEP tetap dikerjakan proses `bridging_sep`.

use std::collections::BTreeMap;
use std::str::FromStr;

use laravel::model::{create, update};
use laravel::pagination::Paginator;
use serde::Serialize;

use crate::adaptor::waktu::sekarang;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::pelaku::Pelaku;
use crate::modules::master::{Penjamin, Poli};
use crate::modules::pasien::Pasien;
use crate::modules::pendaftaran::Pendaftaran;
use crate::modules::pengaturan::SetSehat;
use crate::modules::sdm_payroll::Dokter;

use super::models::{KemkesSinkron, Sep};
use super::satusehat;

/// Jumlah baris tiap halaman panel, seperti lama.
pub const BARIS_PER_HALAMAN: u64 = 25;

/// Saringan panel: `tanggal` teks `YYYY-MM-DD` (kosong berarti hari ini zona aplikasi) dan `q`
/// untuk nomor register, nomor RM, atau nama pasien.
#[derive(Clone, Debug, Default)]
pub struct Saringan {
    pub tanggal: Option<String>,
    pub q: String,
}

/// Baris panel satu kunjungan; bentuknya sama dengan prop halaman lama.
#[derive(Serialize)]
pub struct BarisKunjungan {
    pub id: i64,
    pub nomor_register: String,
    pub nomor_rm: String,
    pub tanggal_kujungan: String,
    pub pasien: Option<PasienPanel>,
    pub poli: Option<String>,
    pub dokter: Option<String>,
    pub penjamin: Option<String>,
    pub sep: Option<SepPanel>,
    pub satusehat: StatusSatuSehat,
}

/// Ringkasan pasien pada baris panel.
#[derive(Serialize)]
pub struct PasienPanel {
    pub id: i64,
    pub nama: String,
    pub no_rm: String,
    pub no_bpjs: Option<String>,
}

/// Ringkasan SEP kunjungan pada baris panel.
#[derive(Serialize)]
pub struct SepPanel {
    pub id: i64,
    pub no_sep: String,
    pub status: String,
    pub status_bridging: String,
}

/// Status sinkronisasi Satu Sehat milik kunjungan; `None` berarti belum diantrikan.
#[derive(Serialize, Default)]
pub struct StatusSatuSehat {
    pub patient: Option<String>,
    pub encounter: Option<String>,
}

/// Halaman panel kunjungan satu tanggal, terbaru dahulu, dengan status bridgingnya. Delapan
/// kueri berapa pun isinya: kunjungan (hitung + baca), pasien, poli, dokter, penjamin, SEP,
/// dan sinkron Satu Sehat — satu kueri per halaman, tanpa N+1.
pub async fn halaman(saringan: &Saringan) -> laravel::Result<Paginator<BarisKunjungan>> {
    let halaman = kueri_kunjungan(saringan).await?;
    let baris = halaman.items();

    let id_pasien: Vec<i64> = baris.iter().filter_map(|p| p.pasien_id).collect();
    let id_poli: Vec<i64> = baris.iter().filter_map(|p| p.poli_id).collect();
    let id_dokter: Vec<i64> = baris.iter().filter_map(|p| p.dokter_id).collect();
    let id_penjamin: Vec<i64> = baris.iter().filter_map(|p| p.Penjamin).collect();
    let id_kunjungan: Vec<i64> = baris.iter().map(|p| p.id).collect();

    let pasien = baca_pasien(&id_pasien).await?;
    let poli = baca_poli(&id_poli).await?;
    let dokter = baca_dokter(&id_dokter).await?;
    let penjamin = baca_penjamin(&id_penjamin).await?;
    let sep = sep_terakhir(&id_kunjungan).await?;
    let sinkron = status_satu_sehat(&id_pasien, &id_kunjungan).await?;

    Ok(halaman.map(|k| baris_panel(&k, &pasien, &poli, &dokter, &penjamin, &sep, &sinkron)))
}

/// Kueri halaman kunjungan: satu tanggal (awalan `tanggal_kujungan`) plus saring kata kunci.
async fn kueri_kunjungan(saringan: &Saringan) -> laravel::Result<Paginator<Pendaftaran>> {
    let mut kueri = Pendaftaran::query()
        // Kolom `tanggal_kujungan` teks `YYYY-MM-DD HH:MM:SS`; pola awalan memilah satu hari.
        // Tanggal tak sah mencocokkan apa adanya sehingga hasilnya kosong, seperti `whereDate`
        // aplikasi lama — bukan galat.
        .filter(Pendaftaran::tanggal_kujungan.like(format!("{}%", pola_tanggal(saringan.tanggal.as_deref()))))
        .order_by(Pendaftaran::id.desc());

    let kata = saringan.q.trim();
    if !kata.is_empty() {
        let pola = format!("%{kata}%");
        let mut saring = Pendaftaran::nomor_register.like(pola.clone()) | Pendaftaran::nomor_rm.like(pola.clone());
        let id_nama: Vec<i64> = Pasien::query()
            .filter(Pasien::nama.like(pola))
            .limit(500)
            .get()
            .await?
            .into_iter()
            .map(|p| p.id)
            .collect();
        if !id_nama.is_empty() {
            saring |= Pendaftaran::pasien_id.is_in(&id_nama);
        }
        kueri = kueri.filter(saring);
    }

    kueri.paginate(BARIS_PER_HALAMAN).await
}

/// Rakit satu baris panel dari baris kunjungan dan peta-peta pendukungnya.
fn baris_panel(
    k: &Pendaftaran,
    pasien: &BTreeMap<i64, Pasien>,
    poli: &BTreeMap<i64, String>,
    dokter: &BTreeMap<i64, String>,
    penjamin: &BTreeMap<i64, String>,
    sep: &BTreeMap<i64, Sep>,
    sinkron: &BTreeMap<String, KemkesSinkron>,
) -> BarisKunjungan {
    BarisKunjungan {
        id: k.id,
        nomor_register: k.nomor_register.clone(),
        nomor_rm: k.nomor_rm.clone(),
        tanggal_kujungan: k.tanggal_kujungan.clone(),
        pasien: k.pasien_id.and_then(|id| pasien.get(&id)).map(|p| PasienPanel {
            id: p.id,
            nama: p.nama.clone(),
            no_rm: p.no_rm.clone(),
            no_bpjs: p.no_bpjs.clone(),
        }),
        poli: k.poli_id.and_then(|id| poli.get(&id).cloned()),
        dokter: k.dokter_id.and_then(|id| dokter.get(&id).cloned()),
        penjamin: k.Penjamin.and_then(|id| penjamin.get(&id).cloned()),
        sep: sep.get(&k.id).map(|s| SepPanel {
            id: s.id,
            no_sep: s.no_sep.clone(),
            status: s.status.clone(),
            status_bridging: s.status_bridging.clone(),
        }),
        satusehat: satu_sehat_baris(sinkron, k.pasien_id, k.id),
    }
}

/// Pola awalan tanggal untuk saringan: tanggal sah dipakai apa adanya, kosong berarti hari ini
/// menurut zona aplikasi, dan teks tak sah dikembalikan apa adanya (hasil saringan kosong).
fn pola_tanggal(teks: Option<&str>) -> String {
    match teks.map(str::trim).filter(|t| !t.is_empty()) {
        Some(teks) => teks.to_owned(),
        None => crate::kernel::waktu::tanggal(sekarang())
            .map(|d| d.to_string())
            .expect("tanggal hari ini menurut zona aplikasi selalu sah"),
    }
}

/// Pasien satu halaman: satu kueri.
async fn baca_pasien(id: &[i64]) -> laravel::Result<BTreeMap<i64, Pasien>> {
    if id.is_empty() {
        return Ok(Default::default());
    }
    Ok(Pasien::query()
        .filter(Pasien::id.is_in(id))
        .get()
        .await?
        .into_iter()
        .map(|p| (p.id, p))
        .collect())
}

/// Nama poli satu halaman: satu kueri.
async fn baca_poli(id: &[i64]) -> laravel::Result<BTreeMap<i64, String>> {
    if id.is_empty() {
        return Ok(Default::default());
    }
    Ok(Poli::query()
        .filter(Poli::id.is_in(id))
        .get()
        .await?
        .into_iter()
        .map(|p| (p.id, p.nama))
        .collect())
}

/// Nama dokter satu halaman: satu kueri.
async fn baca_dokter(id: &[i64]) -> laravel::Result<BTreeMap<i64, String>> {
    if id.is_empty() {
        return Ok(Default::default());
    }
    Ok(Dokter::query()
        .filter(Dokter::id.is_in(id))
        .get()
        .await?
        .into_iter()
        .map(|d| (d.id, d.nama))
        .collect())
}

/// Nama penjamin satu halaman: satu kueri.
async fn baca_penjamin(id: &[i64]) -> laravel::Result<BTreeMap<i64, String>> {
    if id.is_empty() {
        return Ok(Default::default());
    }
    Ok(Penjamin::query()
        .filter(Penjamin::id.is_in(id))
        .get()
        .await?
        .into_iter()
        .map(|p| (p.id, p.nama))
        .collect())
}

/// SEP terbaru tiap kunjungan: satu kueri seluruh halaman, yang pertama per kunjungan menang.
async fn sep_terakhir(id_kunjungan: &[i64]) -> laravel::Result<BTreeMap<i64, Sep>> {
    if id_kunjungan.is_empty() {
        return Ok(Default::default());
    }
    let mut terbaru: BTreeMap<i64, Sep> = BTreeMap::new();
    let daftar = Sep::query()
        .filter(Sep::pendaftaran_id.is_in(id_kunjungan))
        .order_by(Sep::id.desc())
        .get()
        .await?;
    for sep in daftar {
        if let Some(kunjungan) = sep.pendaftaran_id
            && !terbaru.contains_key(&kunjungan)
        {
            terbaru.insert(kunjungan, sep);
        }
    }
    Ok(terbaru)
}

/// Status sinkronisasi Satu Sehat pasien dan kunjungan satu halaman: satu kueri.
async fn status_satu_sehat(
    id_pasien: &[i64],
    id_kunjungan: &[i64],
) -> laravel::Result<BTreeMap<String, KemkesSinkron>> {
    let mut kunci: Vec<String> = id_pasien.iter().map(|id| format!("pasien:{id}")).collect();
    kunci.extend(id_kunjungan.iter().map(|id| format!("kunjungan:{id}")));
    if kunci.is_empty() {
        return Ok(Default::default());
    }
    Ok(KemkesSinkron::query()
        .filter(KemkesSinkron::kunci_lokal.is_in(&kunci))
        .get()
        .await?
        .into_iter()
        .map(|s| (s.kunci_lokal.clone(), s))
        .collect())
}

/// Status Satu Sehat satu baris panel.
fn satu_sehat_baris(
    sinkron: &BTreeMap<String, KemkesSinkron>,
    pasien_id: Option<i64>,
    kunjungan_id: i64,
) -> StatusSatuSehat {
    StatusSatuSehat {
        patient: pasien_id
            .and_then(|id| sinkron.get(&format!("pasien:{id}")))
            .map(|s| s.status_request.clone()),
        encounter: sinkron
            .get(&format!("kunjungan:{kunjungan_id}"))
            .map(|s| s.status_request.clone()),
    }
}

/// Aksi sinkronisasi Satu Sehat satu kunjungan: antrikan Patient (bila pasien ada) dan
/// Encounter, lalu kirim yang masih menunggu; pesan hasilnya digabung seperti lama. Jawab
/// `(ada_selesai, pesan)`.
pub async fn sinkronkan(pelaku: &Pelaku, pendaftaran_id: i64) -> Result<(bool, String), Galat> {
    let kunjungan = Pendaftaran::query()
        .filter(Pendaftaran::id.eq(pendaftaran_id))
        .first()
        .await
        .map_err(galat_sistem)?
        .ok_or_else(|| galat_tidak_ada("Kunjungan tidak ditemukan."))?;

    let pasien: Option<Pasien> = match kunjungan.pasien_id {
        Some(id) => Pasien::query()
            .filter(Pasien::id.eq(id))
            .first()
            .await
            .map_err(galat_sistem)?,
        None => None,
    };

    if let Some(pasien) = &pasien {
        satusehat::antri_pasien(pasien).await.map_err(galat_sistem)?;
    }
    antri_kunjungan(&kunjungan, pasien.as_ref()).await?;

    let mut kunci: Vec<String> = pasien.iter().map(|p| format!("pasien:{}", p.id)).collect();
    kunci.push(format!("kunjungan:{}", kunjungan.id));
    let entri = KemkesSinkron::query()
        .filter(KemkesSinkron::kunci_lokal.is_in(&kunci))
        .get()
        .await
        .map_err(galat_sistem)?;

    let mut hasil: Vec<String> = Vec::new();
    let mut ada_selesai = false;
    for satu in entri {
        // Entri yang sudah selesai atau gagal permanen dilaporkan apa adanya, seperti mesin
        // lama yang idempoten: hanya yang menunggu yang dikirim ulang.
        if satu.status_request != "menunggu" {
            ada_selesai |= satu.status_request == "selesai";
            hasil.push(satu.status_request.clone());
            continue;
        }
        match satusehat::kirim(Some(pelaku), satu).await {
            Ok(terkirim) => {
                ada_selesai |= terkirim.status_request == "selesai";
                hasil.push(terkirim.status_request);
            }
            Err(galat) => hasil.push(format!("gagal: {}", galat.pesan)),
        }
    }

    let pesan = format!("Satu Sehat untuk {}: {}", kunjungan.nomor_register, hasil.join(", "));
    Ok((ada_selesai, pesan))
}

/// Antrikan Encounter kunjungan dengan kunci idempoten `kunjungan:{id}`; payload diperbarui
/// hanya bila entri masih menunggu, seperti `antri` mesin lama.
async fn antri_kunjungan(kunjungan: &Pendaftaran, pasien: Option<&Pasien>) -> Result<KemkesSinkron, Galat> {
    let kunci = format!("kunjungan:{}", kunjungan.id);
    let ref_pasien = ref_id_terkirim("pasien", kunjungan.pasien_id).await?;
    let payload = payload_encounter(kunjungan, pasien, ref_pasien.as_deref()).await;

    if let Some(lama) = KemkesSinkron::query()
        .filter(KemkesSinkron::resource.eq("Encounter"))
        .filter(KemkesSinkron::kunci_lokal.eq(&kunci))
        .first()
        .await
        .map_err(galat_sistem)?
    {
        if lama.status_request == "menunggu" {
            let mut lama = lama;
            update!(lama {
                payload: Some(payload.clone())
            })
            .await
            .map_err(galat_sistem)?;
            lama.payload = Some(payload);
            return Ok(lama);
        }
        return Ok(lama);
    }

    create!(KemkesSinkron {
        resource: "Encounter".to_owned(),
        kunci_lokal: kunci,
        ref_id: None,
        status_request: "menunggu".to_owned(),
        payload: Some(payload),
        respons: None,
        kode_http: None,
        kirim_pada: None,
        percobaan: 0,
    })
    .await
    .map_err(galat_sistem)
}

/// RefId satu resource lokal yang sudah terkirim; bila belum, `None`.
async fn ref_id_terkirim(resource: &str, id: Option<i64>) -> Result<Option<String>, Galat> {
    let Some(id) = id else {
        return Ok(None);
    };
    let kunci = format!("{resource}:{id}");
    Ok(KemkesSinkron::query()
        .filter(KemkesSinkron::resource.eq(resource))
        .filter(KemkesSinkron::kunci_lokal.eq(&kunci))
        .filter(KemkesSinkron::status_request.eq("selesai"))
        .first()
        .await
        .map_err(galat_sistem)?
        .and_then(|s| s.ref_id))
}

/// Payload FHIR Encounter dari kunjungan: profil resmi Satu Sehat, identifier nomor register,
/// status mengikuti final hasil, waktu mulai ISO8601, dan penyedia layanan bila org terisi.
async fn payload_encounter(
    kunjungan: &Pendaftaran,
    pasien: Option<&Pasien>,
    ref_pasien: Option<&str>,
) -> serde_json::Value {
    let mut payload = serde_json::json!({
        "resourceType": "Encounter",
        "meta": { "profile": ["https://fhir.kemkes.go.id/r4/StructureDefinition/Encounter"] },
        "identifier": [{
            "system": "https://fhir.kemkes.go.id/id/encounter",
            "value": kunjungan.nomor_register,
            "use": "official",
        }],
        "status": if kunjungan.final_hasil { "finished" } else { "in-progress" },
        "class": {
            "system": "http://terminology.hl7.org/CodeSystem/v3-ActCode",
            "code": "AMB",
            "display": "ambulatory",
        },
        "subject": {
            "reference": match ref_pasien {
                Some(id) => format!("Patient/{id}"),
                None => format!("PATIENT-REF:pasien:{}", kunjungan.pasien_id.unwrap_or_default()),
            },
            "display": pasien.map(|p| p.nama.clone()).unwrap_or_default(),
        },
        "period": { "start": tanggal_mulai(&kunjungan.tanggal_kujungan) },
    });

    let org_id: Option<String> = SetSehat::query()
        .order_by(SetSehat::id)
        .first()
        .await
        .ok()
        .flatten()
        .map(|s| s.org_id)
        .filter(|org| !org.is_empty());
    if let Some(org) = org_id {
        payload["serviceProvider"] = serde_json::json!({ "reference": format!("Organization/{org}") });
    }

    payload
}

/// Waktu mulai ISO8601 dari teks `YYYY-MM-DD HH:MM:SS` zona aplikasi; teks tak terurai
/// dikirim apa adanya supaya tak ada waktu yang menghilang.
fn tanggal_mulai(teks: &str) -> String {
    let cala = teks.replacen(' ', "T", 1);
    match jiff::civil::DateTime::from_str(&cala)
        .ok()
        .and_then(|dt| dt.in_tz(crate::kernel::waktu::ZONA_WAKTU).ok())
    {
        Some(waktu) => waktu.timestamp().to_string(),
        None => teks.to_owned(),
    }
}

fn galat_sistem(galat: laravel::Error) -> Galat {
    Galat::baru(JenisGalat::Sistem, galat.to_string())
}

fn galat_tidak_ada(pesan: &str) -> Galat {
    Galat::baru(JenisGalat::TidakAda, pesan.to_owned())
}
