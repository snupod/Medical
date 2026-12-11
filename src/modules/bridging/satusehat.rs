//! Token Satu Sehat dan antrean sinkronisasi FHIR satu pasien
//! (perilaku `PengelolaTokenSatuSehat` + `LayananSinkronSatuSehat` aplikasi lama).
//!
//! Penyusunan payload pasien mengikuti pembangun FHIR sederhana: identitas, nama, jenis
//! kelamin, tanggal lahir, dan nomor rekam medis. Resource kunjungan dan lainnya menyusul
//! bersama modul pendaftaran (tertunda).

use serde_json::{Value, json};

use crate::adaptor::waktu::sekarang;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::pelaku::Pelaku;
use laravel::http::client;
use laravel::model::{create, update};

use crate::modules::pasien::Pasien;

use super::jejak;
use super::kredensial::satu_sehat;
use super::models::{KemkesSinkron, KunciToken};

/// Sistem token yang disimpan pada kunci token.
pub const SISTEM_TOKEN: &str = "satusehat";

/// Token aktif dari kunci tersimpan, atau pembaharuan bila mendekati akhir.
pub async fn token() -> Result<String, Galat> {
    if let Some(kunci) = KunciToken::query()
        .filter(KunciToken::sistem.eq(SISTEM_TOKEN))
        .first()
        .await
        .map_err(galat_sistem)?
        && kunci.kedaluwarsa.is_some_and(|batas| batas > sekarang())
        && let Some(token) = kunci.access_token.filter(|t| !t.is_empty())
    {
        return Ok(token);
    }

    terbaru().await
}

/// Jalankan OAuth client_credentials; kedaluwarsa dari respons, bukan hardcode, dan
/// grant_type pada query string seperti tuntutan gateway Apigee.
pub async fn terbaru() -> Result<String, Galat> {
    let (url, client_id, client_secret) = satu_sehat().await.map_err(galat_sistem)?;
    if url.is_empty() || client_id.is_empty() || client_secret.is_empty() {
        return Err(galat_aturan(
            "Konfigurasi Satu Sehat belum lengkap. Isi auth_url, client_id, dan client_secret.",
        ));
    }

    let mulai = std::time::Instant::now();
    // Gateway Apigee Satu Sehat menuntut grant_type pada query string, bukan di badan
    // permintaan — di badan ia membalas 401 walau kredensial benar (temuan aplikasi lama).
    let jawaban = client::post(format!("{url}{}", if url.contains('?') { "&" } else { "?" }))
        .query(json!({ "grant_type": "client_credentials" }))
        .form([
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
        ])
        .await;
    let durasi = mulai.elapsed().as_millis() as u64;

    let hasil = match jawaban {
        Ok(jawaban) => {
            let kode = jawaban.status().as_u16() as u32;
            let isi = jawaban.json::<Value>().unwrap_or(Value::Null);
            jejak::catat(
                None,
                "satusehat",
                &url,
                "POST",
                None,
                None,
                Some(isi.clone()),
                Some(kode),
                Some(durasi),
            )
            .await;
            isi
        }
        Err(galat) => {
            jejak::catat(None, "satusehat", &url, "POST", None, None, None, Some(0), Some(durasi)).await;
            return Err(galat_aturan(&format!("Pengambilan token Satu Sehat gagal: {galat}")));
        }
    };

    let token = hasil["access_token"].as_str().unwrap_or_default().to_owned();
    if token.is_empty() {
        return Err(galat_aturan("Respons Satu Sehat tanpa access_token."));
    }
    let kedaluwarsa_detik = hasil["expires_in"].as_i64().unwrap_or(3600).saturating_sub(30).max(30);
    let kedaluwarsa =
        jiff::Timestamp::from_second(sekarang().as_second() + kedaluwarsa_detik).expect("detik kedaluwarsa sah");

    simpan_token(token.clone(), kedaluwarsa).await.map_err(galat_sistem)?;

    Ok(token)
}

/// Simpan atau perbarui kunci token satu sistem.
async fn simpan_token(token: String, kedaluwarsa: jiff::Timestamp) -> laravel::Result<()> {
    if let Some(mut kunci) = KunciToken::query()
        .filter(KunciToken::sistem.eq(SISTEM_TOKEN))
        .first()
        .await?
    {
        kunci
            .update()
            .access_token(Some(token))
            .kedaluwarsa(Some(kedaluwarsa))
            .await?;
        return Ok(());
    }

    create!(KunciToken {
        sistem: SISTEM_TOKEN.to_owned(),
        access_token: Some(token),
        kedaluwarsa: Some(kedaluwarsa),
        metadata_lain: None,
    })
    .await?;

    Ok(())
}

/// Antrikan pasien untuk sinkronisasi Patient: idempoten atas kunci lokal `pasien:{id}`.
pub async fn antri_pasien(pasien: &Pasien) -> laravel::Result<KemkesSinkron> {
    let kunci = format!("pasien:{}", pasien.id);
    let payload = patient_fhir(pasien).await;

    if let Some(mut lama) = KemkesSinkron::query()
        .filter(KemkesSinkron::resource.eq("Patient"))
        .filter(KemkesSinkron::kunci_lokal.eq(&kunci))
        .first()
        .await?
    {
        lama.update()
            .payload(Some(payload.clone()))
            .status_request("menunggu".to_owned())
            .await?;
        lama.payload = Some(payload);
        return Ok(lama);
    }

    create!(KemkesSinkron {
        resource: "Patient".to_owned(),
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
}

/// Kirim satu antrean ke Satu Sehat; tanpa token jawab `menunggu`, jawaban 2xx berisi id
/// menjadi `selesai`, selain itu `gagal_permanen`.
pub async fn kirim(pelaku: Option<&Pelaku>, antrean: KemkesSinkron) -> Result<KemkesSinkron, Galat> {
    let token = match token().await {
        Ok(token) => token,
        Err(_) => return tandai_menunggu(antrean).await,
    };
    let Some(payload) = antrean.payload.clone() else {
        return Err(galat_aturan("Antrean tanpa payload tidak dapat dikirim."));
    };

    let fhir = endpoint_fhir();
    let (kode_http, isi) = kirim_fhir(pelaku, &fhir, &payload, token).await;
    simpan_hasil_kirim(antrean, kode_http, isi).await
}

/// Tandai antrean menunggu bila token tidak tersedia.
async fn tandai_menunggu(mut antrean: KemkesSinkron) -> Result<KemkesSinkron, Galat> {
    antrean
        .update()
        .status_request("menunggu".to_owned())
        .await
        .map_err(galat_sistem)?;
    Ok(antrean)
}

/// Endpoint FHIR sandbox bawaan; instalasi yang memakai produksi mengisi
/// SATUSEHAT_FHIR_URL seperti transport aplikasi lama.
fn endpoint_fhir() -> String {
    std::env::var("SATUSEHAT_FHIR_URL")
        .unwrap_or_else(|_| "https://api-satusehat-stg.kemkes.go.id/fhir-r4/v1".to_owned())
}

/// POST payload ke FHIR lalu catat jejaknya; kembalikan kode dan isi jawaban.
async fn kirim_fhir(pelaku: Option<&Pelaku>, fhir: &str, payload: &Value, token: String) -> (u32, Value) {
    let mulai = std::time::Instant::now();
    let jawaban = client::post(fhir).token(token).accept_json().json(payload).await;
    let durasi = mulai.elapsed().as_millis() as u64;

    let (kode_http, isi) = match jawaban {
        Ok(jawaban) => {
            let kode = jawaban.status().as_u16() as u32;
            let isi = jawaban.json::<Value>().unwrap_or(Value::Null);
            (kode, isi)
        }
        Err(galat) => (0, json!({ "galat_transport": galat.to_string() })),
    };
    jejak::catat(
        pelaku,
        "satusehat",
        fhir,
        "POST",
        None,
        Some(payload.clone()),
        Some(isi.clone()),
        Some(kode_http),
        Some(durasi),
    )
    .await;

    (kode_http, isi)
}

/// Simpan status akhir kiriman pada antrean: 2xx selesai, selain itu gagal permanen.
async fn simpan_hasil_kirim(mut antrean: KemkesSinkron, kode_http: u32, isi: Value) -> Result<KemkesSinkron, Galat> {
    let status = if (200..300).contains(&kode_http) {
        "selesai"
    } else {
        "gagal_permanen"
    };
    let ref_id = isi["id"].as_str().map(str::to_owned);
    let percobaan = antrean.percobaan + 1;

    update!(antrean {
        status_request: status.to_owned(),
        respons: Some(isi),
        kode_http: Some(kode_http),
        kirim_pada: Some(sekarang()),
        percobaan,
        ref_id,
    })
    .await
    .map_err(galat_sistem)?;

    Ok(antrean)
}

/// Payload FHIR Patient dari baris pasien; kolom wajib FHIR yang belum tersimpan tetap kosong.
/// Gender mengikuti aplikasi lama: `jenis_kelamin`, lalu `seks` dari formulir pendaftaran
/// yang tersimpan sebagai id kelamin; namanya dibaca dari data induk kelamin karena nomor
/// urut data induk tidak tetap.
async fn patient_fhir(pasien: &Pasien) -> Value {
    let nama = json!([{ "use": "official", "text": pasien.nama }]);
    let mut sumber_kelamin = pasien
        .jenis_kelamin
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_default();
    if sumber_kelamin.is_empty()
        && let Some(kelamin_id) = pasien.kelamin_id
        && let Ok(Some(kelamin)) = crate::modules::master::Kelamin::find(kelamin_id).await
    {
        sumber_kelamin = kelamin.nama;
    }
    let atas = sumber_kelamin.trim().to_uppercase();
    let gender = if atas == "P" || atas == "2" || atas == "FEMALE" || atas.contains("PEREMPUAN") {
        "female"
    } else if atas == "L" || atas == "1" || atas == "MALE" || atas.contains("LAKI") || atas == "LELAKI" {
        "male"
    } else {
        "unknown"
    };
    let mut patient = json!({
        "resourceType": "Patient",
        "identifier": [],
        "name": nama,
        "gender": gender,
    });
    if let Some(lahir) = &pasien.tanggal_lahir {
        patient["birthDate"] = json!(lahir.to_string());
    }
    if let Some(nik) = pasien.nik.as_deref().filter(|n| !n.is_empty()) {
        patient["identifier"] = json!([{ "system": "https://fhir.kemkes.go.id/id/nik", "value": nik }]);
    }

    patient
}

/// Tanggal hari ini menurut zona aplikasi; dipakai penyusun payload.
fn galat_aturan(pesan: &str) -> Galat {
    Galat::baru(JenisGalat::AturanBisnis, pesan.to_owned())
}

fn galat_sistem(galat: laravel::Error) -> Galat {
    Galat::baru(JenisGalat::Sistem, galat.to_string())
}
