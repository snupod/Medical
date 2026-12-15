//! Aksi laporan: antrean SIRS (susun + kirim) dan indikator hunian
//! (perilaku `LayananSirs` + `LayananRLKemkes` aplikasi lama).

use laravel::model::create;
use laravel::pagination::Paginator;
use serde::Serialize;

use crate::adaptor::waktu::sekarang;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::pelaku::Pelaku;

use super::domain::{self, AcuanIndikator, Episode, KeadaanTidur, hari_unix};
use super::models::{LaporanSirs, RlGolonganPenyakit, SirsIndikator};

/// Konversi angka hitung (f64) ke desimal kolom.
fn desimal(angka: f64) -> laravel::numeric::Decimal {
    laravel::numeric::Decimal::try_from(angka).unwrap_or_default()
}

/// Baris laporan SIRS pada prop halaman.
#[derive(Serialize)]
pub struct BarisSirs {
    pub id: i64,
    pub jenis: String,
    pub periode: String,
    pub status: String,
    pub response: Option<String>,
}

/// Masukan susun laporan SIRS.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanSusun {
    #[validate(required)]
    pub jenis: String,
    #[validate(required, max_length(7))]
    pub periode: String,
}

/// Masukan hitung indikator satu tanggal.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanIndikator {
    pub tanggal: Option<jiff::civil::Date>,
}

/// Halaman daftar antrean SIRS: laporan terbaru dan indikator terakhir.
pub async fn halaman() -> laravel::Result<(Paginator<BarisSirs>, Option<SirsIndikator>)> {
    let daftar = LaporanSirs::query()
        .order_by(LaporanSirs::id.desc())
        .paginate(25)
        .await?;
    let indikator = SirsIndikator::query()
        .order_by(SirsIndikator::tanggal.desc())
        .first()
        .await?;

    Ok((
        daftar.map(|l| BarisSirs {
            id: l.id,
            jenis: l.jenis.clone(),
            periode: l.periode.clone(),
            status: l.status.clone(),
            response: l.response.clone(),
        }),
        indikator,
    ))
}

/// Susun laporan per jenis + periode; idempoten via pembaruan baris yang sama. Jumlah tempat
/// tidur dibaca dari tempat tidur ranap modul rawat inap lewat API publiknya.
pub async fn susun(oleh: Option<i64>, input: MasukanSusun) -> Result<LaporanSirs, Galat> {
    domain::cek_susun(&input.jenis, &input.periode)?;

    let keadaan = keadaan_tidur().await?;
    let payload = serde_json::json!({
        "jenis": input.jenis,
        "periode": input.periode,
        "total_bed": keadaan.total_bed,
        "terisi": keadaan.terisi,
        "disusun_pada": sekarang().to_string(),
    });

    if let Some(mut lama) = LaporanSirs::query()
        .filter(LaporanSirs::jenis.eq(&input.jenis))
        .filter(LaporanSirs::periode.eq(&input.periode))
        .first()
        .await
        .map_err(galat_sistem)?
    {
        lama.update()
            .payload(Some(payload))
            .dibuat_oleh(oleh)
            .await
            .map_err(galat_sistem)?;
        return Ok(lama);
    }

    create!(LaporanSirs {
        jenis: input.jenis.clone(),
        periode: input.periode.clone(),
        payload: Some(payload),
        status: "draf".to_owned(),
        response: None,
        dibuat_oleh: oleh,
    })
    .await
    .map_err(galat_sistem)
}

/// Hitung ulang indikator hunian untuk satu tanggal; upsert per tanggal. Tempat tidur dan
/// episode admisi dibaca dari modul rawat inap lewat API publiknya; hari perawatan dihitung
/// dari rentang tanggal masuk-keluar seperti aplikasi lama.
pub async fn hitung_indikator(input: MasukanIndikator) -> Result<SirsIndikator, Galat> {
    let tanggal = input
        .tanggal
        .unwrap_or_else(|| crate::kernel::waktu::tanggal(sekarang()).unwrap_or_else(|_| jiff::civil::date(2026, 1, 1)));

    let tidur = keadaan_tidur().await?;
    let acuan = AcuanIndikator {
        tanggal: hari_unix(tanggal),
        awal_bulan: domain::awal_bulan_tanggal(tanggal),
    };

    let episode = kumpulan_episode(&acuan, tanggal).await?;
    let (keluar, masuk, mati) = cacah_kejadian(&episode, tanggal);
    let hasil = domain::indikator(acuan, tidur, &episode, keluar, masuk, mati);

    simpan_indikator(tanggal, &hasil).await
}

/// Episode admisi yang beririsan dengan rentang [awal bulan, tanggal acuan]; kedua batas
/// rentang itu membatasi bacaan admisi agar halaman tidak memuat seluruh tabel. Episode yang
/// sudah keluar sebelum awal bulan tidak pernah menyumbang hari perawatan maupun cacahan
/// tanggal acuan, jadi ia disaring di kueri (R-07).
async fn kumpulan_episode(acuan: &AcuanIndikator, _tanggal: jiff::civil::Date) -> Result<Vec<Episode>, Galat> {
    let batas_akhir = jiff::Timestamp::from_second((acuan.tanggal + 1) * 86_400 - 1).expect("hari unix sah");
    let batas_awal = jiff::Timestamp::from_second(acuan.awal_bulan * 86_400).expect("hari unix sah");

    let admisi = crate::modules::rawat_inap::Admisi::query()
        .filter(crate::modules::rawat_inap::Admisi::tanggal_masuk.le(batas_akhir))
        .filter(
            crate::modules::rawat_inap::Admisi::tanggal_keluar.is_null()
                | crate::modules::rawat_inap::Admisi::tanggal_keluar.ge(batas_awal),
        )
        .get()
        .await
        .map_err(galat_sistem)?;

    let mut episode: Vec<Episode> = Vec::new();
    for admisi in &admisi {
        let masuk_hari = admisi.tanggal_masuk.to_string()[..10].to_owned();
        let hari = |hari: &str| hari.parse::<jiff::civil::Date>().map(domain::hari_unix).unwrap_or(0);
        let episode_keluar = admisi
            .tanggal_keluar
            .map(|t| hari(&t.to_string()[..10]))
            .filter(|hari| *hari >= acuan.awal_bulan);
        episode.push(Episode {
            masuk: hari(&masuk_hari),
            keluar: episode_keluar,
            meninggal: admisi.cara_keluar.as_deref() == Some("meninggal"),
        });
    }

    Ok(episode)
}

/// Cacah admisi yang keluar (dan meninggal), masuk pada tanggal acuan.
fn cacah_kejadian(episode: &[Episode], tanggal: jiff::civil::Date) -> (i64, i64, i64) {
    let mut keluar = 0;
    let mut masuk = 0;
    let mut mati = 0;
    for e in episode {
        let keluar_hari = e
            .keluar
            .map(|hari| jiff::civil::date(1970, 1, 1).checked_add(jiff::Span::new().days(hari as i32)))
            .transpose()
            .ok()
            .flatten();
        if keluar_hari == Some(tanggal) {
            keluar += 1;
            if e.meninggal {
                mati += 1;
            }
        }
        let masuk_hari = jiff::civil::date(1970, 1, 1)
            .checked_add(jiff::Span::new().days(e.masuk as i32))
            .ok();
        if masuk_hari == Some(tanggal) {
            masuk += 1;
        }
    }

    (keluar, masuk, mati)
}

/// Simpan hasil indikator ke baris tanggal yang sama (idempoten), bukan duplikat.
async fn simpan_indikator(tanggal: jiff::civil::Date, hasil: &domain::Indikator) -> Result<SirsIndikator, Galat> {
    let lama = SirsIndikator::query()
        .filter(SirsIndikator::tanggal.eq(tanggal))
        .first()
        .await
        .map_err(galat_sistem)?;

    if let Some(mut lama) = lama {
        lama.update()
            .total_bed(hasil.total_bed as i32)
            .terisi(hasil.terisi as i32)
            .bor(Some(desimal(hasil.bor)))
            .alos(Some(desimal(hasil.alos)))
            .toi(Some(desimal(hasil.toi)))
            .bto(Some(desimal(hasil.bto)))
            .await
            .map_err(galat_sistem)?;
        return Ok(lama);
    }

    create!(SirsIndikator {
        tanggal,
        total_bed: hasil.total_bed as i32,
        terisi: hasil.terisi as i32,
        masuk: hasil.masuk as i32,
        keluar: hasil.keluar as i32,
        mati: hasil.mati as i32,
        bor: Some(desimal(hasil.bor)),
        alos: Some(desimal(hasil.alos)),
        toi: Some(desimal(hasil.toi)),
        bto: Some(desimal(hasil.bto)),
    })
    .await
    .map_err(galat_sistem)
}
/// Antrekan kirim laporan; idempoten bila sudah terkirim. Tanpa konfigurasi
/// `KEMKES_SIRS_URL` kirim berhenti pada status menunggu seperti aplikasi lama.
pub async fn kirim(pelaku: Option<&Pelaku>, laporan: LaporanSirs) -> Result<LaporanSirs, Galat> {
    if laporan.status == "terkirim" {
        return Ok(laporan);
    }
    let laporan = tandai_menunggu(laporan).await?;

    let url = std::env::var("KEMKES_SIRS_URL").unwrap_or_default();
    if url.trim().is_empty() {
        return tandai_transport_belum(laporan).await;
    }
    let Some(payload) = laporan.payload.clone() else {
        return Err(galat_aturan("Laporan tanpa payload tidak dapat dikirim."));
    };

    let (kode_http, isi) = kirim_ke_sirs(pelaku, &url, &payload).await;
    simpan_hasil_kirim(laporan, kode_http, isi).await
}

/// Tandai laporan menunggu sebelum pengiriman dicoba.
async fn tandai_menunggu(mut laporan: LaporanSirs) -> Result<LaporanSirs, Galat> {
    laporan
        .update()
        .status("menunggu".to_owned())
        .await
        .map_err(galat_sistem)?;
    Ok(laporan)
}

/// Tandai laporan menunggu dengan catatan transport belum dikonfigurasi, lalu muat ulang.
async fn tandai_transport_belum(mut laporan: LaporanSirs) -> Result<LaporanSirs, Galat> {
    laporan
        .update()
        .status("menunggu".to_owned())
        .response(Some("transport belum dikonfigurasi".to_owned()))
        .await
        .map_err(galat_sistem)?;
    muat_laporan(laporan.id).await
}

/// Muat ulang laporan yang baru saja diubah; barisnya wajib masih ada.
async fn muat_laporan(id: i64) -> Result<LaporanSirs, Galat> {
    Ok(LaporanSirs::query()
        .filter(LaporanSirs::id.eq(id))
        .first()
        .await
        .map_err(galat_sistem)?
        .expect("laporan ada"))
}

/// POST payload ke SIRS lalu catat jejaknya; kembalikan kode dan isi jawaban.
async fn kirim_ke_sirs(pelaku: Option<&Pelaku>, url: &str, payload: &serde_json::Value) -> (u32, serde_json::Value) {
    let mulai = std::time::Instant::now();
    let jawaban = laravel::http::client::post(url).accept_json().json(payload).await;
    let durasi = mulai.elapsed().as_millis() as u64;
    let (kode_http, isi) = match jawaban {
        Ok(jawaban) => {
            let kode = jawaban.status().as_u16() as u32;
            let isi = jawaban.json::<serde_json::Value>().unwrap_or(serde_json::Value::Null);
            (kode, isi)
        }
        Err(galat) => (0, serde_json::json!({ "galat_transport": galat.to_string() })),
    };
    crate::modules::bridging::jejak::catat(
        pelaku,
        "sirs",
        url,
        "POST",
        None,
        Some(payload.clone()),
        Some(isi.clone()),
        Some(kode_http),
        Some(durasi),
    )
    .await;

    (kode_http, isi)
}

/// Simpan status hasil kirim (200/201 terkirim, selain itu gagal) lalu muat ulang laporan.
async fn simpan_hasil_kirim(
    mut laporan: LaporanSirs,
    kode_http: u32,
    isi: serde_json::Value,
) -> Result<LaporanSirs, Galat> {
    let status = if kode_http == 200 || kode_http == 201 {
        "terkirim"
    } else {
        "gagal"
    };
    laporan
        .update()
        .status(status.to_owned())
        .response(Some(isi.to_string()))
        .await
        .map_err(galat_sistem)?;
    muat_laporan(laporan.id).await
}

/// Laporan SIRS dari id-nya.
pub async fn baca(laporan_id: i64) -> Result<LaporanSirs, Galat> {
    LaporanSirs::query()
        .filter(LaporanSirs::id.eq(laporan_id))
        .first()
        .await
        .map_err(galat_sistem)?
        .ok_or_else(|| galat_aturan("Laporan SIRS tidak ditemukan."))
}

/// Ekspor satu laporan SIRS sebagai CSV: berkasnya dinamai jenis dan periodenya, isinya satu
/// baris data laporan itu (header Indonesia, pemisah `;` untuk Excel lokal). Kunci payload di
/// luar kolom baku ikut sebagai kolom tambahan urut abjad, supaya RL1–RL5 berbagi satu bentuk.
pub async fn ekspor(laporan_id: i64) -> Result<(String, String), Galat> {
    let laporan = LaporanSirs::query()
        .filter(LaporanSirs::id.eq(laporan_id))
        .first()
        .await
        .map_err(galat_sistem)?
        .ok_or_else(|| Galat::baru(JenisGalat::TidakAda, "Laporan SIRS tidak ditemukan.".to_owned()))?;

    Ok((
        format!("sirs-{}-{}.csv", laporan.jenis, laporan.periode),
        csv_laporan(&laporan),
    ))
}

/// Susun isi CSV satu laporan SIRS dengan BOM UTF-8 agar Excel membaca aksennya dengan benar.
fn csv_laporan(laporan: &LaporanSirs) -> String {
    const DIKENAL: [&str; 5] = ["jenis", "periode", "total_bed", "terisi", "disusun_pada"];
    let payload = laporan.payload.clone().unwrap_or_else(|| serde_json::json!({}));
    let mut ekstra: Vec<String> = payload
        .as_object()
        .map(|objek| {
            objek
                .keys()
                .filter(|kunci| !DIKENAL.contains(&kunci.as_str()))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    ekstra.sort();

    let ambil = |kunci: &str| payload.get(kunci).map(nilai_json).unwrap_or_default();
    let mut kepala: Vec<String> = ["Jenis", "Periode", "Status", "Total Bed", "Terisi", "Disusun Pada"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    kepala.extend(ekstra.iter().cloned());
    kepala.extend(
        ["Dibuat Oleh", "Dibuat Pada", "Diperbarui Pada", "Respons"]
            .iter()
            .map(|s| s.to_string()),
    );

    let mut baris: Vec<String> = vec![
        laporan.jenis.clone(),
        laporan.periode.clone(),
        laporan.status.clone(),
        ambil("total_bed"),
        ambil("terisi"),
        ambil("disusun_pada"),
    ];
    baris.extend(ekstra.iter().map(|kunci| ambil(kunci)));
    baris.push(laporan.dibuat_oleh.map(|id| id.to_string()).unwrap_or_default());
    baris.push(laporan.created_at.map(|t| t.to_string()).unwrap_or_default());
    baris.push(laporan.updated_at.map(|t| t.to_string()).unwrap_or_default());
    baris.push(laporan.response.clone().unwrap_or_default());

    let susun_baris = |sel: Vec<String>| sel.iter().map(|s| sel_csv(s)).collect::<Vec<_>>().join(";");
    format!("\u{FEFF}{}\n{}\n", susun_baris(kepala), susun_baris(baris))
}

/// Satu sel CSV: dikutip bila memuat pemisah, kutip, atau baris baru.
fn sel_csv(teks: &str) -> String {
    if teks.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", teks.replace('"', "\"\""))
    } else {
        teks.to_owned()
    }
}

/// Nilai JSON sebagai teks sel CSV; objek dan larik ditulis sebagai JSON ringkas.
fn nilai_json(nilai: &serde_json::Value) -> String {
    match nilai {
        serde_json::Value::Null => String::new(),
        serde_json::Value::String(teks) => teks.clone(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(angka) => angka.to_string(),
        kompleks @ (serde_json::Value::Array(_) | serde_json::Value::Object(_)) => kompleks.to_string(),
    }
}

/// Katalog RL golongan penyakit satu formulir, urut nomor daftarnya.
/// TODO(wiring): halaman formulir RL 1-5 belum diporting; aksinya menyusul dipasang.
#[allow(dead_code)]
pub async fn katalog(form: &str) -> laravel::Result<Vec<RlGolonganPenyakit>> {
    RlGolonganPenyakit::query()
        .filter(RlGolonganPenyakit::form.eq(form))
        .order_by(RlGolonganPenyakit::urut)
        .limit(200)
        .get()
        .await
}

/// Keadaan tempat tidur ranap dari modul rawat inap: total dan yang berstatus terisi.
async fn keadaan_tidur() -> Result<KeadaanTidur, Galat> {
    type Tidur = crate::modules::rawat_inap::TempatTidur;
    let total_bed = Tidur::query().count().await.map_err(galat_sistem)? as i64;
    let terisi = Tidur::query()
        .filter(Tidur::status.eq("terisi"))
        .count()
        .await
        .map_err(galat_sistem)? as i64;

    Ok(KeadaanTidur { total_bed, terisi })
}

fn galat_aturan(pesan: &str) -> Galat {
    Galat::baru(JenisGalat::AturanBisnis, pesan.to_owned())
}

fn galat_sistem(galat: laravel::Error) -> Galat {
    Galat::baru(JenisGalat::Sistem, galat.to_string())
}
