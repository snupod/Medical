//! Monitor antrean: kelola loket tampilan, papan antrian yang dibagi ke tiap loket kategori,
//! panggilan dan panggilan ulang, serta statistik harian. Keadaan tahapan kunjungan dibaca
//! lewat kontrak [`PenyediaStatusKunjungan`].

use std::collections::BTreeMap;

use jiff::ToSpan;
use laravel::db;
use laravel::model::create;
use serde::Serialize;
use serde_json::{Value, json};

use crate::adaptor::galat::ke_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::master::Poli;
use crate::modules::sdm_payroll::Dokter;

use super::events::PendaftaranDipanggil;
use super::kontrak::{PenyediaStatusKunjungan, StatusKunjungan};
use super::models::{Loket, LoketAssignment, MonitorLoket, MonitorLoketPoli, Pendaftaran};

/// Tahap antrean yang sah.
const TAHAP: [&str; 3] = ["pendaftaran", "perawat", "dokter"];

/// Masukan kelola loket monitor dari halaman `/loket`.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanLoket {
    #[validate(required, max_length(255))]
    pub nama: String,
    /// `pendaftaran`, `perawat`, atau `dokter`.
    #[validate(required)]
    pub kategori: String,
    #[validate(max_items(50), each(exists(Poli::id)))]
    pub poli_ids: Option<Vec<i64>>,
    #[validate(exists(Dokter::id))]
    pub dokter_id: Option<i64>,
    #[validate(min_value(0))]
    pub urutan: i64,
    pub is_active: Option<bool>,
}

/// Halaman kelola loket monitor: daftar loket beserta polinya, pilihan poli dan dokter.
pub async fn halaman_loket() -> laravel::Result<Value> {
    let loket = MonitorLoket::query()
        .order_by(MonitorLoket::urutan)
        .order_by(MonitorLoket::id)
        .get()
        .await?;
    let relasi: Vec<MonitorLoketPoli> = MonitorLoketPoli::query().get().await?;
    let daftar_poli: Vec<Value> = Poli::query()
        .order_by(Poli::nama)
        .get()
        .await?
        .iter()
        .map(seri_poli)
        .collect();
    let dokter: Vec<Dokter> = Dokter::query()
        .order_by(Dokter::nama)
        .order_by(Dokter::id)
        .get()
        .await?;

    let mut per_loket: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
    for r in &relasi {
        per_loket.entry(r.monitor_loket_id).or_default().push(r.poli_id);
    }

    let lokets: Vec<Value> = loket
        .iter()
        .map(|l| {
            let mut isi = json!({
                "id": l.id,
                "nama": l.nama,
                "kategori": l.kategori,
                "dokter_id": l.dokter_id,
                "is_active": l.is_active,
                "urutan": l.urutan,
                "polis": per_loket.get(&l.id).cloned().unwrap_or_default(),
                "poli": l.poli_id.and_then(|id| daftar_poli.iter().find(|p| p["id"].as_i64() == Some(id)).cloned()),
            });
            if let Some(id) = l.dokter_id
                && let Some(dokter) = dokter.iter().find(|d| d.id == id)
            {
                isi["dokter_nama"] = json!(dokter.nama);
            }
            isi
        })
        .collect();

    Ok(json!({
        "lokets": lokets,
        "polis": daftar_poli,
        "dokters": dokter.iter().map(|d| json!({ "id": d.id, "nama": d.nama })).collect::<Vec<Value>>(),
    }))
}

fn seri_poli(p: &Poli) -> Value {
    json!({ "id": p.id, "nama": p.nama, "kode": p.kode, "jenis": p.jenis })
}

/// Simpan loket monitor baru beserta poli-polinya.
pub async fn tambah_loket(input: MasukanLoket) -> laravel::Result<()> {
    let loket = create!(MonitorLoket {
        nama: input.nama.clone(),
        kategori: input.kategori.clone(),
        poli_id: None,
        dokter_id: input.dokter_id,
        urutan: input.urutan,
        is_active: input.is_active.unwrap_or(true),
    })
    .await?;

    samakan_poli(loket.id, &input.poli_ids).await
}

/// Perbarui loket monitor dan polinya.
pub async fn ubah_loket(loket_id: i64, input: MasukanLoket) -> laravel::Result<()> {
    let mut loket = MonitorLoket::find_or_fail(loket_id).await?;
    loket
        .update()
        .nama(input.nama.clone())
        .kategori(input.kategori.clone())
        .dokter_id(input.dokter_id)
        .urutan(input.urutan)
        .is_active(input.is_active.unwrap_or(true))
        .await?;

    // Kategori pendaftaran membersihkan polinya bila tidak dikirim, seperti lama.
    samakan_poli(loket.id, &input.poli_ids).await
}

/// Isi ulang pasangan loket-poli sesuai pilihan form.
async fn samakan_poli(loket_id: i64, poli_ids: &Option<Vec<i64>>) -> laravel::Result<()> {
    db::query!("DELETE FROM monitor_loket_poli WHERE monitor_loket_id = {loket_id}")
        .update()
        .await?;

    if let Some(daftar_poli) = poli_ids {
        for poli_id in daftar_poli {
            db::query!("INSERT INTO monitor_loket_poli (monitor_loket_id, poli_id) VALUES ({loket_id}, {poli_id})")
                .insert()
                .await?;
        }
    }

    Ok(())
}

/// Nonaktifkan loket monitor (hapus lembek seperti lama).
pub async fn nonaktifkan_loket(loket_id: i64) -> laravel::Result<()> {
    let mut loket = MonitorLoket::find_or_fail(loket_id).await?;
    loket.update().is_active(false).await?;

    Ok(())
}

// ---- Papan antrian ----

/// Saringan `?loket=1,2` pada data antrian.
#[laravel::query]
#[derive(Serialize)]
pub struct SaringanLoket {
    pub loket: Option<String>,
}

/// Data papan antrian untuk satu loket: yang sedang dilayani dan total hari ini.
#[derive(Serialize)]
pub struct PapanLoket {
    pub loket_id: i64,
    pub loket_nama: String,
    pub loket_kategori: String,
    pub poli_nama: String,
    pub sedang_dilayani: Option<Value>,
    pub total_hari_ini: i64,
}

/// Keadaan tahap semua kunjungan yang ditanyakan; sekali muat untuk seluruh papan.
async fn tahapan(nomor: &[String]) -> laravel::Result<BTreeMap<String, StatusKunjungan>> {
    match laravel::resolve::<dyn PenyediaStatusKunjungan>().await {
        Ok(penyedia) => Ok(penyedia.muat(nomor).await.map_err(ke_galat_framework)?),
        Err(_) => Ok(nomor.iter().cloned().map(|n| (n, StatusKunjungan::default())).collect()),
    }
}

/// Data papan antrian: tiap loket aktif menampilkan pasien yang ditugaskan padanya, dengan
/// pengantaran otomatis pasien tanpa loket (tugas antre berporos), dan pengumuman paksa dari
/// cache bila ada.
pub async fn data_antrian(saringan: &SaringanLoket) -> laravel::Result<Value> {
    let hari = crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang())
        .expect("zona Jakarta")
        .to_string();
    let loket = loket_aktif(saringan).await?;
    let pasien_hari = pasien_hari_ini(&hari).await?;
    let nomor: Vec<String> = pasien_hari.iter().map(|p| p.nomor_register.clone()).collect();
    let tahap = tahapan(&nomor).await?;

    let mut papan: Vec<PapanLoket> = Vec::new();
    for loket in &loket {
        bersihkan_tugas(loket, &pasien_hari, &tahap).await?;
        bagi_pasien_tanpa_tugas(loket, &pasien_hari, &tahap).await?;
        let dilayani = yang_dilayani(loket, &pasien_hari, &tahap).await?;
        let total = total_hari(loket, &pasien_hari, &tahap).await?;

        papan.push(PapanLoket {
            loket_id: loket.id,
            loket_nama: loket.nama.clone(),
            loket_kategori: loket.kategori.clone(),
            poli_nama: nama_poli(loket, polis_loket(loket).await?).await?,
            sedang_dilayani: dilayani,
            total_hari_ini: total,
        });
    }

    let force_announce_data = pengumuman_paksa(&hari, &pasien_hari, &tahap, &loket).await?;

    Ok(json!({
        "success": true,
        "data": papan,
        "force_announce_data": force_announce_data,
        "timestamp": crate::kernel::waktu::setempat(crate::adaptor::waktu::sekarang()).expect("zona Jakarta").strftime("%H:%M:%S").to_string(),
        "tanggal": crate::kernel::waktu::setempat(crate::adaptor::waktu::sekarang()).expect("zona Jakarta").strftime("%d %B %Y").to_string(),
    }))
}

/// Saringan data monitor publik: loket dan token instalasi.
#[laravel::query]
#[derive(Serialize)]
pub struct SaringanMonitor {
    pub loket: Option<String>,
    pub token: Option<String>,
}

/// Data papan antrian untuk layar monitor publik tanpa login. Nama pasien dibuang dari
/// muatannya — layar umum hanya menampilkan nomor antrian, loket, poli, dan tujuan panggilan.
pub async fn data_antrian_publik(saringan: &SaringanMonitor) -> laravel::Result<Value> {
    if !super::realtime::token_sah(saringan.token.as_deref()).await {
        return Err(laravel::abort(403));
    }

    let mut nilai = data_antrian(&SaringanLoket {
        loket: saringan.loket.clone(),
    })
    .await?;

    if let Some(objek) = nilai.as_object_mut() {
        let papan = objek
            .get_mut("data")
            .and_then(|data| data.as_array_mut())
            .map(|area| {
                for loket in area.iter_mut() {
                    hilangkan_nama(loket.get_mut("sedang_dilayani"));
                }
            });
        let _ = papan;
        hilangkan_nama(objek.get_mut("force_announce_data"));
    }

    Ok(nilai)
}

/// Buang kunci `nama_pasien` dari objek JSON bila berbentuk objek.
fn hilangkan_nama(nilai: Option<&mut Value>) {
    if let Some(objek) = nilai.and_then(|n| n.as_object_mut()) {
        objek.remove("nama_pasien");
    }
}

/// Loket monitor aktif; bila saringan memuat id, hanya id itu yang diambil.
async fn loket_aktif(saringan: &SaringanLoket) -> laravel::Result<Vec<MonitorLoket>> {
    let ids = saringan
        .loket
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| s.trim().parse::<i64>().ok())
        .collect::<Vec<i64>>();

    let mut kueri = MonitorLoket::query()
        .order_by(MonitorLoket::urutan)
        .order_by(MonitorLoket::id);
    if !ids.is_empty() {
        kueri = kueri.filter(MonitorLoket::id.is_in(&ids));
    }

    kueri.filter(MonitorLoket::is_active.eq(true)).get().await
}

/// Seluruh pendaftaran hari ini (memuat induk pasiennya), urut waktu daftar.
async fn pasien_hari_ini(hari: &str) -> laravel::Result<Vec<Pendaftaran>> {
    let mut pasien_hari = Pendaftaran::query()
        .with(Pendaftaran::pasien)
        .order_by(Pendaftaran::created_at)
        .order_by(Pendaftaran::id)
        .get()
        .await?;
    pasien_hari.retain(|p| tanggal_dari(&p.tanggal_kujungan) == hari);

    Ok(pasien_hari)
}

/// Pengumuman paksa dari cache: dibaca sekali lalu dihapus.
async fn pengumuman_paksa(
    hari: &str,
    pasien_hari: &[Pendaftaran],
    tahap: &BTreeMap<String, StatusKunjungan>,
    loket: &[MonitorLoket],
) -> laravel::Result<Option<Value>> {
    use laravel::cache;
    match cache::get::<String>("force_announce_antrian").await? {
        Some(nomor_antrian) => {
            let isi = umumkan_data(&nomor_antrian, hari, pasien_hari, tahap, loket).await?;
            cache::forget("force_announce_antrian").await?;
            Ok(isi)
        }
        None => Ok(None),
    }
}

/// Tanggal `YYYY-MM-DD` dari teks `tanggal_kujungan`.
fn tanggal_dari(tanggal: &str) -> &str {
    tanggal.split(' ').next().unwrap_or(tanggal)
}

/// Poli yang dilayani satu loket monitor.
async fn polis_loket(loket: &MonitorLoket) -> laravel::Result<Vec<i64>> {
    Ok(MonitorLoketPoli::query()
        .filter(MonitorLoketPoli::monitor_loket_id.eq(loket.id))
        .get()
        .await?
        .into_iter()
        .map(|r| r.poli_id)
        .collect())
}

/// Nama poli tampilan: gabungan nama poli-polinya, atau nama polinya, atau `-`.
async fn nama_poli(loket: &MonitorLoket, daftar_poli: Vec<i64>) -> laravel::Result<String> {
    if !daftar_poli.is_empty() {
        let nama: Vec<String> = Poli::query()
            .filter(Poli::id.is_in(&daftar_poli))
            .order_by(Poli::id)
            .get()
            .await?
            .into_iter()
            .map(|p| p.nama)
            .collect();
        return Ok(nama.join(", "));
    }

    Ok(loket
        .poli
        .try_loaded()
        .and_then(Option::as_ref)
        .map(|p| p.nama.clone())
        .unwrap_or_else(|| "-".to_owned()))
}

/// Tugas yang lewat tahapnya ditandai selesai (status 3) supaya tidak menahan loket.
async fn bersihkan_tugas(
    loket: &MonitorLoket,
    pasien: &[Pendaftaran],
    tahap: &BTreeMap<String, StatusKunjungan>,
) -> laravel::Result<()> {
    let tugas: Vec<LoketAssignment> = LoketAssignment::query()
        .filter(LoketAssignment::monitor_loket_id.eq(loket.id))
        .filter(db::any([LoketAssignment::status.eq(1), LoketAssignment::status.eq(2)]))
        .get()
        .await?;

    for tugas in tugas {
        let lewat = pasien
            .iter()
            .find(|p| p.nomor_register == tugas.nomor_register)
            .map(|p| {
                let tahap_pasien = tahap.get(&p.nomor_register).cloned().unwrap_or_default();
                lewat_tahap(loket, &tahap_pasien)
            })
            .unwrap_or(false);

        if lewat {
            let mut tugas_lewat = tugas;
            tugas_lewat.update().status(3).await?;
        }
    }

    Ok(())
}

/// Tugas kategori ini lewat bila tahapannya sudah menyeberang ke tahap berikutnya.
fn lewat_tahap(loket: &MonitorLoket, tahap: &StatusKunjungan) -> bool {
    match loket.kategori.as_str() {
        "pendaftaran" => !(tahap.status_daftar == 1 || tahap.status_daftar == 2) || tahap.status_perawat >= 2,
        "perawat" => {
            !(tahap.status_perawat == 1 || tahap.status_perawat == 2)
                || tahap.status_dokter >= 2
                || tahap.status_bidan >= 2
        }
        _ => !((1..=2).contains(&tahap.status_dokter) || (1..=2).contains(&tahap.status_bidan)),
    }
}

/// Pasien yang menunggu di tahap ini namun belum punya tugas di kategori yang sama dibagikan ke
/// loket yang kosong, atau menggantikan tugas menunggu yang tertua.
async fn bagi_pasien_tanpa_tugas(
    loket: &MonitorLoket,
    pasien: &[Pendaftaran],
    tahap: &BTreeMap<String, StatusKunjungan>,
) -> laravel::Result<()> {
    let kandidat: Vec<MonitorLoket> = kandidat_loket(loket).await?;
    if kandidat.is_empty() {
        return Ok(());
    }

    let menunggu: Vec<&Pendaftaran> = pasien_tanpa_tugas(loket, pasien, tahap).await?;
    let mut tugas_aktif: BTreeMap<i64, (LoketAssignment, Option<i64>)> = tugas_aktif(&kandidat).await?;

    for baris in menunggu {
        let waktu = waktu_pasien(loket, baris, tahap);
        let pilihan = pilih_loket(&kandidat, &tugas_aktif, pasien, tahap, loket, waktu);
        terapkan_pilihan(&mut tugas_aktif, &pilihan, baris).await?;
    }

    Ok(())
}

/// Satu kandidat loket yang dipilih untuk pasien: loket kosong, atau pengganti tugas menunggu
/// yang tertua bila waktu pasien ini lebih dahulu.
struct PilihanLoket {
    loket_id: Option<i64>,
    pengganti: Option<LoketAssignment>,
}

/// Pilih loket untuk satu pasien menunggu; loket tanpa tugas menang langsung.
fn pilih_loket(
    kandidat: &[MonitorLoket],
    tugas_aktif: &BTreeMap<i64, (LoketAssignment, Option<i64>)>,
    pasien: &[Pendaftaran],
    tahap: &BTreeMap<String, StatusKunjungan>,
    loket: &MonitorLoket,
    waktu: i64,
) -> PilihanLoket {
    let mut dipilih: Option<i64> = None;
    let mut pengganti: Option<LoketAssignment> = None;
    let mut terlama = i64::MAX;

    for kandidat in kandidat {
        match tugas_aktif.get(&kandidat.id) {
            None => {
                dipilih = Some(kandidat.id);
                pengganti = None;
                break;
            }
            Some((tugas, id)) if tugas.status == 1 && id.is_some() => {
                let waktu_tugas = id
                    .and_then(|id| pasien.iter().find(|p| p.id == id))
                    .map(|lama| waktu_pasien(loket, lama, tahap))
                    .unwrap_or_default();
                if waktu > waktu_tugas && waktu_tugas < terlama {
                    terlama = waktu_tugas;
                    dipilih = Some(kandidat.id);
                    pengganti = Some(tugas.clone());
                }
            }
            _ => {}
        }
    }

    PilihanLoket {
        loket_id: dipilih,
        pengganti,
    }
}

/// Terapkan pilihan loket: nonaktifkan tugas lama yang digantikan lalu catat tugas baru.
async fn terapkan_pilihan(
    tugas_aktif: &mut BTreeMap<i64, (LoketAssignment, Option<i64>)>,
    pilihan: &PilihanLoket,
    baris: &Pendaftaran,
) -> laravel::Result<()> {
    let Some(loket_tujuan) = pilihan.loket_id else {
        return Ok(());
    };
    if let Some(lama) = &pilihan.pengganti {
        let mut tugas_lama = lama.clone();
        tugas_lama.update().status(4).await?;
        tugas_aktif.remove(&loket_tujuan);
    }

    let baru = create!(LoketAssignment {
        nomor_register: baris.nomor_register.clone(),
        monitor_loket_id: Some(loket_tujuan),
        status: 1,
        assigned_at: Some(laravel::now().timestamp()),
    })
    .await?;
    tugas_aktif.insert(loket_tujuan, (baru, Some(baris.id)));

    Ok(())
}

/// Tugas aktif per loket kandidat beserta id kunjungannya; satu kueri tugas dan satu pencarian
/// kunjungan per tugas.
async fn tugas_aktif(kandidat: &[MonitorLoket]) -> laravel::Result<BTreeMap<i64, (LoketAssignment, Option<i64>)>> {
    let id_kandidat: Vec<i64> = kandidat.iter().map(|l| l.id).collect();
    let tugas: Vec<LoketAssignment> = LoketAssignment::query()
        .filter(LoketAssignment::monitor_loket_id.is_in(&id_kandidat))
        .filter(db::any([LoketAssignment::status.eq(1), LoketAssignment::status.eq(2)]))
        .get()
        .await?;

    let mut hasil = BTreeMap::new();
    for tugas in tugas {
        let id = Pendaftaran::query()
            .filter(Pendaftaran::nomor_register.eq(tugas.nomor_register.clone()))
            .first()
            .await?
            .map(|p| p.id);
        hasil.insert(tugas.monitor_loket_id.unwrap_or(0), (tugas, id));
    }

    Ok(hasil)
}

/// Waktu urutan pasien: masuk pendaftaran untuk kategori pendaftaran, waktu tahap untuk yang
/// lain (lanya perawat dan dokter memakai waktu perubahannya).
fn waktu_pasien(loket: &MonitorLoket, baris: &Pendaftaran, tahap: &BTreeMap<String, StatusKunjungan>) -> i64 {
    if loket.kategori == "pendaftaran" {
        return baris.created_at.map(|t| t.as_second()).unwrap_or_default();
    }

    tahap
        .get(&baris.nomor_register)
        .and_then(|t| t.waktu)
        .map(|t| t.as_second())
        .unwrap_or_default()
}

/// Loket aktif sekategori, yang melayani poli dan dokter yang sama.
async fn kandidat_loket(loket: &MonitorLoket) -> laravel::Result<Vec<MonitorLoket>> {
    let daftar_poli: Vec<i64> = MonitorLoketPoli::query()
        .filter(MonitorLoketPoli::monitor_loket_id.eq(loket.id))
        .get()
        .await?
        .into_iter()
        .map(|r| r.poli_id)
        .collect();

    let mut kueri = MonitorLoket::query()
        .filter(MonitorLoket::kategori.eq(loket.kategori.clone()))
        .filter(MonitorLoket::is_active.eq(true))
        .order_by(MonitorLoket::urutan)
        .order_by(MonitorLoket::id);

    if loket.kategori == "dokter" {
        if let Some(dokter) = loket.dokter_id {
            kueri = kueri.filter(MonitorLoket::dokter_id.eq(dokter));
        }
    } else if !daftar_poli.is_empty() {
        // Loket melayani poli-polinya sendiri: satu dari pasangan yang memuat salah satunya.
        let pasangan: Vec<MonitorLoketPoli> = MonitorLoketPoli::query()
            .filter(MonitorLoketPoli::poli_id.is_in(&daftar_poli))
            .get()
            .await?;
        let id_sama: Vec<i64> = pasangan.iter().map(|r| r.monitor_loket_id).collect();
        kueri = kueri.filter(MonitorLoket::id.is_in(&id_sama));
    } else if let Some(poli) = loket.poli_id {
        kueri = kueri.filter(MonitorLoket::poli_id.eq(poli));
    }

    kueri.get().await
}

/// Pasien yang menunggu di tahap loket ini namun belum ditugaskan di kategori yang sama,
/// sesuai poli dan dokter loketnya.
async fn pasien_tanpa_tugas<'a>(
    loket: &MonitorLoket,
    pasien: &'a [Pendaftaran],
    tahap: &BTreeMap<String, StatusKunjungan>,
) -> laravel::Result<Vec<&'a Pendaftaran>> {
    let ditugaskan = sudah_ditugaskan(loket).await?;
    let daftar_poli = polis_loket(loket).await?;

    let mut hasil = Vec::new();
    for baris in pasien {
        let tahap_pasien = tahap.get(&baris.nomor_register).cloned().unwrap_or_default();
        if ditugaskan.contains(baris.nomor_register.as_str()) {
            continue;
        }
        if !menunggu_di_tahap(loket, &tahap_pasien) {
            continue;
        }
        if !cocok_poli_dokter(loket, baris, &daftar_poli) {
            continue;
        }
        hasil.push(baris);
    }

    Ok(hasil)
}

/// Nomor register yang sudah punya tugas aktif di kategori yang sama dengan loket ini.
async fn sudah_ditugaskan(loket: &MonitorLoket) -> laravel::Result<std::collections::BTreeSet<String>> {
    // Pasien yang sudah punya tugas aktif di kategori yang sama tidak dibagikan lagi.
    let semua_tugas: Vec<LoketAssignment> = LoketAssignment::query()
        .filter(db::any([LoketAssignment::status.eq(1), LoketAssignment::status.eq(2)]))
        .get()
        .await?;
    let id_loket: Vec<i64> = semua_tugas.iter().filter_map(|t| t.monitor_loket_id).collect();
    let kategori_loket: BTreeMap<i64, String> = MonitorLoket::query()
        .filter(MonitorLoket::id.is_in(&id_loket))
        .get()
        .await?
        .into_iter()
        .map(|m| (m.id, m.kategori))
        .collect();

    Ok(semua_tugas
        .iter()
        .filter(|t| {
            kategori_loket.get(&t.monitor_loket_id.unwrap_or(0)).map(String::as_str) == Some(loket.kategori.as_str())
        })
        .map(|t| t.nomor_register.clone())
        .collect())
}

/// Apakah pasien sedang menunggu di tahap kategori loket ini.
fn menunggu_di_tahap(loket: &MonitorLoket, tahap_pasien: &StatusKunjungan) -> bool {
    match loket.kategori.as_str() {
        "pendaftaran" => tahap_pasien.status_daftar == 1,
        "perawat" => tahap_pasien.status_perawat == 1,
        _ => tahap_pasien.status_dokter == 1 || tahap_pasien.status_bidan == 1,
    }
}

/// Cocok poli dan dokter: kategori dokter mengikuti dokter loket, lainnya menyaring poli.
fn cocok_poli_dokter(loket: &MonitorLoket, baris: &Pendaftaran, daftar_poli: &[i64]) -> bool {
    // Kategori dokter tidak menyaring poli (pasien mengikuti dokternya).
    if loket.kategori != "dokter"
        && !daftar_poli.is_empty()
        && !baris.poli_id.map(|p| daftar_poli.contains(&p)).unwrap_or(false)
    {
        return false;
    }
    if loket.kategori == "dokter"
        && let Some(dokter) = loket.dokter_id
        && baris.dokter_id != Some(dokter)
    {
        return false;
    }

    true
}

/// Pasien yang tugasnya aktif di loket ini: baris papan `sedang_dilayani`.
async fn yang_dilayani(
    loket: &MonitorLoket,
    pasien: &[Pendaftaran],
    _tahap: &BTreeMap<String, StatusKunjungan>,
) -> laravel::Result<Option<Value>> {
    let tugas: Option<LoketAssignment> = LoketAssignment::query()
        .filter(LoketAssignment::monitor_loket_id.eq(loket.id))
        .filter(db::any([LoketAssignment::status.eq(1), LoketAssignment::status.eq(2)]))
        .first()
        .await?;

    let Some(tugas) = tugas else { return Ok(None) };
    let Some(baris) = pasien.iter().find(|p| p.nomor_register == tugas.nomor_register) else {
        return Ok(None);
    };

    Ok(Some(json!({
        "antrian": baris.antrian,
        "nama_pasien": baris.pasien.try_loaded().and_then(Option::as_ref).map(|p| p.nama.clone()).unwrap_or_else(|| "Unknown".to_owned()),
        "created_at": baris.created_at.map(|t| t.strftime("%Y-%m-%d %H:%M:%S").to_string()),
    })))
}

/// Total kunjungan yang pernah masuk tahap loket ini pada hari itu; kategori pendaftaran dan
/// perawat dihitung per polinya, dokter per dokter yang ditugaskan.
async fn total_hari(
    loket: &MonitorLoket,
    pasien: &[Pendaftaran],
    tahap: &BTreeMap<String, StatusKunjungan>,
) -> laravel::Result<i64> {
    let daftar_poli = polis_loket(loket).await?;
    let mut jumlah = 0;

    for baris in pasien {
        let tahap_pasien = tahap.get(&baris.nomor_register).cloned().unwrap_or_default();
        let masuk = match loket.kategori.as_str() {
            "pendaftaran" => tahap_pasien.status_daftar >= 1,
            "perawat" => tahap_pasien.status_perawat >= 1,
            _ => tahap_pasien.status_dokter >= 1 || tahap_pasien.status_bidan >= 1,
        };
        if !masuk {
            continue;
        }

        let cocok = match loket.kategori.as_str() {
            "dokter" => match loket.dokter_id {
                Some(dokter) => baris.dokter_id == Some(dokter),
                None => true,
            },
            _ => cocok_poli(loket, &daftar_poli, baris.poli_id),
        };
        if cocok {
            jumlah += 1;
        }
    }

    Ok(jumlah)
}

/// Apakah kunjungan berasal dari poli yang dilayani loket monitor ini.
fn cocok_poli(loket: &MonitorLoket, daftar_poli: &[i64], poli_id: Option<i64>) -> bool {
    if !daftar_poli.is_empty() {
        return daftar_poli.contains(&poli_id.unwrap_or(0));
    }

    match loket.poli_id {
        Some(poli) => poli_id == Some(poli),
        None => true,
    }
}

/// Isi pengumuman paksa: nomor antrian, kategori tahapannya, dan loket kuncinya.
async fn umumkan_data(
    nomor_antrian: &str,
    hari: &str,
    pasien: &[Pendaftaran],
    tahap: &BTreeMap<String, StatusKunjungan>,
    loket: &[MonitorLoket],
) -> laravel::Result<Option<Value>> {
    let Some((baris, tahap_pasien)) = cari_umumkan(nomor_antrian, hari, pasien, tahap) else {
        return Ok(None);
    };

    let (kategori, kunci, tujuan) = kategori_umumkan(tahap_pasien);
    if !loket.iter().any(|l| l.kategori == kategori) {
        return Ok(None);
    }

    Ok(Some(json!({
        "antrian": baris.antrian,
        "loket_key": kunci,
        "tujuan": tujuan,
        "nama_pasien": baris.pasien.try_loaded().and_then(Option::as_ref).map(|p| p.nama.clone()).unwrap_or_default(),
        "kategori": kategori,
    })))
}

/// Pasien dan tahapannya untuk pengumuman: nomor antrian hari ini yang dicari wajib ada.
fn cari_umumkan<'a>(
    nomor_antrian: &str,
    hari: &str,
    pasien: &'a [Pendaftaran],
    tahap: &'a BTreeMap<String, StatusKunjungan>,
) -> Option<(&'a Pendaftaran, &'a StatusKunjungan)> {
    let baris = pasien
        .iter()
        .find(|p| p.antrian.as_deref() == Some(nomor_antrian) && tanggal_dari(&p.tanggal_kujungan) == hari)?;
    let tahap_pasien = tahap.get(&baris.nomor_register)?;

    Some((baris, tahap_pasien))
}

/// Kategori, kunci loket, dan tujuan ruangan menurut tahapan terjauh pasien.
fn kategori_umumkan(tahap_pasien: &StatusKunjungan) -> (&'static str, &'static str, &'static str) {
    if tahap_pasien.status_dokter >= 1 || tahap_pasien.status_bidan >= 1 {
        ("dokter", "C", "ruang pemeriksaan")
    } else if (1..=2).contains(&tahap_pasien.status_perawat) {
        ("perawat", "B", "ruang pemeriksaan")
    } else {
        ("pendaftaran", "A", "loket pendaftaran")
    }
}

// ---- Panggilan dan statistik ----

/// Masukan panggilan antrean dari layar pendaftaran.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPanggil {
    #[validate(required, exists(Loket::id))]
    pub loket_id: i64,
    /// `pendaftaran`, `perawat`, atau `dokter`.
    #[validate(required)]
    pub tahap: String,
    #[validate(required, exists(Pendaftaran::id))]
    pub antrian_id: i64,
}

/// Panggil satu antrean: tugasnya menjadi sedang dilayani, tugas lain di loket itu selesai,
/// status panggilnya tercatat, dan tahap perawat/dokter diteruskan lewat event.
pub async fn panggil(input: MasukanPanggil) -> laravel::Result<Value> {
    if !TAHAP.contains(&input.tahap.as_str()) {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::TidakValid,
            "Tahap tidak dikenal.",
        )));
    }

    let baris = Pendaftaran::find_or_fail(input.antrian_id).await?;
    let pasien = baris.pasien.try_loaded().and_then(Option::as_ref).cloned();
    catat_status_panggil(baris.id, &baris).await?;

    PendaftaranDipanggil {
        nomor_register: baris.nomor_register.clone(),
        tahap: input.tahap.clone(),
    }
    .dispatch()
    .await?;

    majukan_tugas(&baris.nomor_register).await?;
    ingat_loket_melayani(&baris.nomor_register, input.loket_id).await?;

    super::realtime::kabarkan(&baris.tanggal_kujungan, "panggil");

    Ok(json!({
        "success": true,
        "message": "Antrian berhasil dipanggil",
        "data": {
            "antrian": baris.antrian,
            "nama_pasien": pasien.as_ref().map(|p| p.nama.clone()).unwrap_or_default(),
            "no_rm": pasien.as_ref().map(|p| p.no_rm.clone()).unwrap_or_default(),
            "tahap": input.tahap,
            "waktu_panggil": crate::kernel::waktu::setempat(crate::adaptor::waktu::sekarang()).expect("zona Jakarta").strftime("%H:%M:%S").to_string(),
        },
    }))
}

/// Tugas menunggu pasien ini menjadi sedang dilayani; yang sedang dilayani di loket yang
/// sama selesai.
async fn majukan_tugas(nomor_register: &str) -> laravel::Result<()> {
    let aktif: Option<LoketAssignment> = LoketAssignment::query()
        .filter(LoketAssignment::nomor_register.eq(nomor_register))
        .filter(LoketAssignment::status.eq(1))
        .first()
        .await?;
    if let Some(aktif) = aktif
        && let Some(loket_id) = aktif.monitor_loket_id
    {
        let id_tugas = aktif.id;
        db::query!(
            "UPDATE loket_assignments SET status = 3
             WHERE monitor_loket_id = {loket_id} AND status = 2 AND id <> {id_tugas}"
        )
        .update()
        .await?;
        db::query!("UPDATE loket_assignments SET status = 2 WHERE id = {id_tugas}")
            .update()
            .await?;
    }

    Ok(())
}

/// Ingat loket yang melayani pasien ini selama 12 jam, seperti aplikasi lama.
async fn ingat_loket_melayani(nomor_register: &str, loket_id: i64) -> laravel::Result<()> {
    use laravel::cache;
    cache::put(&format!("loket_serving_{nomor_register}"), loket_id, 12.hours()).await
}

/// Catat status panggil pada tabel status pendaftaran: perbarui baris register yang sama bila
/// ada, bila tidak buat baru.
async fn catat_status_panggil(pendaftaran_id: i64, baris: &Pendaftaran) -> laravel::Result<()> {
    let nomor_rm = baris.nomor_rm.clone();
    let pasien_id = baris.pasien_id;
    let nomor_register = baris.nomor_register.clone();
    let tanggal_kujungan = baris.tanggal_kujungan.clone();
    let ada = db::query!("SELECT COUNT(*) FROM pendaftaran_statuses WHERE register_id = {pendaftaran_id}")
        .scalar()
        .await?
        .unwrap_or(0);

    if ada > 0 {
        db::query!("UPDATE pendaftaran_statuses SET status_panggil = '1' WHERE register_id = {pendaftaran_id}")
            .update()
            .await?;
    } else {
        db::query!(
            "INSERT INTO pendaftaran_statuses
                (nomor_rm, pasien_id, nomor_register, register_id, tanggal_kujungan,
                 status_panggil, status_pendaftaran)
             VALUES ({nomor_rm}, {pasien_id}, {nomor_register}, {pendaftaran_id},
                     {tanggal_kujungan}, '1', '1')"
        )
        .insert()
        .await?;
    }

    Ok(())
}

/// Panggil ulang: nomor antrian ditempatkan kembali ke cache pengumuman untuk layar monitor.
pub async fn panggil_ulang(nomor_register: Option<String>) -> laravel::Result<Value> {
    let Some(nomor_register) = nomor_register.filter(|n| !n.trim().is_empty()) else {
        return Ok(json!({ "success": false, "message": "Nomor register tidak ditemukan" }));
    };

    let Some(baris) = Pendaftaran::query()
        .filter(Pendaftaran::nomor_register.eq(nomor_register.clone()))
        .first()
        .await?
    else {
        return Ok(json!({ "success": false, "message": "Data pendaftaran tidak ditemukan" }));
    };

    use laravel::cache;
    cache::put(
        "force_announce_antrian",
        baris.antrian.clone().unwrap_or_default(),
        5.seconds(),
    )
    .await?;

    let nama = baris
        .pasien
        .try_loaded()
        .and_then(Option::as_ref)
        .map(|p| p.nama.clone())
        .unwrap_or_default();
    Ok(json!({
        "success": true,
        "message": "Panggil ulang berhasil",
        "data": {
            "antrian": baris.antrian,
            "nama_pasien": nama,
            "nomor_register": baris.nomor_register,
        },
    }))
}

/// Statistik antrean harian untuk dasbor.
pub async fn statistik_antrian() -> laravel::Result<Value> {
    let hari = crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang())
        .expect("zona Jakarta")
        .to_string();
    let mut kunjungan = Pendaftaran::query().order_by(Pendaftaran::id).get().await?;
    kunjungan.retain(|p| tanggal_dari(&p.tanggal_kujungan) == hari);
    let nomor: Vec<String> = kunjungan.iter().map(|p| p.nomor_register.clone()).collect();
    let tahap = tahapan(&nomor).await?;

    let hitung = |syarat: &dyn Fn(&StatusKunjungan) -> bool| -> usize {
        kunjungan
            .iter()
            .filter(|p| tahap.get(&p.nomor_register).map(syarat).unwrap_or(false))
            .count()
    };

    Ok(json!({
        "success": true,
        "data": {
            "total_terdaftar": kunjungan.len(),
            "menunggu_pendaftaran": hitung(&|t| t.status_daftar == 1 && t.status_perawat == 0),
            "dengan_perawat": hitung(&|t| t.status_perawat == 1),
            "dengan_dokter": hitung(&|t| t.status_dokter == 1),
            "selesai": hitung(&|t| t.status_dokter == 2),
            "rata_rata_waktu_tunggu": rata_tunggu(&kunjungan, &tahap),
        },
    }))
}

/// Rata-rata waktu tunggu (menit) kunjungan yang sudah selesai di dokter.
fn rata_tunggu(kunjungan: &[Pendaftaran], tahap: &BTreeMap<String, StatusKunjungan>) -> i64 {
    let mut total = 0;
    let mut jumlah = 0;

    for baris in kunjungan {
        let Some(tahap_pasien) = tahap.get(&baris.nomor_register) else {
            continue;
        };
        if tahap_pasien.status_dokter != 2 {
            continue;
        }
        let (Some(mulai), Some(selesai)) = (baris.created_at, tahap_pasien.waktu) else {
            continue;
        };
        total += (selesai.as_second() - mulai.as_second()) / 60;
        jumlah += 1;
    }

    if jumlah == 0 { 0 } else { total / jumlah }
}

/// Reset antrian harian: penghitungan nomor memang per tanggal, jadi tidak ada yang dihapus.
pub async fn reset_harian() -> Value {
    json!({ "success": true, "message": "Reset antrian harian selesai" })
}

/// Id video YouTube dari tautan apa pun, atau teks yang dikirim bila sudah id; seperti
/// `extractYoutubeId` aplikasi lama.
pub fn video_id(tautan: String) -> Option<String> {
    let tautan = tautan.trim();
    if tautan.is_empty() {
        return None;
    }
    if tautan.len() == 11 && !tautan.contains('/') && !tautan.contains('.') {
        return Some(tautan.to_owned());
    }

    for tanda in ["watch?v=", "embed/", "youtu.be/", "youtube.com/v="] {
        if let Some(sebelum) = tautan.split(tanda).nth(1)
            && let Some(id) = sebelum
                .chars()
                .take(11)
                .collect::<String>()
                .split(&['&', '?', '/'][..])
                .next()
            && id.len() == 11
        {
            return Some(id.to_owned());
        }
    }

    Some(tautan.to_owned())
}

/// Prop halaman tampilan monitor satu kategori: pengaturan identitas, label, filter loket, dan
/// data awal papan.
pub async fn halaman_monitor(kategori: &str) -> laravel::Result<laravel::inertia::Props> {
    use crate::modules::pengaturan::WebSetting;

    if !TAHAP.contains(&kategori) {
        return Err(laravel::abort(404));
    }

    let loket: Vec<MonitorLoket> = MonitorLoket::query()
        .filter(MonitorLoket::kategori.eq(kategori))
        .filter(MonitorLoket::is_active.eq(true))
        .order_by(MonitorLoket::urutan)
        .order_by(MonitorLoket::id)
        .get()
        .await?;
    if loket.is_empty() {
        return Err(laravel::abort_with(
            404,
            "Tidak ada loket aktif untuk kategori ini. Silakan konfigurasi di menu Pengaturan Loket.",
        ));
    }

    let filter = loket.iter().map(|l| l.id.to_string()).collect::<Vec<_>>().join(",");
    let identitas = WebSetting::query().order_by(WebSetting::id).first().await?;

    let label = match kategori {
        "perawat" => "monitor perawat",
        "dokter" => "monitor dokter/bidan",
        _ => "monitor pendaftaran",
    };

    let mut props = super::handlers::props_monitor(identitas.as_ref(), kategori, label, &filter);
    props.insert(
        "initialQueueData".to_owned(),
        serde_json::to_value(
            data_antrian(&SaringanLoket {
                loket: Some(filter.clone()),
            })
            .await?,
        )
        .expect("papan terserialisasi"),
    );

    Ok(props)
}
