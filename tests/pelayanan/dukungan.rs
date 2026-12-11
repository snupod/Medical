//! Pembantu test modul `pelayanan`: akun berizin, kunjungan contoh, dan isi form pemeriksaan.

use app::modules::akses::User;
use app::modules::pelayanan::Pelayanan;
use base64::Engine;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Akun pegawai berperan tertentu; perannya harus sudah terpasang oleh seeder peran.
pub async fn pengguna_peran(nama_peran: &str, email: &str) -> laravel::Result<User> {
    let id = app::testing::pegawai_dengan_peran(nama_peran, email).await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Pasang seeder fasilitas dan peran lalu buat akun admin: bentuk awal setiap test proses.
pub async fn siapkan(email: &str) -> laravel::Result<User> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;
    pengguna_peran("Admin", email).await
}

/// Param `norawat` base64 seperti yang dikirim halaman lama.
pub fn base64(norawat: &str) -> String {
    base64::engine::general_purpose::STANDARD.encode(norawat.as_bytes())
}

/// Buat satu kunjungan contoh untuk hari ini beserta baris statusnya, kembalikan kunjungannya.
/// Id pasien, poli, dan dokter dipakai apa adanya seperti lama (teks).
pub async fn buat_kunjungan(nomor_register: &str) -> laravel::Result<Pelayanan> {
    buat_kunjungan_poli(nomor_register, "POLI-1", "DOKTER-1").await
}

/// Sama dengan [`buat_kunjungan`] dengan poli dan dokter tertentu.
pub async fn buat_kunjungan_poli(nomor_register: &str, poli_id: &str, dokter_id: &str) -> laravel::Result<Pelayanan> {
    let kunjungan = create!(Pelayanan {
        nomor_rm: "000001".to_owned(),
        pasien_id: "5001".to_owned(),
        nomor_register: nomor_register.to_owned(),
        tanggal_kujungan: laravel::now().date(),
        poli_id: poli_id.to_owned(),
        dokter_id: dokter_id.to_owned(),
        kunjungan: None,
        status: None,
    })
    .await?;

    app::modules::pelayanan::status_kunjungan(nomor_register).await?;
    Ok(kunjungan)
}

/// Status kunjungan `nomor_register` terkini dari database.
pub async fn status(nomor_register: &str) -> laravel::Result<(i32, i32, i32, i32)> {
    use app::modules::pelayanan::StatusKunjungan;

    let baris = StatusKunjungan::query()
        .filter(StatusKunjungan::nomor_register.eq(nomor_register))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("status hilang"))?;
    Ok((
        baris.status_daftar,
        baris.status_perawat,
        baris.status_dokter,
        baris.status_bidan,
    ))
}

/// Isi form SO perawat; semuanya terisi supaya jalur simpan penuh terukur.
pub fn form_so(nomor_register: &str) -> Value {
    json!({
        "no_rawat": nomor_register,
        "nomor_rm": "000001",
        "nama": "Budi Santoso",
        "seks": "L",
        "penjamin": "Umum",
        "tanggal_lahir": "1990-05-17",
        "sistol": "120",
        "distol": "80",
        "tensi": "",
        "suhu": "36.7",
        "nadi": "80",
        "rr": "18",
        "tinggi": "170",
        "berat": "70",
        "spo2": "98",
        "lingkar_perut": "85",
        "nilai_bmi": "24.2",
        "status_bmi": "Normal",
        "eye": "4",
        "verbal": "5",
        "motorik": "6",
        "kesadaran": "Composmentis",
        "summernote": "<p>pasien sadar</p>",
        "table_data": json!({ "keluhanList": [ { "keluhan": "demam", "durasi": "2 hari" } ] }).to_string(),
    })
}

/// Isi form SOAP dokter dengan resep, tindakan, ICD, dan odontogram.
pub fn form_soap(nomor_register: &str, penuh: bool) -> Value {
    let mut isi = json!({
        "no_rawat": nomor_register,
        "nomor_rm": "000001",
        "nama": "Budi Santoso",
        "seks": "L",
        "penjamin": "Umum",
        "tanggal_lahir": "1990-05-17",
        "sistol": "120",
        "distol": "80",
        "suhu": "36.7",
        "nadi": "80",
        "rr": "18",
        "anamnesa": "<p>nyeri kepala</p>",
        "assesmen": "Tension headache",
        "plan": "istirahat",
        "table_data": json!({ "keluhanList": [ { "keluhan": "pusing", "durasi": "3 hari" } ] }).to_string(),
        "icd10_code": ["G44.1"],
        "icd10_name": ["Vascular headache"],
        "icd10_priority": ["1"],
        "icd9_code": ["95.0"],
        "icd9_name": ["Eye examination"],
        "tindakan_kode": ["TND01"],
        "tindakan_nama": ["Konsultasi dokter"],
        "tindakan_kategori": ["Umum"],
        "tindakan_pelaksana": ["dokter"],
        "tindakan_harga": ["50000"],
        "resep_data": json!([
            { "nama_obat": "Paracetamol", "instruksi": "M.f. pulv", "signa": "1x1",
              "jumlah_diberikan": "10", "satuan_gudang": "tablet", "penggunaan": "oral" }
        ]).to_string(),
        "tooth_elements": json!([
            { "toothNumber": "11", "diagnosis": "D", "diagnosisName": "Decay",
              "procedure": "F", "procedureName": "Filling" }
        ]).to_string(),
    });
    if !penuh {
        isi["resep_data"] = json!("[]");
        isi["tindakan_kode"] = json!([]);
        isi["tindakan_nama"] = json!([]);
        isi["tooth_elements"] = json!([]);
    }
    isi
}

/// Dokter contoh untuk visite; kembalikan id-nya.
pub async fn buat_dokter(nama: &str) -> laravel::Result<i64> {
    use app::modules::sdm_payroll::Dokter;

    let tanggal_masuk = "2026-01-01".parse::<jiff::civil::Date>().expect("tanggal masuk");
    Ok(create!(Dokter {
        nama: nama.to_owned(),
        nik: "3515170101900001".to_owned(),
        poli: "POLI-1".to_owned(),
        npwp: "000000000000000".to_owned(),
        tgl_masuk: tanggal_masuk,
        kewarganegaraan: "wni".to_owned(),
        kode: None,
        kode_satu: None,
        status_pegawaian: None,
        sip: None,
        exp_spri: None,
        str: None,
        exp_str: None,
        tempat_lahir: None,
        tanggal_lahir: None,
        alamat: None,
        rt: None,
        rw: None,
        kode_pos: None,
        seks: None,
        agama: None,
        pendidikan: None,
        goldar: None,
        pernikahan: None,
        telepon: None,
        provinsi_kode: None,
        kabupaten_kode: None,
        kecamatan_kode: None,
        desa_kode: None,
        suku: None,
        bahasa: None,
        bangsa: None,
        verifikasi: None,
        user_id: None,
    })
    .await?
    .id)
}

/// Hitungan baris tabel pelayanan milik modul ini.
pub async fn hitung(tabel: &str) -> laravel::Result<i64> {
    Ok(db::table(tabel).count().await? as i64)
}

/// Baris pendaftaran contoh untuk proses domain baru yang berporos `pendaftaran_id`
/// (surat, penilaian, CPPT, triase, operasi, obstetri, rekonsiliasi). Pasiennya dibuat lewat
/// rute registrasi seperti pola modul rawat inap.
#[allow(clippy::too_many_lines)]
pub async fn buat_pendaftaran(
    app: &Application,
    pengguna: &User,
    nomor_register: &str,
) -> laravel::Result<app::modules::pendaftaran::Pendaftaran> {
    use app::modules::master::Kelamin;
    use app::modules::pasien::Pasien;
    use app::modules::pendaftaran::Pendaftaran;

    let kelamin = create!(Kelamin {
        nama: "Laki-Laki".to_owned()
    })
    .await?;
    let nama = format!("Pasien {nomor_register}");
    let nik = format!("nik-{nomor_register}");
    app.post("/pasien/store")
        .acting_as(pengguna)
        .form(json!({
            "nama": nama,
            "nik": nik,
            "tgl_lahir": "1990-05-17",
            "kelamin": kelamin.id.to_string(),
        }))
        .await
        .assert_redirect();
    let pasien = Pasien::query()
        .filter(Pasien::nama.eq(nama))
        .first()
        .await?
        .expect("pasien contoh");

    let poli = create!(app::modules::master::Poli {
        nama: format!("Poli {nomor_register}"),
        kode: format!("PL{nomor_register}"),
        jenis: "Umum".to_owned(),
    })
    .await?;

    create!(Pendaftaran {
        tanggal_kujungan: format!("{} 08:00:00", laravel::now().date()),
        nomor_rm: pasien.no_rm.clone(),
        pasien_id: Some(pasien.id),
        nomor_register: nomor_register.to_owned(),
        poli_id: Some(poli.id),
        dokter_id: None,
        Penjamin: None,
        antrian: Some("A-1".to_owned()),
        no_urut: None,
        alasan_batal: None,
        status: Some("1".to_owned()),
        biaya_registrasi: None,
        jenis_kunjungan: None,
        perawatan: None,
        tanggal_pulang: None,
        final_hasil_oleh: None,
        final_hasil_tanggal: None,
    })
    .await
}
