//! Test murni aturan domain modul `pelayanan`: makna status, umur, tensi, jenis permintaan, dan
//! rekap keluhan — tanpa aplikasi dan tanpa database.

use app::modules::pelayanan::domain;
use jiff::civil::date;

/// Tombol tindakan tiap tahap mengikuti aturan lama.
#[test]
fn tombol_tindakan_mengikuti_tahap() {
    assert_eq!(domain::tombol_perawat(0, false), "panggil");
    assert_eq!(domain::tombol_perawat(1, false), "soap");
    assert_eq!(domain::tombol_perawat(2, false), "soap");
    assert_eq!(domain::tombol_perawat(2, true), "edit");
    assert_eq!(domain::tombol_perawat(3, true), "Complete");

    assert_eq!(domain::tombol_medik(2, 2, 0), "panggil");
    assert_eq!(domain::tombol_medik(2, 2, 1), "soap");
    assert_eq!(domain::tombol_medik(2, 2, 2), "edit");
    assert_eq!(domain::tombol_medik(2, 2, 3), "half_complete");
    assert_eq!(domain::tombol_medik(2, 2, 4), "Complete");
    assert_eq!(domain::tombol_medik(1, 2, 0), "panggil", "daftar belum hadir");
    assert_eq!(domain::tombol_medik(2, 1, 0), "panggil", "perawat belum selesai");
}

/// Rangkaian tensi disusun bila kolom tensinya kosong tetapi pasangannya terisi.
#[test]
fn tensi_disusun_dari_pasangan() {
    assert_eq!(
        domain::tensi_dari_pasangan(None, Some("120"), Some("80")),
        Some("120/80".to_owned())
    );
    assert_eq!(
        domain::tensi_dari_pasangan(Some("110/70"), Some("120"), Some("80")),
        None
    );
    assert_eq!(domain::tensi_dari_pasangan(None, Some("120"), None), None);
}

/// Umur dalam tahun dan tahun-bulan-hari.
#[test]
fn umur_dihitung_penuh() {
    let lahir = date(1990, 5, 17);
    let sekarang = date(2026, 12, 10);
    assert_eq!(domain::umur_teks(Some(lahir), sekarang), "36 Tahun");
    assert_eq!(domain::umur_lengkap(Some(lahir), sekarang), "36 Tahun 6 Bulan 23 Hari");
    assert_eq!(domain::umur_teks(None, sekarang), "0 Tahun");
}

/// Jenis kelamin dinormalisasi seperti halaman lama.
#[test]
fn kelamin_dinormalisasi() {
    assert_eq!(domain::kelamin_teks("1"), "Laki-laki");
    assert_eq!(domain::kelamin_teks("L"), "Laki-laki");
    assert_eq!(domain::kelamin_teks("2"), "Perempuan");
    assert_eq!(domain::kelamin_teks("Perempuan"), "Perempuan");
    assert_eq!(domain::kelamin_teks("-"), "-");
}

/// Jenis permintaan dikenali dan status tujuannya tepat: 3 untuk penunjang, 4 untuk surat.
#[test]
fn jenis_permintaan_status_tujuan() {
    assert_eq!(
        domain::JenisPermintaan::dari_teks("radiologi").map(|j| j.status_tujuan()),
        Some(domain::STATUS_MEDIK_SETENGAH)
    );
    assert_eq!(
        domain::JenisPermintaan::dari_teks("laboratorium").map(|j| j.status_tujuan()),
        Some(domain::STATUS_MEDIK_SETENGAH)
    );
    assert_eq!(
        domain::JenisPermintaan::dari_teks("surat_sakit").map(|j| j.status_tujuan()),
        Some(domain::STATUS_MEDIK_PENUH)
    );
    assert_eq!(
        domain::JenisPermintaan::dari_teks("skdp").map(|j| j.status_tujuan()),
        Some(domain::STATUS_MEDIK_PENUH)
    );
    assert_eq!(domain::JenisPermintaan::dari_teks("jenis_lain"), None);
}

/// Rekap keluhan dari dokumen `tableData`.
#[test]
fn keluhan_direkap() {
    let dokumen = r#"{"keluhanList":[{"keluhan":"Demam","durasi":"2 hari"},{"keluhan":"Pusing","durasi":""}]}"#;
    assert_eq!(
        domain::rekap_keluhan(Some(dokumen)),
        Some("demam 2 hari, pusing".to_owned())
    );
    assert_eq!(domain::rekap_keluhan(None), None);
    assert_eq!(domain::rekap_keluhan(Some("bukan json")), None);
}

/// Skor audit bundle dihitung server: butir asing diabaikan, tidak aplikabel tidak masuk
/// pembagi, pembulatan mengikuti lama, dan semua tidak aplikabel menjadi 0.
#[test]
fn skor_audit_mengikuti_aturan_server() {
    use std::collections::BTreeSet;

    let item_sah: BTreeSet<i64> = [1, 2, 3].into_iter().collect();
    let jawaban: serde_json::Value = serde_json::json!([
        { "item_id": 1, "ya": true },
        { "item_id": 2, "ya": true },
        { "item_id": 3, "ya": false },
        { "item_id": 99, "ya": false },
    ]);
    let saringan = domain::saring_jawaban_audit(&jawaban, &item_sah);
    assert_eq!(saringan.berlaku.len(), 3, "butir asing tidak masuk jawaban sah");
    assert_eq!(saringan.asing, 1);
    assert_eq!(domain::skor_audit(&saringan), 67, "pembulatan 2/3 seperti lama");

    let tidak_aplikabel: serde_json::Value = serde_json::json!([
        { "item_id": 1, "ya": true, "tidak_aplikabel": true },
        { "item_id": 2, "ya": false },
    ]);
    let saringan = domain::saring_jawaban_audit(&tidak_aplikabel, &item_sah);
    assert_eq!(saringan.terjawab, 1, "tidak aplikabel tidak masuk pembagi");
    assert_eq!(domain::skor_audit(&saringan), 0);

    let kosong: serde_json::Value = serde_json::json!([
        { "item_id": 1, "ya": true, "tidak_aplikabel": true },
    ]);
    let saringan = domain::saring_jawaban_audit(&kosong, &item_sah);
    assert_eq!(domain::skor_audit(&saringan), 0, "semua tidak aplikabel bukan NaN");

    // Nilai yang kurang dibaca false seperti lama, dan larik bukan larik bernilai kosong.
    let saringan = domain::saring_jawaban_audit(&serde_json::json!([{ "item_id": 2 }]), &item_sah);
    assert_eq!(
        saringan.berlaku,
        vec![domain::JawabanAudit {
            item_id: 2,
            ya: false,
            tidak_aplikabel: false
        }]
    );
    assert_eq!(domain::skor_audit(&saringan), 0);
    assert_eq!(
        domain::saring_jawaban_audit(&serde_json::json!("bukan larik"), &item_sah)
            .berlaku
            .len(),
        0
    );
}
