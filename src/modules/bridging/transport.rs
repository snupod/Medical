//! Transport HTTP VClaim: tanda tangan X-Cons-ID/X-Timestamp/X-Signature dibangun ulang tiap
//! panggilan, X-User-Key header terpisah, dan semua arah tercatat pada jejak bridging.

use serde_json::Value;

use laravel::http::client;

use crate::kernel::pelaku::Pelaku;
use crate::kernel::waktu::setempat;

use super::domain::Kredensial;
use super::jejak;

/// Hasil satu panggilan: kode HTTP dan isinya.
pub struct HasilKirim {
    pub kode_http: u32,
    pub isi: Value,
}

/// Kirim permintaan ke VClaim; jawaban BPJS dibaca sebagai JSON tanpa dekripsi seperti
/// transport aplikasi lama.
pub async fn kirim(
    pelaku: Option<&Pelaku>,
    kredensial: &Kredensial,
    metode: &str,
    path: &str,
    payload: Value,
) -> Result<HasilKirim, String> {
    if kredensial.url.is_empty() {
        return Err(
            "Konfigurasi BPJS VClaim belum lengkap. Isi BPJS_VCLAIM_URL (+ BPJS_CONSID/BPJS_SECRET/BPJS_USER_KEY)."
                .to_owned(),
        );
    }
    if kredensial.cons_id.is_empty() || kredensial.secret.is_empty() || kredensial.user_key.is_empty() {
        return Err("Kredensial VClaim belum lengkap: butuh consId, secret, dan user key.".to_owned());
    }

    let header = tandatangan(&kredensial.cons_id, &kredensial.secret);
    let url = format!(
        "{}/{}",
        kredensial.url.trim_end_matches('/'),
        path.trim_start_matches('/')
    );
    let (kode_http, isi) = kirim_vclaim(&url, &header, kredensial, metode, &payload).await;
    jejak::catat(
        pelaku,
        "bpjs-vclaim",
        &url,
        metode,
        None,
        Some(payload),
        Some(isi.clone()),
        Some(kode_http),
        None,
    )
    .await;

    Ok(HasilKirim { kode_http, isi })
}

/// Susun permintaan sesuai metode, pasang keempat header VClaim, kirim, dan baca jawabannya.
async fn kirim_vclaim(
    url: &str,
    header: &HeaderTanda,
    kredensial: &Kredensial,
    metode: &str,
    payload: &Value,
) -> (u32, Value) {
    let permintaan = match metode.to_ascii_lowercase().as_str() {
        "get" => client::get(url).accept_json().query(payload),
        "put" => client::put(url).form(form_isi(payload)),
        "delete" => client::delete(url).form(form_isi(payload)),
        _ => client::post(url).form(form_isi(payload)),
    };
    let jawaban = permintaan
        .header("X-Cons-ID", header.cons_id.clone())
        .header("X-Timestamp", header.timestamp.clone())
        .header("X-Signature", header.signature.clone())
        .header("X-User-Key", kredensial.user_key.clone())
        .await;
    jawaban_hasil(jawaban).await
}

/// Baca jawaban HTTP menjadi pasangan kode dan isi; kegagalan jaringan menjadi kode 0 dengan
/// penanda galat transport.
async fn jawaban_hasil(jawaban: Result<client::Response, client::Error>) -> (u32, Value) {
    match jawaban {
        Ok(jawaban) => {
            let kode = jawaban.status().as_u16() as u32;
            let isi = jawaban.json::<Value>().unwrap_or(Value::Null);
            (kode, isi)
        }
        Err(galat) => (0, serde_json::json!({ "galat_transport": galat.to_string() })),
    }
}

/// Ratakan payload menjadi pasangan kunci berkurung seperti bentuk form PHP
/// (`request[t_sep][noKartu]=0091R001...`).
fn form_isi(payload: &Value) -> Vec<(String, String)> {
    let mut pasangan = Vec::new();
    ratakan("", payload, &mut pasangan);
    pasangan
}

/// Rekursi perataan: objek menjadi `[kunci]`, larik menjadi `[indeks]`, skalar jadi pasangan.
fn ratakan(awalan: &str, nilai: &Value, pasangan: &mut Vec<(String, String)>) {
    match nilai {
        Value::Object(isi) => {
            for (kunci, isi) in isi {
                let kunci = if awalan.is_empty() {
                    kunci.clone()
                } else {
                    format!("{awalan}[{kunci}]")
                };
                ratakan(&kunci, isi, pasangan);
            }
        }
        Value::Array(isi) => {
            for (indeks, isi) in isi.iter().enumerate() {
                let kunci = format!("{awalan}[{indeks}]");
                ratakan(&kunci, isi, pasangan);
            }
        }
        Value::Null => pasangan.push((awalan.to_owned(), String::new())),
        lain => pasangan.push((awalan.to_owned(), lain.to_string())),
    }
}

/// Tanda tangan trio header pada satu momen (HMAC-SHA256 hex atas password memakai
/// consId dan timestamp).
struct HeaderTanda {
    cons_id: String,
    timestamp: String,
    signature: String,
}

/// Hitung trio tanda tangan VClaim; timestamp detik menurut zona aplikasi seperti lama.
fn tandatangan(cons_id: &str, secret: &str) -> HeaderTanda {
    if cons_id.is_empty() || secret.is_empty() {
        return HeaderTanda {
            cons_id: cons_id.to_owned(),
            timestamp: String::new(),
            signature: String::new(),
        };
    }

    let timestamp = match setempat(crate::adaptor::waktu::sekarang()) {
        Ok(waktu) => waktu.timestamp().to_string(),
        Err(_) => crate::adaptor::waktu::sekarang().as_second().to_string(),
    };
    let pesan = format!("{cons_id}&{timestamp}");
    let signature = super::kripto::hmac_sha256_hex(secret.as_bytes(), pesan.as_bytes());

    HeaderTanda {
        cons_id: cons_id.to_owned(),
        timestamp,
        signature,
    }
}

/// Kirim permintaan POST berbodi JSON ke layanan WS BPJS — Antrean PCare memakai bodi JSON,
/// bukan bentuk form seperti VClaim (`Http::post($url, $data)` aplikasi lama). Tanda tangan
/// dan jejaknya dibangun di sini, sekali catat, sama seperti [`kirim`].
pub async fn kirim_json(
    pelaku: Option<&Pelaku>,
    kredensial: &Kredensial,
    sistem: &str,
    path: &str,
    payload: Value,
) -> Result<HasilKirim, String> {
    if kredensial.url.is_empty() {
        return Err(
            "Konfigurasi BPJS belum lengkap. Isi BPJS_VCLAIM_URL (+ BPJS_CONSID/BPJS_SECRET/BPJS_USER_KEY).".to_owned(),
        );
    }
    if kredensial.cons_id.is_empty() || kredensial.secret.is_empty() || kredensial.user_key.is_empty() {
        return Err("Kredensial BPJS belum lengkap: butuh consId, secret, dan user key.".to_owned());
    }

    let header = tandatangan(&kredensial.cons_id, &kredensial.secret);
    let url = format!(
        "{}/{}",
        kredensial.url.trim_end_matches('/'),
        path.trim_start_matches('/')
    );
    let mulai = std::time::Instant::now();
    let jawaban = client::post(&url)
        .header("X-Cons-ID", header.cons_id.clone())
        .header("X-Timestamp", header.timestamp.clone())
        .header("X-Signature", header.signature.clone())
        .header("X-User-Key", kredensial.user_key.clone())
        .accept_json()
        .json(&payload)
        .await;
    let durasi = mulai.elapsed().as_millis() as u64;

    let (kode_http, isi) = jawaban_hasil(jawaban).await;
    jejak::catat(
        pelaku,
        sistem,
        &url,
        "POST",
        None,
        Some(payload),
        Some(isi.clone()),
        Some(kode_http),
        Some(durasi),
    )
    .await;

    Ok(HasilKirim { kode_http, isi })
}
