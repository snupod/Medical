//! Aksi billing gabungan rawat inap: akomodasi + visite + tindakan + obat
//! (perilaku `LayananBilling` aplikasi lama).

use laravel::model::{create, update};
use laravel::pagination::Paginator;
use serde::Serialize;

use crate::adaptor::galat::{dari_galat_framework, ke_galat_framework};
use crate::kernel::galat::{Galat, JenisGalat};

use super::domain;

/// Konversi nominal hitung (f64) ke desimal kolom.
fn desimal(angka: f64) -> laravel::numeric::Decimal {
    laravel::numeric::Decimal::try_from(angka).unwrap_or_default()
}
use super::models::BillingGabungan;

/// Baris billing pada prop halaman.
#[derive(Serialize)]
pub struct BarisBilling {
    pub id: i64,
    pub pendaftaran_id: i64,
    pub pasien_id: Option<i64>,
    pub tanggal_masuk: String,
    pub tanggal_keluar: Option<String>,
    pub nama_ruang: Option<String>,
    pub kelas: Option<String>,
    pub total_akomodasi: f64,
    pub total_visite: f64,
    pub total_tindakan: f64,
    pub total_obat: f64,
    pub total: f64,
    pub status: String,
}

/// Masukan penggabungan billing, sama dengan validasi halaman lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanGabung {
    #[validate(required, min_value(1))]
    pub pendaftaran_id: i64,
    pub pasien_id: Option<i64>,
    #[validate(required)]
    pub tanggal_masuk: jiff::civil::Date,
    pub tanggal_keluar: Option<jiff::civil::Date>,
    pub nama_ruang: Option<String>,
    pub kelas: Option<String>,
    #[validate(min_value(0))]
    pub total_visite: Option<f64>,
    #[validate(min_value(0))]
    pub total_tindakan: Option<f64>,
    #[validate(min_value(0))]
    pub total_obat: Option<f64>,
    /// Tarif kamar per hari manual; dipakai bila pencarian tarif kamar rawat inap tidak
    /// menemukan kombinasi nama ruang dan kelasnya.
    #[validate(min_value(0))]
    pub tarif_per_hari: Option<f64>,
}

/// Halaman daftar billing gabungan terbaru.
pub async fn halaman() -> laravel::Result<Paginator<BarisBilling>> {
    let daftar = BillingGabungan::query()
        .order_by(BillingGabungan::id.desc())
        .paginate(25)
        .await?;

    Ok(daftar.map(|b| BarisBilling {
        id: b.id,
        pendaftaran_id: b.pendaftaran_id,
        pasien_id: b.pasien_id,
        tanggal_masuk: b.tanggal_masuk.to_string(),
        tanggal_keluar: b.tanggal_keluar.map(|t| t.to_string()),
        nama_ruang: b.nama_ruang,
        kelas: b.kelas,
        total_akomodasi: b.total_akomodasi.to_f64().unwrap_or(0.0),
        total_visite: b.total_visite.to_f64().unwrap_or(0.0),
        total_tindakan: b.total_tindakan.to_f64().unwrap_or(0.0),
        total_obat: b.total_obat.to_f64().unwrap_or(0.0),
        total: b.total.to_f64().unwrap_or(0.0),
        status: b.status,
    }))
}

/// Gabung komponen billing satu periode perawatan; idempoten bila sudah terkunci dengan
/// komponen yang sama. Tarif kamar dicari dari tarif kamar modul rawat inap bila nama ruang
/// dan kelasnya diisi; `tarif_per_hari` menjadi cadangan manual.
pub async fn gabung(input: MasukanGabung, oleh: Option<i64>) -> laravel::Result<BillingGabungan> {
    let mut tarif = input.tarif_per_hari.unwrap_or(0.0);
    if let (Some(nama_ruang), Some(kelas)) = (
        input.nama_ruang.as_deref().filter(|n| !n.trim().is_empty()),
        input.kelas.as_deref().filter(|k| !k.trim().is_empty()),
    ) && let Some(kamar) = crate::modules::rawat_inap::TarifKamar::query()
        .filter(crate::modules::rawat_inap::TarifKamar::nama_ruang.eq(nama_ruang))
        .filter(crate::modules::rawat_inap::TarifKamar::kelas.eq(kelas))
        .filter(crate::modules::rawat_inap::TarifKamar::aktif.eq(true))
        .first()
        .await?
    {
        tarif = kamar.tarif_per_hari.to_f64().unwrap_or(0.0);
    }

    let hasil = domain::hitung_billing(
        domain::KeadaanBilling {
            tanggal_masuk: hari_unix(input.tanggal_masuk),
            tanggal_keluar: input.tanggal_keluar.map(hari_unix),
        },
        tarif,
        input.total_visite.unwrap_or(0.0),
        input.total_tindakan.unwrap_or(0.0),
        input.total_obat.unwrap_or(0.0),
    )
    .map_err(ke_galat_framework)?;

    let billing = create!(BillingGabungan {
        pendaftaran_id: input.pendaftaran_id,
        pasien_id: input.pasien_id,
        tanggal_masuk: input.tanggal_masuk,
        tanggal_keluar: input.tanggal_keluar,
        nama_ruang: input.nama_ruang.clone(),
        kelas: input.kelas.clone(),
        total_akomodasi: desimal(hasil.akomodasi),
        total_visite: desimal(domain::bulat2(input.total_visite.unwrap_or(0.0))),
        total_tindakan: desimal(domain::bulat2(input.total_tindakan.unwrap_or(0.0))),
        total_obat: desimal(domain::bulat2(input.total_obat.unwrap_or(0.0))),
        total: desimal(hasil.total),
        status: "draf".to_owned(),
        tagihan_id: None,
        dibuat_oleh: oleh,
    })
    .await?;

    Ok(billing)
}

/// Kunci hasil gabungan agar tidak berubah lagi; terkunci dua kali ditolak.
pub async fn kunci(mut billing: BillingGabungan) -> laravel::Result<BillingGabungan> {
    if billing.status == "terkunci" {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::AturanBisnis,
            "Billing sudah terkunci dan tidak dapat dikunci ulang.",
        )));
    }

    update!(billing {
        status: "terkunci".to_owned()
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(billing)
}

/// Hari unix (sejak 1970-01-01 UTC) dari tanggal; dipakai menghitung lama perawatan.
fn hari_unix(tanggal: jiff::civil::Date) -> i64 {
    tanggal
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .expect("tengah malam UTC selalu sah")
        .timestamp()
        .as_second()
        / 86_400
}
