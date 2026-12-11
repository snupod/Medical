//! Kredensial bridging: dibaca dari kredensial yang disimpan modul pengaturan, tanpa
//! menyebut nama tabelnya.

use std::env;

use super::domain::Kredensial;
use crate::modules::pengaturan::{SetBpjs, SetSehat};

/// Kredensial VClaim: konfigurasi `services.bpjs` diutamakan, sisa yang kurang diisi dari
/// kredensial yang disimpan pengaturan.
pub async fn vclaim() -> laravel::Result<Kredensial> {
    let mut k = Kredensial {
        url: env_teks("BPJS_VCLAIM_URL"),
        cons_id: env_teks("BPJS_CONSID"),
        secret: env_teks("BPJS_SECRET"),
        user_key: env_teks("BPJS_USER_KEY"),
        ppk: env_teks("BPJS_PPK"),
    };

    if !k.lengkap()
        && let Some(set) = SetBpjs::query().order_by(SetBpjs::id).first().await?
    {
        if k.cons_id.is_empty() {
            k.cons_id = set.consid;
        }
        if k.secret.is_empty() {
            k.secret = set.secret_key;
        }
        if k.user_key.is_empty() {
            k.user_key = set.user_key;
        }
        if k.ppk.is_empty() {
            k.ppk = set.kpfk;
        }
    }

    Ok(k)
}

/// Segmen layanan WS PCare pada jalur URL (variabel lama `BPJS_Pcare_Service`); PCare memakai
/// host dan kredensial yang sama dengan VClaim, hanya segmen jalurnya yang berbeda.
pub fn pcare_layanan() -> String {
    env_teks("BPJS_PCARE_SERVICE")
}

/// Kredensial Satu Sehat: auth url gateway, client id, dan client secret.
pub async fn satu_sehat() -> laravel::Result<(String, String, String)> {
    let mut url = env_teks("SATUSEHAT_AUTH_URL");
    let mut client_id = env_teks("SATUSEHAT_CLIENT_ID");
    let mut client_secret = env_teks("SATUSEHAT_CLIENT_SECRET");

    if url.is_empty() || client_id.is_empty() || client_secret.is_empty() {
        let set = SetSehat::query().order_by(SetSehat::id).first().await?;
        if let Some(set) = set {
            if url.is_empty() {
                url = set.org_id;
            }
            if client_id.is_empty() {
                client_id = set.client_id;
            }
            if client_secret.is_empty() {
                client_secret = set.client_secret;
            }
        }
    }

    Ok((url, client_id, client_secret))
}

/// Baca variabel lingkungan sebagai teks yang dipangkas.
fn env_teks(nama: &str) -> String {
    env::var(nama).unwrap_or_default().trim().to_owned()
}
