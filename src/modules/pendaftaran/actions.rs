//! Aksi modul `pendaftaran`: menyimpan kunjungan dengan nomor antrian terkunci, membaca papan
//! kunjungan harian, menandai hadir, mengubah dokter, membatalkan kunjungan, dan data induk
//! dropdown halaman pendaftaran. Izin diperiksa di rute; aturan bisnis di sini dan di
//! [`super::domain`].

use std::collections::BTreeMap;
use std::time::Duration;

use jiff::{ToSpan, civil::Date};
use laravel::db;
use laravel::model::create;
use serde::Serialize;
use serde_json::{Value, json};

use crate::adaptor::galat::dari_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::kontrak::{KunciAtomik, dengan_kunci};
use crate::modules::akses::User;
use crate::modules::master::{Kelamin, Penjamin, Poli};
use crate::modules::pasien::Pasien;
use crate::modules::sdm_payroll::{Dokter, DokterJadwal};

use super::domain;
use super::events::{PendaftaranDibatalkan, PendaftaranHadir, PendaftaranTercatat};
use super::kontrak::{PenyediaStatusKunjungan, StatusKunjungan};
use super::models::Loket;
use super::models::Pendaftaran;
use super::realtime;

/// Kunci pemberian nomor antrian: hitung dan tulis tidak boleh berlomba antar proses.
const KUNCI_NOMOR: &str = "pendaftaran.antrian";

/// Masukan penyimpanan kunjungan dari halaman pendaftaran, sesuai validasi `store` aplikasi lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanSimpan {
    #[validate(required, exists(Pasien::id))]
    pub pasien_id: i64,
    #[validate(required, exists(Poli::id))]
    pub poli_id: i64,
    #[validate(required, exists(Dokter::id))]
    pub dokter_id: i64,
    #[validate(required, exists(Penjamin::id))]
    pub penjamin_id: i64,
    /// `sakit` atau `sehat`.
    #[validate(max_length(50))]
    pub jenis_kunjungan: Option<String>,
    /// Jenis perawatan, termasuk nilai lama seperti `Rawat Jalan`.
    #[validate(max_length(50))]
    pub perawatan: Option<String>,
    #[validate(required)]
    pub tanggal: Date,
    #[validate(required, max_length(8))]
    pub jam: String,
    /// Identitas pasien yang ditampilkan; tidak ditulis ke database.
    #[validate(max_length(255))]
    pub pasien_info_nama: Option<String>,
    #[validate(max_length(255))]
    pub pasien_info_no_rm: Option<String>,
}

/// Hasil penyimpanan kunjungan yang dipakai respons halaman lama.
#[derive(Debug)]
pub struct KunjunganBaru {
    pub nomor_register: String,
    pub antrian: String,
    pub tujuan: String,
}

/// Simpan kunjungan baru: nomor register, nomor antrian terkunci per poli dan tanggal, baris
/// pendaftaran, lalu event `PendaftaranTercatat` untuk modul lain. Keadaan galatnya dipakai
/// handler untuk membentuk respons JSON, bukan galat framework.
pub async fn simpan(input: MasukanSimpan) -> Result<KunjunganBaru, Galat> {
    let pasien = Pasien::find_or_fail(input.pasien_id)
        .await
        .map_err(dari_galat_framework)?;
    let penjamin = Penjamin::find_or_fail(input.penjamin_id)
        .await
        .map_err(dari_galat_framework)?;
    let perawatan = domain::perawatan_dari_nilai(input.perawatan.as_deref());

    // Pasien BPJS tidak boleh mendaftar ganda pada poli yang sama di hari yang sama.
    if penjamin.nama.to_uppercase().contains("BPJS") {
        let hari = input.tanggal.to_string();
        sudah_terdaftar(&input.pasien_id, &input.poli_id, &hari).await?;
    }

    let kelamin = nama_kelamin(pasien.kelamin_id).await?;
    let data = DataBaru {
        pasien_id: pasien.id,
        nomor_rm: pasien.no_rm.clone(),
        poli_id: input.poli_id,
        dokter_id: input.dokter_id,
        penjamin_id: penjamin.id,
        jenis_kunjungan: input.jenis_kunjungan.clone(),
        perawatan,
        tanggal: input.tanggal,
        jam: input.jam.clone(),
        kelamin,
    };

    let dibuat = simpan_terkunci(data).await?;
    cache_umumkan(&dibuat.antrian).await;

    let tercatat = PendaftaranTercatat {
        pendaftaran_id: dibuat.pendaftaran_id,
        pasien_id: dibuat.pasien_id,
        nomor_register: dibuat.nomor_register.clone(),
        tanggal: dibuat.tanggal_kujungan.clone(),
    };
    if let Err(galat) = tercatat.dispatch().await {
        laravel::report(galat);
    }

    realtime::kabarkan(&dibuat.tanggal_kujungan, "tercatat");

    Ok(KunjunganBaru {
        nomor_register: dibuat.nomor_register,
        antrian: dibuat.antrian,
        tujuan: domain::tujuan_setelah_daftar(dibuat.perawatan.as_deref()),
    })
}

/// Pasien penjamin BPJS sudah terdaftar pada poli dan hari yang sama ditolak, pesannya sama
/// dengan aplikasi lama.
async fn sudah_terdaftar(pasien: &i64, poli: &i64, hari: &str) -> Result<(), Galat> {
    let jumlah: Option<i64> = db::query!(
        "SELECT COUNT(*) FROM pendaftarans
         WHERE pasien_id = {pasien}
           AND DATE(tanggal_kujungan) = {hari}
           AND poli_id = {poli}"
    )
    .scalar()
    .await
    .map_err(dari_galat_framework)?;

    if jumlah.unwrap_or(0) > 0 {
        return Err(Galat::baru(
            JenisGalat::AturanBisnis,
            "Pasien BPJS sudah terdaftar di poli ini pada hari yang sama. Tidak dapat mendaftar lagi.",
        ));
    }

    Ok(())
}

/// Isi kunjungan yang belum tersimpan.
#[derive(Clone, Debug)]
struct DataBaru {
    pasien_id: i64,
    nomor_rm: String,
    poli_id: i64,
    dokter_id: i64,
    penjamin_id: i64,
    jenis_kunjungan: Option<String>,
    perawatan: Option<String>,
    tanggal: Date,
    jam: String,
    kelamin: String,
}

/// Satu kunjungan yang sudah tersimpan.
#[derive(Debug)]
struct Tercatat {
    pendaftaran_id: i64,
    pasien_id: i64,
    nomor_register: String,
    antrian: String,
    /// Teks `YYYY-MM-DD HH:MM:SS`.
    tanggal_kujungan: String,
    perawatan: Option<String>,
}

/// Catat kunjungan di dalam kunci poli dan tanggalnya; bila kunci sibuk, lanjut tanpa kunci
/// seperti aplikasi lama — risiko duplikat lebih kecil daripada kehilangan akses pendaftaran.
async fn simpan_terkunci(data: DataBaru) -> Result<Tercatat, Galat> {
    let kunci = laravel::resolve::<dyn KunciAtomik>()
        .await
        .map_err(dari_galat_framework)?;
    let nama_kunci = format!("{KUNCI_NOMOR}:{}:{}", data.poli_id, data.tanggal);
    let salinan = data.clone();

    match dengan_kunci(
        &*kunci,
        &nama_kunci,
        Duration::from_secs(10),
        Duration::from_secs(5),
        async move { catat(salinan).await },
    )
    .await
    {
        Ok(nilai) => Ok(nilai),
        Err(galat) if galat.jenis == JenisGalat::KunciSibuk => catat(data).await,
        Err(galat) => Err(galat),
    }
}

/// Hitung nomor register dan nomor antrian lalu buat barisnya.
async fn catat(data: DataBaru) -> Result<Tercatat, Galat> {
    let tanggal_kujungan = format!("{} {}:00", data.tanggal, jam_hadir(&data.jam));

    let urutan = hitung_urutan_jam(&data.tanggal, &data.kelamin, &data.jam).await?;
    let nomor_register = nomor_register_unik(&data.tanggal, &data.kelamin, &data.jam, urutan).await?;

    let antrian = nomor_antrian(data.poli_id, &data.tanggal.to_string()).await?;

    let baris = create!(Pendaftaran {
        tanggal_kujungan: tanggal_kujungan.clone(),
        nomor_rm: data.nomor_rm.clone(),
        pasien_id: Some(data.pasien_id),
        nomor_register: nomor_register.clone(),
        poli_id: Some(data.poli_id),
        dokter_id: Some(data.dokter_id),
        Penjamin: data.penjamin_id,
        antrian: Some(antrian.clone()),
        no_urut: None,
        alasan_batal: None,
        status: Some("1".to_owned()),
        biaya_registrasi: None,
        jenis_kunjungan: data.jenis_kunjungan.clone(),
        perawatan: data.perawatan.clone(),
        tanggal_pulang: None,
        final_hasil_oleh: None,
        final_hasil_tanggal: None,
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(Tercatat {
        pendaftaran_id: baris.id,
        pasien_id: data.pasien_id,
        nomor_register,
        antrian,
        tanggal_kujungan,
        perawatan: data.perawatan,
    })
}

/// Dua digit jam hadir dari teks jam apa pun (`"08:30"` dan `"830"` menjadi `08`).
pub(super) fn jam_hadir(jam: &str) -> String {
    let digit: String = jam.chars().filter(|c| c.is_ascii_digit()).collect();
    if digit.len() >= 2 {
        digit[..2].to_owned()
    } else {
        format!("{digit:0>2}")
    }
}

/// Kode kelamin pasien untuk nomor register; satu kueri kecil.
async fn nama_kelamin(kelamin_id: Option<i64>) -> Result<String, Galat> {
    let Some(id) = kelamin_id else {
        return Ok("00".to_owned());
    };

    Ok(match Kelamin::find(id).await.map_err(dari_galat_framework)? {
        Some(kelamin) => domain::kode_kelamin(Some(&kelamin.nama)),
        None => "00".to_owned(),
    })
}

/// Banyaknya kunjungan pada jam yang sama di hari itu, dasar urutan nomor register.
async fn hitung_urutan_jam(tanggal: &Date, kelamin: &str, jam: &str) -> Result<usize, Galat> {
    let hari = tanggal.to_string();
    let pola = format!("%-{kelamin}-{}%", jam_hadir(jam));

    let jumlah: Option<i64> = db::query!(
        "SELECT COUNT(*) FROM pendaftarans
         WHERE DATE(tanggal_kujungan) = {hari}
           AND nomor_register LIKE {pola}"
    )
    .scalar()
    .await
    .map_err(dari_galat_framework)?;

    Ok(jumlah.unwrap_or(0) as usize)
}

/// Nomor register yang belum dipakai: urutan berikutnya, naik satu per percobaan, dan akhirnya
/// tiga digit dari waktu sekarang supaya tetap unik.
async fn nomor_register_unik(tanggal: &Date, kelamin: &str, jam: &str, mut urutan: usize) -> Result<String, Galat> {
    for _ in 0..100 {
        let nomor = domain::nomor_register(&tanggal.to_string(), jam, kelamin, urutan);
        let dipakai = Pendaftaran::query()
            .filter(Pendaftaran::nomor_register.eq(nomor.clone()))
            .first()
            .await
            .map_err(dari_galat_framework)?;
        if dipakai.is_none() {
            return Ok(nomor);
        }
        urutan += 1;
    }

    // Fallback seperti aplikasi lama: tiga digit unik dari waktu sekarang.
    let acak = (laravel::now().timestamp().subsec_nanosecond() / 1_000_000) % 1000;
    let basis = domain::nomor_register(&tanggal.to_string(), jam, kelamin, 0);

    Ok(format!("{acak:03}{}", &basis[3..]))
}

/// Nomor antrian kunjungan baru: prefix nama loket polinya, atau nomor polos tanpa loket.
/// Kedua jalur (lokal dan MJKN) memakai aturan yang sama.
pub(super) async fn nomor_antrian(poli: i64, hari: &str) -> Result<String, Galat> {
    let loket: Option<Loket> = Loket::query()
        .filter(Loket::poli_id.eq(poli))
        .order_by(Loket::id)
        .first()
        .await
        .map_err(dari_galat_framework)?;

    let Some(loket) = loket else {
        let terakhir: Option<Option<String>> = db::query!(
            "SELECT antrian FROM pendaftarans
             WHERE poli_id = {poli}
               AND DATE(tanggal_kujungan) = {hari}
               AND antrian REGEXP '^[0-9]+$'
             ORDER BY CAST(antrian AS UNSIGNED) DESC
             LIMIT 1"
        )
        .scalar()
        .await
        .map_err(dari_galat_framework)?;

        return Ok(domain::nomor_bare(
            terakhir.flatten().and_then(|a| a.parse::<i64>().ok()).unwrap_or(0),
        ));
    };

    let prefix = loket.nama.trim().to_uppercase();
    let pola = domain::pola_antrian(&prefix);
    let jumlah: Option<i64> = db::query!(
        "SELECT COUNT(*) FROM pendaftarans
         WHERE DATE(tanggal_kujungan) = {hari}
           AND antrian REGEXP {pola}"
    )
    .scalar()
    .await
    .map_err(dari_galat_framework)?;

    Ok(format!("{prefix}-{}", jumlah.unwrap_or(0) + 1))
}

/// Umumkan nomor antrean baru ke layar monitor: dua penanda cache seperti aplikasi lama.
async fn cache_umumkan(antrian: &str) {
    use laravel::cache;

    let _ = cache::put("force_announce_antrian", antrian.to_owned(), 10.seconds()).await;
    let _ = cache::put("monitor_last_update", laravel::now().timestamp(), 1.seconds()).await;
}

/// Saringan papan kunjungan harian: `?tanggal=YYYY-MM-DD`, bawaan hari ini.
#[laravel::query]
#[derive(Serialize)]
pub struct SaringanPapan {
    pub tanggal: Option<String>,
}

/// Satu baris papan kunjungan; kunci JSON-nya sama dengan `toArray()` aplikasi lama.
#[derive(Serialize)]
pub struct BarisPapan {
    pub id: i64,
    pub nomor_rm: String,
    pub pasien_id: Option<i64>,
    pub nomor_register: String,
    pub tanggal_kujungan: String,
    pub poli_id: Option<i64>,
    pub dokter_id: Option<i64>,
    #[serde(rename = "Penjamin")]
    pub penjamin_id: Option<i64>,
    pub antrian: Option<String>,
    pub no_urut: Option<String>,
    pub alasan_batal: Option<String>,
    pub biaya_registrasi: Option<f64>,
    pub jenis_kunjungan: Option<String>,
    pub perawatan: Option<String>,
    pub final_hasil: bool,
    pub tanggal_pulang: Option<String>,
    pub final_hasil_tanggal: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub pasien: Option<Value>,
    pub poli: Option<Value>,
    pub dokter: Option<Value>,
    pub penjamin: Option<Value>,
    /// Objek tahapan; papan lama menimpa kolom `status` dengan objek ini.
    pub status: Value,
}

/// Papan kunjungan harian: daftar kunjungan beserta tahapannya, rekap per dokter, dan
/// statistiknya.
pub async fn papan(saringan: &SaringanPapan) -> laravel::Result<Value> {
    // Saringan tanggal yang tidak sah membalik ke hari ini.
    let hari = saringan
        .tanggal
        .as_deref()
        .and_then(|t| jiff::civil::Date::strptime("%Y-%m-%d", t.trim()).ok())
        .map(|tanggal| tanggal.to_string())
        .unwrap_or_else(hari_ini);

    let ids: Vec<i64> = db::query!("SELECT id FROM pendaftarans WHERE DATE(tanggal_kujungan) = {hari}")
        .select_as()
        .await?;
    let mut kunjungan = Pendaftaran::query()
        .with((
            Pendaftaran::pasien,
            Pendaftaran::poli,
            Pendaftaran::dokter,
            Pendaftaran::penjamin,
        ))
        .filter(Pendaftaran::id.is_in(&ids))
        .order_by(Pendaftaran::created_at.desc())
        .order_by(Pendaftaran::id.desc())
        .get()
        .await?;

    let nomor: Vec<String> = kunjungan.iter().map(|p| p.nomor_register.clone()).collect();
    let tahapan = muat_tahapan(&nomor).await?;

    // Kunjungan yang dibatalkan (status daftar 0) tidak tampil di papan.
    kunjungan.retain(|p| {
        let status = tahapan.get(&p.nomor_register).cloned().unwrap_or_default();
        (1..=3).contains(&status.status_daftar)
    });

    let nama_pengguna = nama_pengguna_dokter(&kunjungan).await?;

    let mut daftar: Vec<BarisPapan> = kunjungan
        .iter()
        .map(|p| {
            BarisPapan::dari(
                p,
                &tahapan.get(&p.nomor_register).cloned().unwrap_or_default(),
                &nama_pengguna,
            )
        })
        .collect();
    urutkan_papan(&mut daftar);

    let rekap = rekap_dokter(&daftar, &tahapan);

    Ok(json!({
        "success": true,
        "data": {
            "pendaftaran": daftar,
            "rekap_dokter": rekap,
            "statistics": statistik_papan(&daftar, &rekap),
        },
    }))
}

/// Tanggal hari ini menurut jam sistem.
fn hari_ini() -> String {
    crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang())
        .expect("zona Jakarta")
        .to_string()
}

/// Keadaan tahap kunjungan menurut nomor register; yang tidak dikenal dianggap baru mendaftar.
async fn muat_tahapan(nomor: &[String]) -> laravel::Result<BTreeMap<String, StatusKunjungan>> {
    match laravel::resolve::<dyn PenyediaStatusKunjungan>().await {
        Ok(penyedia) => Ok(penyedia.muat(nomor).await?),
        // Tanpa penyedia (modul pelayanan belum terpasang), kunjungan dianggap terdaftar.
        Err(_) => Ok(nomor
            .iter()
            .cloned()
            .map(|n| {
                (
                    n,
                    StatusKunjungan {
                        status_daftar: 1,
                        ..StatusKunjungan::default()
                    },
                )
            })
            .collect()),
    }
}

/// Nama akun pengguna tiap dokter pada papan; satu kueri.
async fn nama_pengguna_dokter(baris: &[Pendaftaran]) -> laravel::Result<BTreeMap<i64, String>> {
    let mut ids: Vec<i64> = baris
        .iter()
        .filter_map(|p| p.dokter.try_loaded().and_then(Option::as_ref).and_then(|d| d.user_id))
        .collect();
    ids.sort_unstable();
    ids.dedup();

    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }

    Ok(User::query()
        .filter(User::id.is_in(&ids))
        .get()
        .await?
        .into_iter()
        .map(|u| (u.id, u.name))
        .collect())
}

impl BarisPapan {
    fn dari(p: &Pendaftaran, tahap: &StatusKunjungan, pengguna: &BTreeMap<i64, String>) -> Self {
        Self {
            status: status_papan(p, tahap),
            pasien: pasien_papan(p),
            poli: poli_papan(p),
            dokter: dokter_papan(p, pengguna),
            penjamin: penjamin_papan(p),
            id: p.id,
            nomor_rm: p.nomor_rm.clone(),
            pasien_id: p.pasien_id,
            nomor_register: p.nomor_register.clone(),
            tanggal_kujungan: p.tanggal_kujungan.clone(),
            poli_id: p.poli_id,
            dokter_id: p.dokter_id,
            penjamin_id: p.Penjamin,
            antrian: p.antrian.clone(),
            no_urut: p.no_urut.clone(),
            alasan_batal: p.alasan_batal.clone(),
            biaya_registrasi: p.biaya_registrasi.as_ref().and_then(|v| v.to_f64()),
            jenis_kunjungan: p.jenis_kunjungan.clone(),
            perawatan: p.perawatan.clone(),
            final_hasil: p.final_hasil,
            tanggal_pulang: p.tanggal_pulang.map(|t| t.to_string()),
            final_hasil_tanggal: p.final_hasil_tanggal.map(|t| t.to_string()),
            created_at: p.created_at.map(|t| t.to_string()),
            updated_at: p.updated_at.map(|t| t.to_string()),
        }
    }
}

/// Objek `status` satu baris papan.
fn status_papan(p: &Pendaftaran, tahap: &StatusKunjungan) -> Value {
    json!({
        "id": p.id,
        "status_pendaftaran": tahap.status_daftar,
        "status_panggil": prioritas_panggil(tahap),
        "Status_aplikasi": p.status.clone().and_then(|s| s.parse::<i64>().ok()).unwrap_or(1),
        "status_bidan": if tahap.status_bidan == 0 { None } else { Some(tahap.status_bidan) },
        "status_perawat": tahap.status_perawat,
        "status_dokter": tahap.status_dokter,
        "sudah_periksa_perawat": tahap.status_daftar == 1 || tahap.status_daftar == 3,
    })
}

/// Relasi pasien satu baris papan, bila termuat.
fn pasien_papan(p: &Pendaftaran) -> Option<Value> {
    p.pasien
        .try_loaded()
        .and_then(Option::as_ref)
        .and_then(|pasien| serde_json::to_value(pasien).ok())
}

/// Relasi poli satu baris papan, bila termuat.
fn poli_papan(p: &Pendaftaran) -> Option<Value> {
    p.poli.try_loaded().and_then(Option::as_ref).and_then(|poli| {
        serde_json::to_value(json!({
            "id": poli.id,
            "nama": poli.nama,
            "kode": poli.kode,
            "jenis": poli.jenis,
        }))
        .ok()
    })
}

/// Relasi dokter satu baris papan beserta akun penggunanya, bila termuat.
fn dokter_papan(p: &Pendaftaran, pengguna: &BTreeMap<i64, String>) -> Option<Value> {
    p.dokter.try_loaded().and_then(Option::as_ref).and_then(|dokter| {
        serde_json::to_value(json!({
            "id": dokter.id,
            "nama": dokter.nama,
            "namauser": dokter
                .user_id
                .and_then(|u| pengguna.get(&u))
                .map(|nama| json!({ "id": dokter.user_id, "name": nama })),
        }))
        .ok()
    })
}

/// Relasi penjamin satu baris papan, bila termuat.
fn penjamin_papan(p: &Pendaftaran) -> Option<Value> {
    p.penjamin
        .try_loaded()
        .and_then(Option::as_ref)
        .and_then(|penjamin| serde_json::to_value(json!({ "id": penjamin.id, "nama": penjamin.nama })).ok())
}

/// `status_panggil` pada papan: 0 menunggu, 2 periksa, 3 selesai, dari tahap perawatnya.
fn prioritas_panggil(tahap: &StatusKunjungan) -> i64 {
    match tahap.status_perawat {
        0 => 0,
        1 => 2,
        _ => 3,
    }
}

/// Urutkan papan: menunggu dahulu, lalu hadir, lalu yang sudah diperiksa perawat; dalam satu
/// kelas, nomor antrian menyelang-seling antar prefix (`A-1`, `B-1`, `A-2`, `B-2`).
fn urutkan_papan(daftar: &mut [BarisPapan]) {
    daftar.sort_by(|a, b| {
        let tahap_a = a.status["status_pendaftaran"].as_i64().unwrap_or(1);
        let panggil_a = a.status["status_panggil"].as_i64().unwrap_or(0);
        let tahap_b = b.status["status_pendaftaran"].as_i64().unwrap_or(1);
        let panggil_b = b.status["status_panggil"].as_i64().unwrap_or(0);

        let prio_a = domain::prioritas_papan(tahap_a, panggil_a);
        let prio_b = domain::prioritas_papan(tahap_b, panggil_b);

        prio_a.cmp(&prio_b).then_with(|| {
            let (nomor_a, posisi_a) = domain::komponen_antrian(a.antrian.as_deref().unwrap_or_default());
            let (nomor_b, posisi_b) = domain::komponen_antrian(b.antrian.as_deref().unwrap_or_default());
            let selang_a = (nomor_a.unwrap_or(1) - 1) * 26 + posisi_a;
            let selang_b = (nomor_b.unwrap_or(1) - 1) * 26 + posisi_b;

            selang_a.cmp(&selang_b)
        })
    });
}

/// Rekap per dokter pada papan: banyaknya pendaftaran, menunggu perawat, sedang diperiksa,
/// dilayani, nomor antrian yang berada di ruang dokter, dan keadaannya.
fn rekap_dokter(daftar: &[BarisPapan], tahapan: &BTreeMap<String, StatusKunjungan>) -> Vec<Value> {
    let mut per_dokter: BTreeMap<i64, Vec<&BarisPapan>> = BTreeMap::new();
    for baris in daftar {
        let id = baris.dokter.as_ref().and_then(|d| d["id"].as_i64()).unwrap_or(0);
        per_dokter.entry(id).or_default().push(baris);
    }

    per_dokter
        .into_values()
        .map(|kelompok| {
            let terdaftar = kelompok
                .iter()
                .filter(|b| b.status["status_pendaftaran"].as_i64() == Some(1))
                .count();
            let menunggu = kelompok
                .iter()
                .filter(|b| menunggu_dokter(&tahapan[&b.nomor_register], b))
                .count();
            let diperiksa = kelompok
                .iter()
                .filter(|b| sedang_diperiksa(&tahapan[&b.nomor_register], b))
                .count();
            let dilayani = kelompok
                .iter()
                .filter(|b| sudah_dilayani(&tahapan[&b.nomor_register], b))
                .count();
            let nomor = kelompok
                .iter()
                .filter(|b| sedang_diperiksa(&tahapan[&b.nomor_register], b))
                .filter_map(|b| b.antrian.clone())
                .next()
                .unwrap_or_else(|| "-".to_owned());

            let status_periksa = if diperiksa > 0 {
                "sedang memeriksa"
            } else if menunggu > 0 || terdaftar > 0 {
                "menunggu"
            } else {
                "kosong"
            };

            let terakhir = kelompok[0];
            json!({
                "dokter": terakhir.dokter,
                "poli": terakhir.poli,
                "pendaftaran": terdaftar,
                "menunggu_perawat": menunggu,
                "sedang_diperiksa": diperiksa,
                "dilayani": dilayani,
                "no_antrian": nomor,
                "status_periksa": status_periksa,
            })
        })
        .collect()
}

/// Poli KIA (kode `K`) memakai tahap bidan, yang lain dokter.
fn pakai_bidan(baris: &BarisPapan) -> bool {
    baris
        .poli
        .as_ref()
        .and_then(|p| p["kode"].as_str())
        .map(str::to_uppercase)
        .map(|kode| kode == "K")
        .unwrap_or(false)
}

fn menunggu_dokter(tahap: &StatusKunjungan, baris: &BarisPapan) -> bool {
    if !(2..=3).contains(&tahap.status_daftar) || tahap.status_perawat > 2 {
        return false;
    }
    if pakai_bidan(baris) {
        tahap.status_bidan == 0
    } else {
        tahap.status_dokter == 0
    }
}

fn sedang_diperiksa(tahap: &StatusKunjungan, baris: &BarisPapan) -> bool {
    if pakai_bidan(baris) {
        (1..=2).contains(&tahap.status_bidan)
    } else {
        (1..=2).contains(&tahap.status_dokter)
    }
}

fn sudah_dilayani(tahap: &StatusKunjungan, baris: &BarisPapan) -> bool {
    if pakai_bidan(baris) {
        (3..=4).contains(&tahap.status_bidan)
    } else {
        (3..=4).contains(&tahap.status_dokter)
    }
}

/// Statistik papan: total terdaftar, banyaknya dokter, total pasien hadir, dan yang selesai.
fn statistik_papan(daftar: &[BarisPapan], rekap: &[Value]) -> Value {
    let total_terdaftar = daftar.len();
    let jumlah_dokter = rekap.len();
    let total_pasien = daftar
        .iter()
        .filter(|b| matches!(b.status["status_pendaftaran"].as_i64(), Some(2) | Some(3)))
        .count();
    let pasien_selesai: usize = rekap.iter().map(|r| r["dilayani"].as_u64().unwrap_or(0) as usize).sum();

    json!({
        "total_terdaftar": total_terdaftar,
        "jumlah_dokter": jumlah_dokter,
        "total_pasien": total_pasien,
        "pasien_selesai": pasien_selesai,
    })
}

/// Tandai kunjungan hadir: event untuk modul `pelayanan` yang mencatat tahapannya; kunjungan
/// yang tidak dikenal menjawab 404 seperti lama.
pub async fn hadir(pendaftaran_id: i64) -> Result<(), Galat> {
    let Some(baris) = Pendaftaran::find(pendaftaran_id).await.map_err(dari_galat_framework)? else {
        return Err(Galat::baru(JenisGalat::TidakAda, "Pendaftaran tidak ditemukan."));
    };

    let hadir = PendaftaranHadir {
        pendaftaran_id: baris.id,
        nomor_register: baris.nomor_register.clone(),
        tanggal: baris.tanggal_kujungan.clone(),
    };
    if let Err(galat) = hadir.dispatch().await {
        laravel::report(galat);
    }

    realtime::kabarkan(&baris.tanggal_kujungan, "hadir");

    Ok(())
}

/// Ganti dokter pada kunjungan.
pub async fn ubah_dokter(pendaftaran_id: i64, dokter_id: i64) -> Result<(), Galat> {
    Dokter::find_or_fail(dokter_id).await.map_err(dari_galat_framework)?;
    let mut baris = Pendaftaran::find_or_fail(pendaftaran_id)
        .await
        .map_err(dari_galat_framework)?;
    let tanggal = baris.tanggal_kujungan.clone();
    baris
        .update()
        .dokter_id(Some(dokter_id))
        .await
        .map_err(dari_galat_framework)?;

    realtime::kabarkan(&tanggal, "dokter");

    Ok(())
}

/// Batalkan kunjungan: barisnya dihapus, event `PendaftaranDibatalkan` menyuruh modul lain
/// menghapus tahapannya. Kunjungan yang tidak dikenal menjawab pesan lama, bukan 404.
pub async fn batal(pendaftaran_id: i64) -> Result<Option<Galat>, Galat> {
    let Some(baris) = Pendaftaran::find(pendaftaran_id).await.map_err(dari_galat_framework)? else {
        return Ok(Some(Galat::baru(JenisGalat::TidakAda, "Data pasien Tidak ditemukan.")));
    };

    let nomor_register = baris.nomor_register.clone();
    let tanggal = baris.tanggal_kujungan.clone();
    baris.delete().await.map_err(dari_galat_framework)?;

    let batal = PendaftaranDibatalkan { nomor_register };
    if let Err(galat) = batal.dispatch().await {
        laravel::report(galat);
    }

    realtime::kabarkan(&tanggal, "batal");

    Ok(None)
}

// ---- Data induk dropdown halaman pendaftaran ----

/// Isi baris pasien untuk dropdown pendaftaran; bentuknya sama dengan halaman lama.
fn baris_pasien(p: &Pasien) -> Value {
    json!({
        "id": p.id,
        "nama": p.nama,
        "no_rm": p.no_rm,
        "nik": p.nik,
        "no_bpjs": p.no_bpjs,
        "kodeprovide": p.kodeprovide,
        "verifikasi": p.verifikasi,
        "tanggal_lahir": p.tanggal_lahir.map(|t| t.to_string()),
        "telepon": p.telepon,
        "alamat": p.alamat,
        "pst_prol": p.pst_prol,
        "pst_prb": p.pst_prb,
        "gen_const": p.gen_const,
    })
}

/// Daftar pasien untuk dropdown pendaftaran: terpaginasi, disaring nama, nomor RM, NIK, dan
/// nomor BPJS.
pub async fn daftar_pasien(search: Option<String>, per_page: Option<u64>) -> laravel::Result<Value> {
    let halaman = saring_pasien(search).paginate(per_page.unwrap_or(50).max(1)).await?;

    Ok(json!({
        "success": true,
        "data": halaman.items().iter().map(baris_pasien).collect::<Vec<Value>>(),
        "pagination": {
            "current_page": halaman.current_page(),
            "last_page": halaman.last_page(),
            "per_page": halaman.per_page(),
            "total": halaman.total(),
        },
    }))
}

/// Cari pasien untuk dropdown: batas bawaan 20 baris.
pub async fn cari_pasien(search: Option<String>, limit: Option<i64>) -> laravel::Result<Value> {
    let pasien: Vec<Value> = saring_pasien(search)
        .limit(u64::try_from(limit.unwrap_or(20)).unwrap_or(20).max(1))
        .get()
        .await?
        .iter()
        .map(baris_pasien)
        .collect();

    Ok(json!({ "success": true, "data": pasien }))
}

/// Kueri pasien yang disaring kata kunci: nama, nomor RM, NIK, atau nomor BPJS.
fn saring_pasien(search: Option<String>) -> laravel::db::Builder<Pasien> {
    let kata = search.unwrap_or_default().trim().to_owned();
    let mut kueri = Pasien::query().order_by(Pasien::nama).order_by(Pasien::id);

    if !kata.is_empty() {
        let pola = format!("%{kata}%");
        kueri = kueri.filter(db::any([
            Pasien::nama.like(pola.clone()),
            Pasien::no_rm.like(pola.clone()),
            Pasien::nik.like(pola.clone()),
            Pasien::no_bpjs.like(pola),
        ]));
    }

    kueri
}

/// Poli yang sudah punya loket, dengan nama loketnya (`kode_loket`) seperti halaman lama.
pub async fn daftar_poli() -> laravel::Result<Value> {
    let poli = Poli::query().order_by(Poli::id).get().await?;
    let loket: Vec<Loket> = Loket::query().get().await?;
    let nama_loket: BTreeMap<i64, &str> = loket
        .iter()
        .filter_map(|l| l.poli_id.map(|p| (p, l.nama.as_str())))
        .collect();

    let data: Vec<Value> = poli
        .iter()
        .filter(|p| nama_loket.contains_key(&p.id))
        .map(|p| {
            json!({
                "id": p.id,
                "nama": p.nama,
                "kode": p.kode,
                "kode_loket": nama_loket.get(&p.id).copied(),
            })
        })
        .collect();

    Ok(json!({ "success": true, "data": data }))
}

/// Daftar penjamin untuk dropdown.
pub async fn daftar_penjamin() -> laravel::Result<Value> {
    let penjamin: Vec<Value> = Penjamin::query()
        .order_by(Penjamin::nama)
        .get()
        .await?
        .into_iter()
        .map(|p| json!({ "id": p.id, "nama": p.nama }))
        .collect();

    Ok(json!({ "success": true, "data": penjamin }))
}

/// Dokter yang praktik pada poli, hari, dan jam tertentu — dari jadwal yang aktif.
pub async fn dokter_pada_poli(poli_id: i64, hari: String, jam: String) -> laravel::Result<Value> {
    let (jadwal, id) = jadwal_dan_id_dokter(poli_id, &hari, &jam).await?;
    let pengguna = pengguna_dokter_poli(&id).await?;

    let nama_poli = Poli::find(poli_id).await?.map(|p| p.nama);
    let data: Vec<Value> = Dokter::query()
        .filter(Dokter::id.is_in(&id))
        .order_by(Dokter::id)
        .get()
        .await?
        .iter()
        .map(|d| {
            let milik = jadwal.iter().find(|j| j.dokter_id == d.id);
            json!({
                "id": d.id,
                "nama": d.nama,
                "namauser": d.user_id.and_then(|u| pengguna.get(&u)).map(|nama| json!({ "id": d.user_id, "name": nama })),
                "poli": nama_poli,
                "hari": hari,
                "jam_mulai": milik.and_then(|j| j.jam_mulai.map(|t| t.to_string())),
                "jam_selesai": milik.and_then(|j| j.jam_selesai.map(|t| t.to_string())),
            })
        })
        .collect();

    Ok(json!({ "success": true, "data": data }))
}

/// Jadwal aktif pada hari dan jam itu beserta id dokter polinya yang terjadwal, urut tanpa ganda.
async fn jadwal_dan_id_dokter(poli_id: i64, hari: &str, jam: &str) -> laravel::Result<(Vec<DokterJadwal>, Vec<i64>)> {
    let waktu = jiff::civil::time(0, 0, 0, 0);
    let jam_mulai = parse_jam(jam).unwrap_or(waktu);
    let jadwal: Vec<DokterJadwal> = DokterJadwal::query()
        .filter(DokterJadwal::hari.eq(hari.to_owned()))
        .filter(DokterJadwal::aktif.eq(true))
        .get()
        .await?;
    let jadwal: Vec<DokterJadwal> = jadwal
        .into_iter()
        .filter(|j| {
            j.jam_mulai.is_some_and(|mulai| mulai <= jam_mulai)
                && j.jam_selesai.is_some_and(|selesai| selesai >= jam_mulai)
        })
        .collect();

    let poli_dokter: Vec<Dokter> = Dokter::query()
        .filter(Dokter::poli.eq(poli_id.to_string()))
        .get()
        .await?;
    let id_poli: BTreeMap<i64, ()> = poli_dokter.iter().map(|d| (d.id, ())).collect();

    let mut id: Vec<i64> = jadwal
        .iter()
        .map(|j| j.dokter_id)
        .filter(|d| id_poli.contains_key(d))
        .collect();
    id.sort_unstable();
    id.dedup();

    Ok((jadwal, id))
}

/// Nama akun pengguna tiap dokter; dua kueri lewat id pengguna para dokter itu.
async fn pengguna_dokter_poli(id: &[i64]) -> laravel::Result<BTreeMap<i64, String>> {
    let ids_user: Vec<i64> = Dokter::query()
        .filter(Dokter::id.is_in(id))
        .get()
        .await?
        .iter()
        .filter_map(|d| d.user_id)
        .collect();

    Ok(User::query()
        .filter(User::id.is_in(&ids_user))
        .get()
        .await?
        .into_iter()
        .map(|u| (u.id, u.name))
        .collect())
}

/// Waktu dari teks jam seperti `08:30` atau `8:30:00`.
fn parse_jam(jam: &str) -> Option<jiff::civil::Time> {
    jiff::civil::Time::strptime("%H:%M", jam.trim()).ok().or_else(|| {
        jiff::civil::Time::strptime("%H:%M:%S", jam.trim())
            .ok()
            .or_else(|| jiff::civil::Time::strptime("%H%M", jam.trim()).ok())
    })
}

/// Daftar hari yang punya jadwal dokter, untuk dropdown halaman lama.
pub async fn daftar_hari() -> laravel::Result<Value> {
    let mut hari: Vec<String> = DokterJadwal::query()
        .order_by(DokterJadwal::hari)
        .get()
        .await?
        .into_iter()
        .map(|j| j.hari)
        .collect();
    hari.sort_unstable();
    hari.dedup();

    Ok(json!({ "success": true, "data": hari }))
}
