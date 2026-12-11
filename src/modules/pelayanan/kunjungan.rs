//! Dasbor kunjungan hari ini (perilaku `PelayananController`): daftar, panggilan dokter,
//! pembatalan kunjungan, dan linimasa CPPT dari riwayat pasien.

use laravel::db;
use laravel::pagination::Paginator;
use serde::Serialize;
use serde_json::Value;

use crate::modules::akses::User;
use crate::modules::pasien::{Pasien, PasienHistory};
use crate::modules::pengaturan::WebSetting;
use crate::modules::sdm_payroll::Dokter;

use super::models::Pelayanan;

/// Jumlah baris tiap halaman dasbor, seperti lama.
pub const BARIS_PER_HALAMAN: u64 = 25;

/// Saringan halaman dasbor.
#[laravel::query]
pub struct Saringan {
    #[validate(max_length(100))]
    pub search: Option<String>,
    pub per_page: Option<u32>,
}

/// Baris dasbor pelayanan.
#[derive(Serialize)]
pub struct BarisKunjungan {
    pub id: i64,
    pub nomor_rm: String,
    pub nomor_register: String,
    pub tanggal_kujungan: String,
    pub pasien: Option<PasienRingkas>,
    pub dokter_id: String,
    pub dokter_name: Option<String>,
}

/// Ringkasan pasien pada baris dasbor.
#[derive(Serialize, Clone)]
pub struct PasienRingkas {
    pub nama: Option<String>,
}

/// Batasan tambahan daftar kunjungan (peran dokter/bidan dan poli KIA).
#[derive(Default)]
pub struct Batasan {
    /// Poli yang dikecualikan (lama `whereHas('poli', kode != K ...)`).
    pub poli_eksklusi: Vec<String>,
    /// Poli yang diwajibkan (lama `whereIn('poli_id', kia)`).
    pub poli_himpunan: Vec<String>,
    /// Dokter/bidan yang harus memeriksa kunjungan (lama `dokter_id`).
    pub medis_id: Option<String>,
    /// Himpunan nomor register yang diizinkan; `None` = tanpa batasan himpunan.
    pub nomor_himpunan: Option<Vec<String>>,
}

/// Halaman dasbor kunjungan hari ini, terbaru dahulu. Tiga kueri berapa pun isinya.
pub async fn halaman(saringan: &Saringan, batasan: &Batasan) -> laravel::Result<Paginator<BarisKunjungan>> {
    let hari_ini = laravel::now().date();
    let mut daftar = Pelayanan::query()
        .filter(Pelayanan::tanggal_kujungan.eq(hari_ini))
        .order_by(Pelayanan::created_at.desc())
        .order_by(Pelayanan::id.desc());
    let kata = saringan.search.as_deref().unwrap_or_default().trim();
    if !kata.is_empty() {
        let pola = format!("%{kata}%");
        daftar = daftar.filter(db::any([
            Pelayanan::nomor_rm.like(pola.clone()),
            Pelayanan::nomor_register.like(pola),
        ]));
    }
    if !batasan.poli_eksklusi.is_empty() {
        daftar = daftar.filter(!Pelayanan::poli_id.is_in(&batasan.poli_eksklusi));
    }
    if !batasan.poli_himpunan.is_empty() {
        daftar = daftar.filter(Pelayanan::poli_id.is_in(&batasan.poli_himpunan));
    }
    if let Some(medis) = batasan.medis_id.as_deref() {
        daftar = daftar.filter(Pelayanan::dokter_id.eq(medis));
    }
    if let Some(indeks) = &batasan.nomor_himpunan {
        if indeks.is_empty() {
            daftar = daftar.filter(Pelayanan::nomor_register.eq("__tidak_ada__"));
        } else {
            daftar = daftar.filter(Pelayanan::nomor_register.is_in(indeks));
        }
    }
    let halaman = daftar
        .paginate(saringan.per_page.map(u64::from).unwrap_or(BARIS_PER_HALAMAN))
        .await?;

    let (nama_pasien, nama_dokter) = pelengkap(&halaman).await?;
    Ok(halaman.map(|k| BarisKunjungan {
        id: k.id,
        nomor_rm: k.nomor_rm.clone(),
        nomor_register: k.nomor_register.clone(),
        tanggal_kujungan: k.tanggal_kujungan.to_string(),
        pasien: nama_pasien.get(&k.pasien_id).map(|nama| PasienRingkas {
            nama: Some(nama.clone()),
        }),
        dokter_id: k.dokter_id.clone(),
        dokter_name: nama_dokter.get(&k.dokter_id).cloned(),
    }))
}

/// Nama pasien dan nama dokter untuk satu halaman kunjungan: dua kueri.
async fn pelengkap(
    halaman: &Paginator<Pelayanan>,
) -> laravel::Result<(
    std::collections::BTreeMap<String, String>,
    std::collections::BTreeMap<String, String>,
)> {
    let id_pasien: Vec<String> = halaman.items().iter().map(|k| k.pasien_id.clone()).collect();
    let id_dokter: Vec<String> = halaman.items().iter().map(|k| k.dokter_id.clone()).collect();
    Ok((nama_pasien_id(&id_pasien).await?, nama_dokter_id(&id_dokter).await?))
}

/// Peta id pasien (lama disimpan sebagai teks) menjadi namanya; satu kueri.
async fn nama_pasien_id(id: &[String]) -> laravel::Result<std::collections::BTreeMap<String, String>> {
    let nomor: Vec<i64> = id.iter().filter_map(|t| t.parse().ok()).collect();
    if nomor.is_empty() {
        return Ok(Default::default());
    }
    Ok(Pasien::query()
        .filter(Pasien::id.is_in(&nomor))
        .get()
        .await?
        .into_iter()
        .map(|p| (p.id.to_string(), p.nama))
        .collect())
}

/// Peta id dokter (lama disimpan sebagai teks) menjadi namanya; satu kueri.
async fn nama_dokter_id(id: &[String]) -> laravel::Result<std::collections::BTreeMap<String, String>> {
    let nomor: Vec<i64> = id.iter().filter_map(|t| t.parse().ok()).collect();
    if nomor.is_empty() {
        return Ok(Default::default());
    }
    Ok(Dokter::query()
        .filter(Dokter::id.is_in(&nomor))
        .get()
        .await?
        .into_iter()
        .map(|d| (d.id.to_string(), d.nama))
        .collect())
}

/// Kunjungan `nomor_register`.
pub async fn kunjungan(nomor_register: &str) -> laravel::Result<Option<Pelayanan>> {
    Pelayanan::query()
        .filter(Pelayanan::nomor_register.eq(nomor_register))
        .first()
        .await
}

/// Dokter mulai memanggil pasien: status dokter 1 dan perawat final (3).
pub async fn hadir_dokter(nomor_register: &str) -> laravel::Result<()> {
    super::status::set_dokter_hadir(nomor_register).await?;
    super::kait::umumkan_antrian(nomor_register, "dilayani").await;
    Ok(())
}

/// Batalkan kunjungan: hapus seluruh hasil pemeriksaan milik modul ini, setel status nol, dan
/// serahkan penghapusan data pendaftaran pada titik kaitnya.
pub async fn batal(nomor_register: &str) -> laravel::Result<()> {
    let nomor = nomor_register.to_owned();
    db::transaction(async move |_| {
        hapus_soap(&nomor).await?;
        hapus_rujukan_permintaan(&nomor).await?;
        hapus_lainnya(&nomor).await?;
        Ok(())
    })
    .await?;

    super::kait::hapus_kunjungan_pendaftaran(nomor_register).await;
    Ok(())
}

/// Hapus SOAP dokter dan bidan beserta resep, tindakan, ICD, dan dietnya.
async fn hapus_soap(nomor: &str) -> laravel::Result<()> {
    use super::models::*;

    hapus_anak_dokter(nomor).await?;
    SoapDokter::query()
        .filter(SoapDokter::no_rawat.eq(nomor))
        .delete()
        .await?;
    hapus_anak_bidan(nomor).await?;
    SoapBidan::query()
        .filter(SoapBidan::no_rawat.eq(nomor))
        .delete()
        .await?;
    Ok(())
}

/// Hapus tabel anak SOAP dokter.
async fn hapus_anak_dokter(nomor: &str) -> laravel::Result<()> {
    use super::models::*;

    SoapDokterObat::query()
        .filter(SoapDokterObat::no_rawat.eq(nomor))
        .delete()
        .await?;
    SoapDokterTindakan::query()
        .filter(SoapDokterTindakan::no_rawat.eq(nomor))
        .delete()
        .await?;
    SoapDokterIcd::query()
        .filter(SoapDokterIcd::no_rawat.eq(nomor))
        .delete()
        .await?;
    SoapDokterDiet::query()
        .filter(SoapDokterDiet::no_rawat.eq(nomor))
        .delete()
        .await?;
    Ok(())
}

/// Hapus tabel anak SOAP bidan.
async fn hapus_anak_bidan(nomor: &str) -> laravel::Result<()> {
    use super::models::*;

    SoapBidanObat::query()
        .filter(SoapBidanObat::no_rawat.eq(nomor))
        .delete()
        .await?;
    SoapBidanTindakan::query()
        .filter(SoapBidanTindakan::no_rawat.eq(nomor))
        .delete()
        .await?;
    SoapBidanIcd::query()
        .filter(SoapBidanIcd::no_rawat.eq(nomor))
        .delete()
        .await?;
    SoapBidanDiet::query()
        .filter(SoapBidanDiet::no_rawat.eq(nomor))
        .delete()
        .await?;
    Ok(())
}

/// Hapus rujukan (beserta revisinya), permintaan, dan data cetaknya.
async fn hapus_rujukan_permintaan(nomor: &str) -> laravel::Result<()> {
    use super::models::*;

    for rujukan in Rujukan::query().filter(Rujukan::nomor_register.eq(nomor)).get().await? {
        RujukanDetail::query()
            .filter(RujukanDetail::pelayanan_rujukan_id.eq(rujukan.id))
            .delete()
            .await?;
        rujukan.delete().await?;
    }
    Permintaan::query()
        .filter(Permintaan::no_rawat.eq(nomor))
        .delete()
        .await?;
    PermintaanCetak::query()
        .filter(PermintaanCetak::no_rawat.eq(nomor))
        .delete()
        .await?;
    Ok(())
}

/// Hapus SO perawat, odontogram, konfirmasi berkas, kunjungan, dan setel statusnya nol.
async fn hapus_lainnya(nomor: &str) -> laravel::Result<()> {
    use super::models::*;

    SoPerawat::query()
        .filter(SoPerawat::no_rawat.eq(nomor))
        .delete()
        .await?;
    Odontogram::query()
        .filter(Odontogram::no_rawat.eq(nomor))
        .delete()
        .await?;
    for konfirmasi in SoapKonfirmasi::query()
        .filter(SoapKonfirmasi::no_rawat.eq(nomor))
        .get()
        .await?
    {
        SoapKonfirmasiFile::query()
            .filter(SoapKonfirmasiFile::konfirmasi_id.eq(konfirmasi.id))
            .delete()
            .await?;
        konfirmasi.delete().await?;
    }
    Pelayanan::query()
        .filter(Pelayanan::nomor_register.eq(nomor))
        .delete()
        .await?;
    super::status::setel_semua_nol(nomor).await?;
    Ok(())
}

/// Linimasa CPPT pasien `no_rm`: entri riwayat terbaru dahulu (lama tanpa batas; kini dibatasi
/// `BATAS_RIWAYAT` modul pasien).
pub async fn linimasa(no_rm: &str) -> laravel::Result<Vec<EntriLinimasa>> {
    use crate::modules::pasien::domain as domain_pasien;

    let histori = PasienHistory::query()
        .filter(PasienHistory::no_rm.eq(no_rm))
        .order_by(PasienHistory::created_at.desc())
        .order_by(PasienHistory::id.desc())
        .limit(domain_pasien::BATAS_RIWAYAT as u64)
        .get()
        .await?;

    Ok(histori.iter().map(EntriLinimasa::dari).collect())
}

/// Satu entri linimasa CPPT pada API timeline.
#[derive(Serialize)]
pub struct EntriLinimasa {
    pub id: String,
    pub nomor_register: String,
    pub tanggal_waktu: Option<String>,
    pub profesi: &'static str,
    pub aksi: Option<&'static str>,
    pub nama_dokter: Option<String>,
    pub nama_perawat: Option<String>,
    pub nama_klinik: Option<String>,
    pub soap_details: Vec<SoapDetailLinimasa>,
    pub history: Value,
}

/// Satu potongan SOAP pada entri linimasa.
#[derive(Serialize)]
pub struct SoapDetailLinimasa {
    pub tipe_soap: &'static str,
    pub content: String,
}

impl EntriLinimasa {
    /// Ubah satu baris riwayat menjadi entri linimasa, seperti `getCpptTimeline` lama.
    fn dari(histori: &PasienHistory) -> Self {
        let history: Value = serde_json::from_str(&histori.history).unwrap_or(Value::Null);
        let data = history.get("data").cloned().unwrap_or(Value::Null);
        let tipe = teks(&history, "type").unwrap_or_default();
        let (jenis, aksi) = uraikan_tipe(&tipe);
        let nomor_register = teks(&history, "no_rawat")
            .or_else(|| teks(&data, "no_rawat"))
            .unwrap_or_else(|| "-".to_owned());

        Self {
            id: format!("{}{}", awalan_id(&jenis), histori.id),
            nomor_register,
            tanggal_waktu: histori.created_at.map(|waktu| waktu.to_string()),
            profesi: profesi(&jenis),
            aksi,
            nama_dokter: teks(&history, "dokter_name").or_else(|| teks(&data, "dokter_name")),
            nama_perawat: teks(&history, "perawat_name").or_else(|| teks(&data, "perawat_name")),
            nama_klinik: teks(&history, "klinik_name").or_else(|| teks(&data, "klinik_name")),
            soap_details: potongan_soap(&jenis, &data),
            history,
        }
    }
}

/// Baca teks `kunci` dari dokumen, hanya bila isinya teks yang tidak kosong.
fn teks(dokumen: &Value, kunci: &str) -> Option<String> {
    dokumen
        .get(kunci)
        .and_then(Value::as_str)
        .filter(|isi| !isi.is_empty())
        .map(str::to_owned)
}

/// Uraikan `type` riwayat menjadi jenis dasarnya dan aksinya (`tambah`/`edit`).
fn uraikan_tipe(tipe: &str) -> (String, Option<&'static str>) {
    if let Some(dasar) = tipe.strip_suffix("_tambah") {
        return (dasar.to_owned(), Some("tambah"));
    }
    if let Some(dasar) = tipe.strip_suffix("_edit") {
        return (dasar.to_owned(), Some("edit"));
    }
    (tipe.to_owned(), None)
}

/// Awalan id entri linimasa: `soap_` untuk SOAP dokter, `so_` untuk lainnya.
fn awalan_id(jenis: &str) -> &'static str {
    if jenis == "soap_dokter" { "soap_" } else { "so_" }
}

/// Profesi yang tampil pada kartu entri: dokter untuk SOAP dokter, permintaan, dan rujukan.
fn profesi(jenis: &str) -> &'static str {
    match jenis {
        "soap_dokter" | "permintaan" | "rujukan" => "dokter",
        _ => "perawat",
    }
}

/// Potongan SOAP yang dibangun ulang dari isi riwayat, seperti halaman lama.
fn potongan_soap(jenis: &str, data: &Value) -> Vec<SoapDetailLinimasa> {
    let mut hasil = Vec::new();
    match jenis {
        "soap_dokter" | "so_perawat" => {
            let keluhan = rekap_keluhan_tertulis(data);
            if jenis == "so_perawat" {
                hasil.push(baris_soap("subjective", &keluhan.unwrap_or_else(|| "-".to_owned())));
            } else {
                let anamnesa = teks(data, "anamnesa").unwrap_or_default();
                let subjektif = if keluhan.is_some() || !anamnesa.is_empty() {
                    format!("{}\n\n{}", anamnesa, keluhan.unwrap_or_default())
                        .trim()
                        .to_owned()
                } else {
                    "-".to_owned()
                };
                hasil.push(baris_soap("subjective", &subjektif));
                hasil.push(baris_soap("assessment", &teks(data, "assesmen").unwrap_or_default()));
                hasil.push(baris_soap("plan", &teks(data, "plan").unwrap_or_default()));
            }
            hasil.push(baris_soap("objective", &tanda_vital(data)));
        }
        _ => {}
    }
    hasil
}

/// Satu baris potongan SOAP dengan konten yang tidak pernah kosong.
fn baris_soap(tipe: &'static str, isi: &str) -> SoapDetailLinimasa {
    SoapDetailLinimasa {
        tipe_soap: tipe,
        content: if isi.trim().is_empty() {
            "-".to_owned()
        } else {
            isi.to_owned()
        },
    }
}

/// Rekap keluhan `Daftar Keluhan:` dari `tableData` pada isi riwayat.
fn rekap_keluhan_tertulis(data: &Value) -> Option<String> {
    let daftar = data.get("tableData")?.get("keluhanList")?.as_array()?;
    let baris: Vec<String> = daftar
        .iter()
        .filter_map(|k| {
            let keluhan = k.get("keluhan")?.as_str()?.to_owned();
            let durasi = k.get("durasi").and_then(Value::as_str).unwrap_or_default();
            Some(format!("- {keluhan} ({durasi})"))
        })
        .collect();
    if baris.is_empty() {
        return None;
    }
    Some(format!("Daftar Keluhan:\n{}", baris.join("\n")))
}

/// Tanda vital dan temuan objektif sebagai satu teks, seperti halaman lama.
fn tanda_vital(data: &Value) -> String {
    let potongan: Vec<String> = [
        ("suhu", "Suhu", "°C"),
        ("nadi", "Nadi", "/menit"),
        ("rr", "RR", "/menit"),
        ("spo2", "SpO2", "%"),
        ("berat", "Berat", " kg"),
        ("tinggi", "Tinggi", " cm"),
        ("nilai_bmi", "BMI", ""),
        ("tensi", "Tensi", ""),
        ("alergi", "Alergi", ""),
    ]
    .iter()
    .filter_map(|(kunci, label, satuan)| teks(data, kunci).map(|isi| format!("{label}: {isi}{satuan}")))
    .collect();
    if potongan.is_empty() {
        "-".to_owned()
    } else {
        potongan.join(", ")
    }
}

/// Nama klinik identitas aplikasi (satu baris pengaturan) untuk pelengkap linimasa.
pub async fn nama_klinik() -> Option<String> {
    crate::modules::pengaturan::WebSetting::query()
        .order_by(WebSetting::id)
        .first()
        .await
        .ok()?
        .and_then(|w| w.nama)
}

/// Daftar poli KIA (kode `K` atau nama mengandung `KIA`) sebagai teks id, seperti lama.
pub async fn id_poli_kia() -> laravel::Result<Vec<String>> {
    use crate::modules::master::Poli;

    let kia = Poli::query()
        .filter(Poli::kode.eq("K") | Poli::nama.like("%KIA%"))
        .get()
        .await?;
    Ok(kia.iter().map(|p| p.id.to_string()).collect())
}

/// Pengguna dokter yang sedang login (untuk penyaring daftar SOAP).
pub async fn dokter_pengguna(pengguna: &User) -> laravel::Result<Option<Dokter>> {
    Dokter::query().filter(Dokter::user_id.eq(pengguna.id)).first().await
}
