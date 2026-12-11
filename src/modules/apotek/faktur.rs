//! Faktur apotek (`apotekadd`): faktur, baris prabayar, dan pengurangan stok FEFO.
//!
//! Pembayaran (verifikasi kasir) milik modul `kasir`; di sini hanya faktur berstatus kasir 0
//! dan titik kaitnya: pembaruan `status_apotek` pada episode pelayanan disambungkan bersama
//! modul `pelayanan`, dan pembacaan harga jual klinik bersama modul `gudang`.

use laravel::db::col;
use laravel::model::create;
use serde_json::{Value, json};

use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::waktu::tanggal;

use super::models::{Apotek, ApotekPrebayar};

/// Konversi nominal masukan (f64) ke desimal kolom.
fn desimal(angka: f64) -> laravel::numeric::Decimal {
    laravel::numeric::Decimal::try_from(angka).unwrap_or_default()
}
use super::pengurang;

/// Satu baris obat pada form faktur.
#[derive(serde::Deserialize, Clone)]
pub struct BarisFaktur {
    pub nama: Option<String>,
    pub kode: Option<String>,
    pub harga: Option<f64>,
    pub qty: Option<f64>,
    pub total: Option<f64>,
}

/// Masukan form faktur; bentuknya sama dengan `apotekadd` lama (`tabel_apotek_harga_hidden`).
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    pub no_rawat: Option<String>,
    #[validate(required)]
    pub no_rm: String,
    pub pasien_id: Option<i64>,
    #[validate(required)]
    pub nama: String,
    pub alamat: Option<String>,
    #[validate(required)]
    pub resep: String,
    #[validate(required)]
    pub faktur_apotek: String,
    pub dokter: Option<String>,
    pub dokter_id: Option<i64>,
    pub poli: Option<String>,
    pub poli_id: Option<i64>,
    #[validate(required)]
    pub penjamin: String,
    pub penjamin_id: Option<i64>,
    pub nilai_embis_input: Option<f64>,
    #[validate(required)]
    pub sub_total_hidden: f64,
    pub embalase_total_hidden: Option<f64>,
    #[validate(required)]
    pub total_hidden: f64,
    pub note_apotek: Option<String>,
    #[validate(required)]
    pub tabel_apotek_harga_hidden: String,
}

/// Terbitkan faktur: header, baris prabayar, potong stok FEFO, dan status kasir 0.
pub async fn terbit(input: &Masukan, petugas: i64) -> laravel::Result<Apotek> {
    if Apotek::query()
        .filter(Apotek::kode_faktur.eq(&input.faktur_apotek))
        .exists()
        .await?
    {
        return Err(galat_validasi("faktur_apotek", "Transaksi sudah pernah dilakukan."));
    }

    let identitas = identitas(input).await?;
    let baris: Vec<BarisFaktur> = parse_baris(&input.tabel_apotek_harga_hidden)?;
    let kebutuhan = pengurang::kebutuhan_dari(&kebutuhan_potongan(&baris));

    let hari = tanggal(crate::adaptor::waktu::sekarang())?;
    let faktur = input.faktur_apotek.clone();
    let isi = input;
    laravel::db::transaction(async move |_| {
        let header = create!(Apotek {
            kode_faktur: faktur.clone(),
            no_rm: identitas.no_rm.clone(),
            pasien_id: identitas.pasien_id,
            no_rawat: isi.no_rawat.clone(),
            nama: identitas.nama.clone().unwrap_or_else(|| isi.nama.clone()),
            alamat: isi.alamat.clone(),
            tanggal: hari,
            jenis_resep: isi.resep.clone(),
            jenis_rawat: "RAWAT JALAN".to_owned(),
            poli: identitas.poli.clone(),
            poli_id: identitas.poli_id,
            dokter: identitas.dokter.clone(),
            dokter_id: identitas.dokter_id,
            penjamin: identitas.penjamin.clone().unwrap_or_else(|| isi.penjamin.clone()),
            penjamin_id: identitas.penjamin_id,
            embalase_poin: desimal(isi.nilai_embis_input.unwrap_or(0.0)),
            sub_total: desimal(isi.sub_total_hidden),
            embis_total: desimal(isi.embalase_total_hidden.unwrap_or(0.0)),
            total: desimal(isi.total_hidden),
            note_apotek: isi.note_apotek.clone(),
            status_kasir: 0,
        })
        .await?;
        simpan_prabayar(&faktur, isi, hari, &baris).await?;
        pengurang::kurangi(&kebutuhan, "apotek_faktur", header.id, &faktur, petugas).await?;
        Ok(header)
    })
    .await
}

/// Daftar potongan stok dari baris faktur yang bernama dan berjumlah positif.
fn kebutuhan_potongan(baris: &[BarisFaktur]) -> Vec<(String, f64)> {
    baris
        .iter()
        .filter_map(|b| {
            let kode = b.kode.as_deref()?.to_owned();
            let qty = b.qty.unwrap_or(0.0);
            (qty > 0.0 && !kode.is_empty()).then_some((kode, qty))
        })
        .collect()
}

/// Simpan baris prabayar faktur; satu baris per butir tabel harga tersembunyi.
async fn simpan_prabayar(
    faktur: &str,
    isi: &Masukan,
    hari: jiff::civil::Date,
    baris: &[BarisFaktur],
) -> laravel::Result<()> {
    for b in baris {
        create!(ApotekPrebayar {
            kode_faktur: faktur.to_owned(),
            no_rm: isi.no_rm.clone(),
            nama: isi.nama.clone(),
            tanggal: hari,
            nama_obat_alkes: b.nama.clone().unwrap_or_else(|| "-".to_owned()),
            kode_obat_alkes: b.kode.clone().unwrap_or_else(|| "-".to_owned()),
            harga: desimal(b.harga.unwrap_or(0.0)),
            qty: desimal(b.qty.unwrap_or(0.0)),
            total: desimal(b.total.unwrap_or(0.0)),
        })
        .await?;
    }

    Ok(())
}

/// Identitas faktur dari master pasien/dokter/poli/penjamin; teks lama tetap snapshot.
struct Identitas {
    pasien_id: Option<i64>,
    no_rm: Option<String>,
    nama: Option<String>,
    dokter_id: Option<i64>,
    dokter: Option<String>,
    poli_id: Option<i64>,
    poli: Option<String>,
    penjamin_id: Option<i64>,
    penjamin: Option<String>,
}

/// Rangkai identitas dari master bila id-nya dikirim; no_rawat disambungkan bersama modul
/// `pendaftaran` (F4-04).
async fn identitas(input: &Masukan) -> laravel::Result<Identitas> {
    let pasien = match input.pasien_id {
        Some(id) => crate::modules::pasien::Pasien::find(id).await?,
        None => None,
    };
    let dokter = match input.dokter_id {
        Some(id) => crate::modules::sdm_payroll::Dokter::find(id).await?,
        None => None,
    };
    let poli = match input.poli_id {
        Some(id) => crate::modules::master::Poli::find(id).await?,
        None => None,
    };
    let penjamin = match input.penjamin_id {
        Some(id) => crate::modules::master::Penjamin::find(id).await?,
        None => None,
    };
    Ok(Identitas {
        pasien_id: input.pasien_id,
        no_rm: pasien
            .as_ref()
            .map(|p| p.no_rm.clone())
            .or_else(|| Some(input.no_rm.clone())),
        nama: pasien
            .as_ref()
            .map(|p| p.nama.clone())
            .or_else(|| Some(input.nama.clone())),
        dokter_id: input.dokter_id,
        dokter: dokter.map(|d| d.nama).or(input.dokter.clone()),
        poli_id: input.poli_id,
        poli: poli.map(|p| p.nama).or(input.poli.clone()),
        penjamin_id: input.penjamin_id,
        penjamin: penjamin.map(|p| p.nama).or_else(|| Some(input.penjamin.clone())),
    })
}

/// Baca baris obat dari JSON form faktur; bentuk tidak sah ditolak.
fn parse_baris(teks: &str) -> laravel::Result<Vec<BarisFaktur>> {
    serde_json::from_str::<Vec<BarisFaktur>>(teks)
        .map_err(|_| galat_validasi("tabel_apotek_harga_hidden", "Baris faktur tidak sah."))
}

/// Nomor faktur resep berikutnya: `RSP-YYYYMMDD-NNNNN`.
pub async fn kode_faktur() -> laravel::Result<Value> {
    Ok(json!({ "kode": nomor_baru("RSP").await? }))
}

/// Nomor pasien beli bebas berikutnya: `BBS-NNNN`.
pub async fn no_rm_bebas() -> laravel::Result<Value> {
    let mut nomor = 1i64;
    let mut cari = laravel::db::table("apoteks")
        .filter(col("no_rm").like("BBS-%"))
        .order_by(col("id").desc())
        .value("no_rm")
        .await?;
    if let Some(Value::String(no)) = cari.take()
        && let Some(sisa) = no.rsplit('-').next()
        && let Ok(terakhir) = sisa.parse::<i64>()
    {
        nomor = terakhir + 1;
    }
    Ok(json!({ "no_rm": format!("BBS-{nomor:04}") }))
}

/// Nomor faktur beli bebas berikutnya: `BBS-YYYYMMDD-NNNNN`.
pub async fn kode_faktur_bebas() -> laravel::Result<Value> {
    Ok(json!({ "kode_faktur": nomor_baru("BBS").await? }))
}

/// Nomor berurutan dengan awalan tertentu; angka terakhir pada faktur apa pun dengan awalan itu.
async fn nomor_baru(awalan: &str) -> laravel::Result<String> {
    let hari = tanggal(crate::adaptor::waktu::sekarang())?;
    let mut nomor = 1i64;
    let mut cari = laravel::db::table("apoteks")
        .filter(col("kode_faktur").like(format!("{awalan}-%")))
        .order_by(col("id").desc())
        .value("kode_faktur")
        .await?;
    if let Some(Value::String(kode)) = cari.take()
        && let Some(sisa) = kode.rsplit('-').next()
        && let Ok(terakhir) = sisa.parse::<i64>()
    {
        nomor = terakhir + 1;
    }
    Ok(format!("{awalan}-{}-{nomor:05}", hari.strftime("%Y%m%d")))
}

/// Galat validasi pada satu field; menjawab seperti `back()->withErrors` lama.
fn galat_validasi(field: &str, pesan: &str) -> laravel::Error {
    Galat::baru(JenisGalat::TidakValid, format!("{field}: {pesan}")).into()
}
