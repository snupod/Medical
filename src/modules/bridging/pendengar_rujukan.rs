//! Pendengar PCare atas [`crate::modules::pelayanan::RujukanPelayananDikirim`]: meneruskan
//! rujukan baru ke PCare (`kunjungan/v1`) dengan transport JSON bertanda tangan dan mencatat
//! jejaknya. Perilaku lama `add_rujukan` (controller rujukan dokter dan bidan): kirim tanpa
//! menunggu balasan — kegagalan jaringan atau penolakan BPJS tidak menggagalkan alur klinik,
//! hanya tercatat pada jejak bridging.
//!
//! Host dan kredensial dipinjam VClaim (satu sumber `set_bpjs`, seperti lama); segmen layanan
//! WS PCare dibaca dari `BPJS_PCARE_SERVICE` karena jalurnya berbeda dari VClaim.

use laravel::event::{Event, listener};

use crate::modules::pelayanan::RujukanPelayananDikirim;

use super::domain;
use super::jejak;
use super::kredensial::{pcare_layanan, vclaim};
use super::transport;

/// Nama sistem pada jejak bridging untuk WS PCare rujukan.
pub const SISTEM: &str = "bpjs-pcare";

/// Pendengar event rujukan pelayanan: rujukan dikirim ke PCare tanpa menunggu balasan;
/// kredensial yang belum diisi atau kunjungan/rujukan yang hilang hanya tercatat. Pendengar
/// berjalan tanpa konteks pengguna, jadi jejaknya tanpa pelaku.
#[listener]
pub async fn rujukan_pelayanan_dikirim(event: Event<RujukanPelayananDikirim>) {
    if let Err(galat) = teruskan(&event).await {
        laravel::report(laravel::Error::msg(format!(
            "Penerusan rujukan PCare untuk {} gagal: {galat}",
            event.nomor_register
        )));
    }
}

/// Rakit payload rujukan dari kunjungan, SOAP dokter, dan rujukan lalu kirim lewat transport
/// JSON bertanda tangan. Tanpa konfigurasi atau tanpa data, hanya jejak yang ditulis — alur
/// klinik lanjut. Jejak pengiriman sungguhan dicatat transport sendiri, sekali catat.
async fn teruskan(event: &RujukanPelayananDikirim) -> Result<(), String> {
    let kredensial = vclaim().await.map_err(|galat| galat.to_string())?;
    let layanan = pcare_layanan();
    if !kredensial.siap() || layanan.is_empty() {
        jejak_tanpa_konfigurasi(event, &kredensial, &layanan).await;
        return Ok(());
    }

    let jalur = format!("{layanan}/kunjungan/v1");
    let data = match muat_data(event).await {
        Ok(data) => data,
        Err(galat) => {
            jejak_gagal(event, &jalur, galat).await;
            return Ok(());
        }
    };

    let hasil = transport::kirim_json(None, &kredensial, SISTEM, &jalur, domain::payload_rujukan_pcare(&data)).await?;
    if !domain::jawaban_sukses(hasil.kode_http, &hasil.isi) {
        // Kirim tanpa menunggu balasan artinya penolakan BPJS tidak menghentikan klinik;
        // jejaknya sudah tercatat transport, lognya memudahkan pencarian.
        laravel::report(laravel::Error::msg(format!(
            "Rujukan PCare untuk {} ditolak BPJS: {}",
            event.nomor_register,
            domain::pesan_jawaban(&hasil.isi)
        )));
    }

    Ok(())
}

/// Baca data gabungan rujukan lewat API publik modul yang lebih dasar: kunjungan dari
/// pendaftaran beserta induknya (pasien, poli, dokter), rujukan beserta revisi terakhirnya
/// dari pelayanan, dan SOAP dokter beserta ICD dan obatnya. Kunjungan atau rujukan yang
/// hilang menjadi pesan kegagalan; SOAP yang hilang memakai nilai bawaan seperti lama.
async fn muat_data(event: &RujukanPelayananDikirim) -> Result<domain::DataRujukanPcare, String> {
    let kunjungan = muat_kunjungan(&event.nomor_register).await?;
    let (rujukan, detail) = muat_rujukan(&event.nomor_register).await?;
    let (pasien, poli, dokter) = muat_induk(&kunjungan).await;
    let (soap, icd, terapi_obat) = muat_soap(&event.nomor_register).await?;

    let kd_ppk = detail
        .as_ref()
        .and_then(|d| d.tujuan_rujukan_spesialis.clone().filter(|t| !t.is_empty()))
        .or_else(|| detail.as_ref().and_then(|d| d.tujuan_rujukan_khusus.clone()))
        .unwrap_or_else(|| event.tujuan.clone());
    let tgl_est_rujuk = rujukan.tanggal_rujukan.map(domain::tanggal_panjang).unwrap_or_else(|| {
        domain::tanggal_panjang(
            crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang())
                .expect("tanggal hari ini menurut zona aplikasi selalu sah"),
        )
    });

    Ok(gabung_pcare(
        kunjungan,
        pasien,
        poli,
        dokter,
        soap,
        icd,
        detail,
        terapi_obat,
        kd_ppk,
        tgl_est_rujuk,
    ))
}

/// Rakit bodi PCare dari seluruh hasil muat; nilai kurang memakai bawaan seperti lama.
#[allow(clippy::too_many_arguments)]
fn gabung_pcare(
    kunjungan: Pendaftaran,
    pasien: Option<Pasien>,
    poli: Option<Poli>,
    dokter: Option<Dokter>,
    soap: Option<SoapDokter>,
    icd: Option<SoapDokterIcd>,
    detail: Option<RujukanDetail>,
    terapi_obat: String,
    kd_ppk: String,
    tgl_est_rujuk: String,
) -> domain::DataRujukanPcare {
    domain::DataRujukanPcare {
        no_kartu: pasien.and_then(|p| p.no_bpjs.clone()).unwrap_or_default(),
        tgl_daftar: domain::tanggal_panjang_iso(&kunjungan.tanggal_kujungan),
        kd_poli: poli.map(|p| p.kode).unwrap_or_default(),
        kd_dokter: dokter.and_then(|d| d.kode).unwrap_or_default(),
        keluhan: domain::keluhan_dari_table_data(soap.as_ref().and_then(|s| s.table_data.as_deref())),
        sistole: domain::angka(soap.as_ref().and_then(|s| s.sistol.as_deref())),
        diastole: domain::angka(soap.as_ref().and_then(|s| s.distol.as_deref())),
        berat_badan: domain::angka(soap.as_ref().and_then(|s| s.berat.as_deref())),
        tinggi_badan: domain::angka(soap.as_ref().and_then(|s| s.tinggi.as_deref())),
        resp_rate: domain::angka(soap.as_ref().and_then(|s| s.rr.as_deref())),
        heart_rate: domain::angka(soap.as_ref().and_then(|s| s.nadi.as_deref())),
        lingkar_perut: domain::angka(soap.as_ref().and_then(|s| s.lingkar_perut.as_deref())),
        suhu: soap
            .as_ref()
            .and_then(|s| s.suhu.clone())
            .unwrap_or_else(|| "36.5".to_owned()),
        anamnesa: soap.as_ref().and_then(|s| s.anamnesa.clone()),
        kode_diag1: icd.and_then(|i| i.kode_icd10.clone()),
        terapi_obat,
        terapi_non_obat: soap.as_ref().and_then(|s| s.plan.clone()).unwrap_or_default(),
        kd_ppk,
        tgl_est_rujuk,
        kd_tacc: detail
            .as_ref()
            .and_then(|d| d.kategori_rujukan.as_deref())
            .and_then(|t| t.trim().parse::<i64>().ok())
            .unwrap_or(-1),
        alasan_tacc: detail.as_ref().and_then(|d| d.alasan_tacc.clone()),
        kd_sub_spesialis: detail.as_ref().and_then(|d| d.sub_spesialis.clone()),
        kd_sarana: detail.as_ref().and_then(|d| d.sarana.clone()),
        kd_khusus: detail.as_ref().and_then(|d| d.igd_rujukan_khusus.clone()),
        kd_sub_spesialis_khusus: detail.as_ref().and_then(|d| d.subspesialis_khusus.clone()),
    }
}

use crate::modules::master::Poli;
use crate::modules::pasien::Pasien;
use crate::modules::pelayanan::{Rujukan, RujukanDetail, SoapDokter, SoapDokterIcd, SoapDokterObat};
use crate::modules::pendaftaran::Pendaftaran;
use crate::modules::sdm_payroll::Dokter;

/// Kunjungan pendaftaran atas nomor register; pesan bila hilang.
async fn muat_kunjungan(nomor_register: &str) -> Result<Pendaftaran, String> {
    Pendaftaran::query()
        .filter(Pendaftaran::nomor_register.eq(nomor_register))
        .first()
        .await
        .map_err(|galat| galat.to_string())?
        .ok_or_else(|| "Kunjungan tidak ditemukan pada pendaftaran; tidak ada yang dikirim.".to_owned())
}

/// Rujukan terakhir beserta revisinya; pesan bila rujukan tidak ada.
async fn muat_rujukan(nomor_register: &str) -> Result<(Rujukan, Option<RujukanDetail>), String> {
    let rujukan = Rujukan::query()
        .filter(Rujukan::nomor_register.eq(nomor_register))
        .first()
        .await
        .map_err(|galat| galat.to_string())?
        .ok_or_else(|| "Rujukan tidak ditemukan pada pelayanan; tidak ada yang dikirim.".to_owned())?;
    let detail = RujukanDetail::query()
        .filter(RujukanDetail::pelayanan_rujukan_id.eq(rujukan.id))
        .order_by(RujukanDetail::id.desc())
        .first()
        .await
        .map_err(|galat| galat.to_string())?;

    Ok((rujukan, detail))
}

/// Induk kunjungan: pasien, poli, dan dokter bila id-nya terisi.
async fn muat_induk(kunjungan: &Pendaftaran) -> (Option<Pasien>, Option<Poli>, Option<Dokter>) {
    let pasien = match kunjungan.pasien_id {
        Some(id) => Pasien::find(id).await.ok().flatten(),
        None => None,
    };
    let poli = match kunjungan.poli_id {
        Some(id) => Poli::find(id).await.ok().flatten(),
        None => None,
    };
    let dokter = match kunjungan.dokter_id {
        Some(id) => Dokter::find(id).await.ok().flatten(),
        None => None,
    };

    (pasien, poli, dokter)
}

/// SOAP dokter terakhir kunjungan: baris utama, ICD pertama, dan ringkasan terapi obatnya.
async fn muat_soap(nomor_register: &str) -> Result<(Option<SoapDokter>, Option<SoapDokterIcd>, String), String> {
    let soap = SoapDokter::query()
        .filter(SoapDokter::no_rawat.eq(nomor_register))
        .order_by(SoapDokter::id.desc())
        .first()
        .await
        .map_err(|galat| galat.to_string())?;
    let icd = SoapDokterIcd::query()
        .filter(SoapDokterIcd::no_rawat.eq(nomor_register))
        .order_by(SoapDokterIcd::id.asc())
        .first()
        .await
        .map_err(|galat| galat.to_string())?;
    let obat = SoapDokterObat::query()
        .filter(SoapDokterObat::no_rawat.eq(nomor_register))
        .get()
        .await
        .map_err(|galat| galat.to_string())?;
    let terapi_obat = if obat.is_empty() {
        "tidak ada obat".to_owned()
    } else {
        obat.iter().map(|o| o.nama_obat.clone()).collect::<Vec<_>>().join(", ")
    };

    Ok((soap, icd, terapi_obat))
}

/// Jejak tanpa konfigurasi: kredensial BPJS atau segmen layanan PCare belum diisi; tidak ada
/// yang dikirim, penjelasannya pada `respons`.
async fn jejak_tanpa_konfigurasi(event: &RujukanPelayananDikirim, kredensial: &domain::Kredensial, layanan: &str) {
    let mut pesan = Vec::new();
    if !kredensial.siap() {
        pesan.push("Kredensial BPJS belum lengkap".to_owned());
    }
    if layanan.is_empty() {
        pesan.push("Segmen layanan PCare (BPJS_PCARE_SERVICE) belum diisi".to_owned());
    }
    pesan.push("rujukan PCare tidak dikirim.".to_owned());

    jejak::catat(
        None,
        SISTEM,
        "(belum dikonfigurasi)",
        "POST",
        None,
        Some(serde_json::json!({
            "nomor_register": event.nomor_register,
            "tujuan": event.tujuan,
        })),
        Some(serde_json::json!({ "pesan": pesan.join("; ") })),
        None,
        None,
    )
    .await;
}

/// Jejak kegagalan muat data dengan penjelasan pada `respons`, tanpa menggagalkan pemanggil.
async fn jejak_gagal(event: &RujukanPelayananDikirim, jalur: &str, galat: String) {
    jejak::catat(
        None,
        SISTEM,
        jalur,
        "POST",
        None,
        Some(serde_json::json!({
            "nomor_register": event.nomor_register,
            "tujuan": event.tujuan,
        })),
        Some(serde_json::json!({ "pesan": galat })),
        Some(0),
        None,
    )
    .await;
}
