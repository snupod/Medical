//! Pendengar PCare atas [`crate::modules::pelayanan::AntrianPelayananDiperbarui`]: meneruskan
//! tahap kunjungan ke API Antrean WS PCare (`antrean/panggil`) dengan transport bertanda tangan
//! dan mencatat jejaknya. Perilaku lama `kirimStatusBpjsAntrean` (controller dokter, bidan, dan
//! SO perawat): kirim tanpa menunggu balasan — kegagalan jaringan atau BPJS tidak menggagalkan
//! alur klinik, hanya tercatat pada jejak bridging.
//!
//! Tanda tangan memakai transport VClaim yang ada: URL dasar dan trio header sama, segmen
//! layanan WS menyatu pada jalur seperti pola rute VClaim di modul ini.

use laravel::event::{Event, listener};

use crate::modules::pelayanan::AntrianPelayananDiperbarui;

use super::domain;
use super::jejak;
use super::kredensial::vclaim;
use super::transport;

/// Nama sistem pada jejak bridging untuk Antrean WS PCare.
pub const SISTEM: &str = "bpjs-antrean-pcare";

/// Pemetaan kejadian antrian pelayanan menjadi status Antrean PCare, mengikuti aplikasi lama:
/// `hadir` dan `selesai_perawat` menjadi 1 (mulai/masih pemeriksaan perawat — SO perawat lama
/// mengirim status 1 saat tersimpan), `dilayani` menjadi 2 (sedang dilayani dokter), dan
/// `selesai_dokter` maupun `selesai_bidan` menjadi 3. Kejadian lain diabaikan.
pub fn status_pcare(kejadian: &str) -> Option<u8> {
    match kejadian {
        "hadir" | "selesai_perawat" => Some(1),
        "dilayani" => Some(2),
        "selesai_dokter" | "selesai_bidan" => Some(3),
        _ => None,
    }
}

/// Pendengar event antrian pelayanan: kejadian yang dipetakan dikirim ke Antrean PCare tanpa
/// menunggu balasan; kredensial yang belum diisi atau kejadian tanpa pemetaan hanya tercatat.
/// Pendengar berjalan tanpa konteks pengguna, jadi jejaknya tanpa pelaku.
#[listener]
pub async fn antrian_pelayanan_diperbarui(event: Event<AntrianPelayananDiperbarui>) {
    let Some(status) = status_pcare(&event.kejadian) else {
        jejak_lewati(&event, "kejadian tidak dipetakan ke status PCare").await;
        return;
    };

    if let Err(galat) = teruskan(&event, status).await {
        laravel::report(laravel::Error::msg(format!(
            "Penerusan antrean PCare untuk {} gagal: {galat}",
            event.nomor_register
        )));
    }
}

/// Bangun payload Antrean WS dari kunjungan lalu kirim lewat transport JSON bertanda tangan.
/// Tanpa kredensial atau tanpa data kunjungan, hanya jejak yang ditulis — alur klinik lanjut.
/// Jejak pengiriman sungguhan dicatat transport sendiri, sekali catat.
async fn teruskan(event: &AntrianPelayananDiperbarui, status: u8) -> Result<(), String> {
    let kredensial = vclaim().await.map_err(|galat| galat.to_string())?;
    if !kredensial.siap() {
        jejak_tanpa_kredensial(event).await;
        return Ok(());
    }

    let Some(panggilan) = muat_kunjungan(event).await else {
        jejak_gagal(
            event,
            status,
            serde_json::Value::Null,
            "Kunjungan tidak ditemukan pada pendaftaran; tidak ada yang dikirim.".to_owned(),
        )
        .await;
        return Ok(());
    };

    let payload =
        domain::payload_antrean_pcare(&panggilan, status, crate::adaptor::waktu::sekarang().as_second() * 1000);
    let hasil = transport::kirim_json(None, &kredensial, SISTEM, "antrean/panggil", payload).await?;
    if !domain::jawaban_antrean_sukses(&hasil.isi) {
        // Kirim tanpa menunggu balasan artinya penolakan BPJS tidak menghentikan klinik;
        // jejaknya sudah tercatat transport, lognya memudahkan pencarian.
        laravel::report(laravel::Error::msg(format!(
            "Antrean PCare untuk {} ditolak BPJS: {}",
            event.nomor_register,
            domain::pesan_jawaban(&hasil.isi)
        )));
    }

    Ok(())
}

/// Baca kunjungan `nomor_register` lewat API publik pendaftaran beserta induknya (pasien,
/// poli, dokter — masing-masing lewat model milik modulnya) dan rakit datanya; kunjungan tanpa
/// nomor antrean tetap dikirim dengan nomor kosong, seperti payload lama.
async fn muat_kunjungan(event: &AntrianPelayananDiperbarui) -> Option<domain::AntreanPcare> {
    use crate::modules::master::Poli;
    use crate::modules::pasien::Pasien;
    use crate::modules::pendaftaran::Pendaftaran;
    use crate::modules::sdm_payroll::Dokter;

    let kunjungan = Pendaftaran::query()
        .filter(Pendaftaran::nomor_register.eq(&event.nomor_register))
        .first()
        .await
        .ok()
        .flatten()?;

    let poli = match kunjungan.poli_id {
        Some(id) => Poli::find(id).await.ok().flatten(),
        None => None,
    };
    let dokter = match kunjungan.dokter_id {
        Some(id) => Dokter::find(id).await.ok().flatten(),
        None => None,
    };
    let pasien = match kunjungan.pasien_id {
        Some(id) => Pasien::find(id).await.ok().flatten(),
        None => None,
    };

    let (angka, _) = kunjungan
        .antrian
        .as_deref()
        .map(crate::modules::pendaftaran::domain::komponen_antrian)
        .unwrap_or((None, 0));

    Some(domain::AntreanPcare {
        tanggal_periksa: kunjungan.tanggal_kujungan.chars().take(10).collect(),
        kode_poli: poli.map(|p| p.kode).unwrap_or_default(),
        nomor_kartu: pasien.and_then(|p| p.no_bpjs).unwrap_or_default(),
        kode_dokter: dokter.and_then(|d| d.kode).unwrap_or_default(),
        nomor_antrean: kunjungan.antrian.unwrap_or_default(),
        angka_antrean: angka,
    })
}

/// Jejak tanpa kredensial: tidak ada yang dikirim, penjelasannya pada `respons`.
async fn jejak_tanpa_kredensial(event: &AntrianPelayananDiperbarui) {
    jejak::catat(
        None,
        SISTEM,
        "(belum dikonfigurasi)",
        "POST",
        None,
        Some(serde_json::json!({
            "nomor_register": event.nomor_register,
            "no_rawat": event.no_rawat,
            "kejadian": event.kejadian,
        })),
        Some(serde_json::json!({ "pesan": "Kredensial BPJS belum lengkap; antrean PCare tidak dikirim." })),
        None,
        None,
    )
    .await;
}

/// Jejak kejadian yang tidak dipetakan ke status PCare.
async fn jejak_lewati(event: &AntrianPelayananDiperbarui, pesan: &str) {
    jejak::catat(
        None,
        SISTEM,
        "(tidak dikirim)",
        "POST",
        None,
        Some(serde_json::json!({
            "nomor_register": event.nomor_register,
            "kejadian": event.kejadian,
        })),
        Some(serde_json::json!({ "pesan": pesan })),
        None,
        None,
    )
    .await;
}

/// Jejak kegagalan dengan penjelasan pada `respons`, tanpa menggagalkan pemanggil.
async fn jejak_gagal(event: &AntrianPelayananDiperbarui, status: u8, isi: serde_json::Value, galat: String) {
    jejak::catat(
        None,
        SISTEM,
        "antrean/panggil",
        "POST",
        None,
        Some(serde_json::json!({
            "nomor_register": event.nomor_register,
            "no_rawat": event.no_rawat,
            "kejadian": event.kejadian,
            "status": status,
        })),
        Some(serde_json::json!({ "pesan": galat, "jawaban": isi })),
        Some(0),
        None,
    )
    .await;
}
