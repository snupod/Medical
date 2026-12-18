//! Aksi modul `rawat_inap`: admisi dan pemulangan, mutasi ruang, papan tempat tidur beserta
//! kohirkan dan lepas, tarif kamar, dan perekaman rekonsiliasi lewat kontraknya. Dua invarian
//! yang ditegakkan: satu tempat tidur hanya ditempati satu admisi berstatus `dirawat`, dan
//! pemulangan selalu membebaskan tempat tidurnya.

use std::collections::BTreeMap;

use jiff::civil::Date;
use laravel::db;
use laravel::model::{Relation, create, update};
use laravel::numeric::Decimal;
use serde::Serialize;
use serde_json::{Value, json};

use crate::adaptor::galat::ke_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::pendaftaran::Pendaftaran;
use crate::modules::sdm_payroll::Dokter;

use super::domain::{self, CaraKeluar};
use super::kontrak::{ObatRekonsiliasi, PerekamRekonsiliasi};
use super::models::{Admisi, Kamar, MutasiRuang, PermintaanTempatTidur, Rencana, Ruangan, TarifKamar, TempatTidur};

// ---- Admisi dan pemulangan ----

/// Admisi baru: tempati tempat tidurnya secara atomik, lalu catat episode rawatnya.
pub async fn masuk(
    pendaftaran: &Pendaftaran,
    tempat_tidur_id: i64,
    dokter_id: Option<i64>,
    kelas: Option<i64>,
    tanggal_masuk: Option<jiff::Timestamp>,
    oleh: i64,
) -> laravel::Result<Admisi> {
    let tempat = TempatTidur::find_or_fail(tempat_tidur_id).await?;
    let kamar_kelas = tempat.kamar.try_loaded().map(|k| k.kelas);

    // Pembaruan bersyarat: dua petugas yang memilih tempat tidur yang sama hanya satu berhasil.
    let terisi = db::query!(
        "UPDATE rawat_inap_tempat_tidurs SET status = 'terisi'
         WHERE id = {tempat_tidur_id} AND status = 'kosong'"
    )
    .update()
    .await
    .map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    if terisi == 0 {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::AturanBisnis,
            domain::TEMPAT_TIDUR_TIDAK_KOSONG,
        )));
    }

    create!(Admisi {
        pendaftaran_id: pendaftaran.id,
        pasien_id: pendaftaran.pasien_id,
        dokter_id,
        rawat_inap_tempat_tidur_id: Some(tempat.id),
        kelas: kelas.or(kamar_kelas),
        tanggal_masuk: tanggal_masuk.unwrap_or_else(|| laravel::now().timestamp()),
        tanggal_keluar: None,
        cara_keluar: None,
        kondisi_keluar: None,
        status: "dirawat".to_owned(),
        dibuat_oleh: Some(oleh),
        dipulangkan_oleh: None,
    })
    .await
}

/// Pulangkan pasien: catat keluarnya lalu bebaskan tempat tidurnya.
pub async fn pulangkan(
    mut admisi: Admisi,
    cara: CaraKeluar,
    kondisi_keluar: Option<String>,
    tanggal_keluar: Option<jiff::Timestamp>,
    oleh: i64,
) -> laravel::Result<Admisi> {
    if admisi.status != "dirawat" {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::AturanBisnis,
            domain::SUDAH_DIPULANGKAN,
        )));
    }

    admisi
        .update()
        .tanggal_keluar(Some(tanggal_keluar.unwrap_or_else(crate::adaptor::waktu::sekarang)))
        .cara_keluar(Some(cara.nilai().to_owned()))
        .kondisi_keluar(kondisi_keluar)
        .status("pulang".to_owned())
        .dipulangkan_oleh(Some(oleh))
        .await?;

    bebaskan(admisi.rawat_inap_tempat_tidur_id).await?;

    Ok(admisi)
}

/// Batalkan pemulangan: kembalikan pasien ke status dirawat dan tempati kembali tempat tidurnya.
pub async fn batal_pulang(mut admisi: Admisi) -> laravel::Result<Admisi> {
    if admisi.status != "pulang" {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::AturanBisnis,
            domain::BELUM_DIPULANGKAN,
        )));
    }

    if let Some(tempat_id) = admisi.rawat_inap_tempat_tidur_id {
        let terisi = db::query!(
            "UPDATE rawat_inap_tempat_tidurs SET status = 'terisi'
             WHERE id = {tempat_id} AND status = 'kosong'"
        )
        .update()
        .await?;
        if terisi == 0 {
            return Err(ke_galat_framework(Galat::baru(
                JenisGalat::AturanBisnis,
                domain::TEMPAT_TIDUR_TIDAK_KOSONG,
            )));
        }
    }

    admisi
        .update()
        .tanggal_keluar(None::<jiff::Timestamp>)
        .cara_keluar(None::<String>)
        .kondisi_keluar(None::<String>)
        .status("dirawat".to_owned())
        .dipulangkan_oleh(None::<i64>)
        .await?;

    Ok(admisi)
}

/// Bebaskan tempat tidur yang berstatus terisi.
async fn bebaskan(tempat_id: Option<i64>) -> laravel::Result<()> {
    let Some(tempat_id) = tempat_id else { return Ok(()) };

    db::query!(
        "UPDATE rawat_inap_tempat_tidurs SET status = 'kosong'
         WHERE id = {tempat_id} AND status = 'terisi'"
    )
    .update()
    .await?;

    Ok(())
}

/// Halaman admisi: yang sedang dirawat, riwayat pemulangan, papan tempat tidur kosong, dan
/// kunjungan yang belum diadmisi.
pub async fn halaman_admisi() -> laravel::Result<Value> {
    let dirawat = Admisi::query()
        .with((Admisi::pasien, Admisi::tempat_tidur, Admisi::dokter))
        .filter(Admisi::status.eq("dirawat".to_owned()))
        .order_by(Admisi::tanggal_masuk.desc())
        .order_by(Admisi::id.desc())
        .get()
        .await?;
    let riwayat: Vec<Admisi> = Admisi::query()
        .with((Admisi::pasien, Admisi::tempat_tidur))
        .filter(Admisi::status.eq("pulang".to_owned()))
        .order_by(Admisi::tanggal_keluar.desc())
        .order_by(Admisi::id.desc())
        .limit(25)
        .get()
        .await?;

    // Kunjungan yang belum punya admisi berstatus dirawat, terbaru dahulu.
    let yang_dirawat: Vec<i64> = dirawat.iter().map(|a| a.pendaftaran_id).collect();
    let kunjungans = kunjungan_belum_dirawat(&yang_dirawat).await?;

    let kosong = daftar_kosong().await?;

    let daftar_dokter: Vec<Value> = Dokter::query()
        .order_by(Dokter::nama)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|d| json!({ "id": d.id, "nama": d.nama }))
        .collect();

    Ok(json!({
        "dirawat": dirawat.iter().map(seri_admisi).collect::<Vec<Value>>(),
        "riwayat": riwayat.iter().map(seri_admisi).collect::<Vec<Value>>(),
        "kosong": kosong,
        "kunjungans": kunjungans,
        "dokters": daftar_dokter,
        "caraKeluar": domain::CaraKeluar::daftar(),
    }))
}

/// Kunjungan terbaru yang pendaftaran_id-nya belum ada pada admisi berjalan.
async fn kunjungan_belum_dirawat(yang_dirawat: &[i64]) -> laravel::Result<Vec<Value>> {
    Ok(Pendaftaran::query()
        .with(Pendaftaran::pasien)
        .order_by(Pendaftaran::id.desc())
        .limit(50)
        .get()
        .await?
        .iter()
        .filter(|p| !yang_dirawat.contains(&p.id))
        .map(|p| {
            json!({
                "id": p.id,
                "nomor_register": p.nomor_register,
                "pasien_id": p.pasien_id,
                "tanggal_kujungan": p.tanggal_kujungan,
                "pasien": (*p.pasien).as_ref().map(|pasien| json!({
                    "id": pasien.id, "nama": pasien.nama, "no_rm": pasien.no_rm,
                })),
            })
        })
        .collect())
}

fn seri_admisi(a: &Admisi) -> Value {
    json!({
        "id": a.id,
        "pendaftaran_id": a.pendaftaran_id,
        "pasien": (*a.pasien).as_ref().map(|p| json!({
            "id": p.id, "nama": p.nama, "no_rm": p.no_rm,
        })),
        "dokter": a
            .dokter
            .try_loaded()
            .and_then(Option::as_ref)
            .map(|d| json!({ "id": d.id, "nama": d.nama })),
        "tempatTidur": a
            .tempat_tidur
            .try_loaded()
            .and_then(Option::as_ref)
            .map(|t| json!({
                "id": t.id, "nama_tempat_tidur": t.nama_tempat_tidur,
            })),
        "kelas": a.kelas,
        "tanggal_masuk": a.tanggal_masuk,
        "tanggal_keluar": a.tanggal_keluar,
        "cara_keluar": a.cara_keluar,
        "kondisi_keluar": a.kondisi_keluar,
        "status": a.status,
    })
}

// ---- Papan tempat tidur ----

/// Satu tempat tidur kosong di papan: lokasinya beserta tarif hariannya.
#[derive(Clone, Debug, Serialize)]
pub struct Kosong {
    pub id: i64,
    pub nama_tempat_tidur: String,
    pub tarif_harian: Option<f64>,
    pub nama_kamar: String,
    pub kelas: i64,
    pub nama_ruangan: String,
    pub jenis_ruang: String,
}

/// Daftar tempat tidur kosong, urut ruangan, kamar, lalu tempat tidurnya.
pub async fn daftar_kosong() -> laravel::Result<Vec<Kosong>> {
    let baris: Vec<(TempatTidur, Kamar, Ruangan)> = TempatTidur::query()
        .with(TempatTidur::kamar.with(Kamar::ruangan))
        .filter(TempatTidur::status.eq("kosong".to_owned()))
        .get()
        .await?
        .into_iter()
        .filter_map(|t| {
            let kamar = t.kamar.try_loaded()?.clone();
            let ruangan = kamar.ruangan.try_loaded()?.clone();
            Some((t, kamar, ruangan))
        })
        .filter(|(_, _kamar, ruangan)| ruangan.aktif)
        .collect();

    let mut daftar: Vec<Kosong> = baris
        .into_iter()
        .map(|(t, kamar, ruangan)| Kosong {
            id: t.id,
            nama_tempat_tidur: t.nama_tempat_tidur,
            tarif_harian: t.tarif_harian.as_ref().and_then(|v| v.to_f64()),
            nama_kamar: kamar.nama_kamar.clone(),
            kelas: kamar.kelas,
            nama_ruangan: ruangan.nama.clone(),
            jenis_ruang: ruangan.jenis_ruang.clone(),
        })
        .collect();

    daftar.sort_by(|a, b| {
        a.nama_ruangan
            .cmp(&b.nama_ruangan)
            .then_with(|| a.nama_kamar.cmp(&b.nama_kamar))
            .then_with(|| a.nama_tempat_tidur.cmp(&b.nama_tempat_tidur))
    });

    Ok(daftar)
}

/// Jumlah tempat tidur kosong per jenis ruang, untuk papan.
pub async fn jumlah_per_jenis() -> laravel::Result<BTreeMap<String, i64>> {
    let mut hasil: BTreeMap<String, i64> = BTreeMap::new();
    for k in daftar_kosong().await? {
        *hasil.entry(k.jenis_ruang).or_default() += 1;
    }

    Ok(hasil)
}

/// Banyaknya tempat tidur kosong.
pub async fn hitung_kosong() -> laravel::Result<i64> {
    let jumlah: Option<i64> = db::query!("SELECT COUNT(*) FROM rawat_inap_tempat_tidurs WHERE status = 'kosong'")
        .scalar()
        .await?;

    Ok(jumlah.unwrap_or(0))
}

/// Halaman tempat tidur: papan kosong, jumlah per jenis, dan permintaan yang menunggu.
pub async fn halaman_tempat_tidur() -> laravel::Result<Value> {
    // Permintaan yang masih kosong atau sudah dipenuhi, diurut prioritasnya lalu urutan datangnya.
    let permintaan = PermintaanTempatTidur::query()
        .with(PermintaanTempatTidur::pasien)
        .filter(db::any([
            PermintaanTempatTidur::status.eq("kosong".to_owned()),
            PermintaanTempatTidur::status.eq("dipenuhi".to_owned()),
        ]))
        .order_by(PermintaanTempatTidur::prioritas.desc())
        .order_by(PermintaanTempatTidur::id)
        .limit(50)
        .get()
        .await?;

    let baris: Vec<Value> = permintaan
        .iter()
        .map(|p| {
            json!({
                "id": p.id,
                "kelas_direncanakan": p.kelas_direncanakan,
                "kelas_alternatif": p.kelas_alternatif,
                "prioritas": p.prioritas,
                "status": p.status,
                "tempat_tidur_id": p.tempat_tidur_id,
                "nama_pasien": (*p.pasien).as_ref().map(|pasien| pasien.nama.clone()),
            })
        })
        .collect();

    Ok(json!({
        "kosong": daftar_kosong().await?,
        "jumlahPerJenis": jumlah_per_jenis().await?,
        "totalKosong": hitung_kosong().await?,
        "permintaan": baris,
    }))
}

/// Kohirkan tempat tidur ke permintaan: kedua perubahan bersyarat, sehingga dua operator yang
/// memilih tidur yang sama hanya satu yang berhasil.
pub async fn kohirkan(permintaan_id: i64, tempat_tidur_id: i64) -> laravel::Result<i64> {
    let terisi = db::query!(
        "UPDATE rawat_inap_tempat_tidurs SET status = 'terisi'
         WHERE id = {tempat_tidur_id} AND status = 'kosong'"
    )
    .update()
    .await?;
    if terisi == 0 {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::AturanBisnis,
            domain::TEMPAT_TIDUR_TIDAK_KOSONG,
        )));
    }

    let terupdate = db::query!(
        "UPDATE rawat_inap_permintaan_tempat_tidurs SET status = 'dipenuhi', tempat_tidur_id = {tempat_tidur_id}
         WHERE id = {permintaan_id} AND status = 'kosong'"
    )
    .update()
    .await?;
    if terupdate == 0 {
        // Lepaskan tempat yang sudah dibitkan agar tidak hilang.
        db::query!("UPDATE rawat_inap_tempat_tidurs SET status = 'kosong' WHERE id = {tempat_tidur_id}")
            .update()
            .await?;

        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::AturanBisnis,
            domain::PERMINTAAN_SUDAH_TEPAT,
        )));
    }

    Ok(tempat_tidur_id)
}

/// Lepaskan tempat tidur dari permintaan: permintaan kembali kosong, tidur kembali kosong.
pub async fn lepas(permintaan_id: i64, alasan: &str) -> laravel::Result<()> {
    if alasan.trim().is_empty() {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::AturanBisnis,
            domain::ALASAN_WAJIB,
        )));
    }

    let permintaan: Option<PermintaanTempatTidur> = PermintaanTempatTidur::query()
        .filter(PermintaanTempatTidur::id.eq(permintaan_id))
        .filter(PermintaanTempatTidur::status.eq("dipenuhi".to_owned()))
        .first()
        .await?;
    let Some(permintaan) = permintaan else {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::AturanBisnis,
            domain::PERMINTAAN_TIDAK_DIPENUHI,
        )));
    };

    bebaskan(permintaan.tempat_tidur_id).await?;

    db::query!(
        "UPDATE rawat_inap_permintaan_tempat_tidurs SET status = 'kosong', tempat_tidur_id = NULL
         WHERE id = {permintaan_id} AND status = 'dipenuhi'"
    )
    .update()
    .await?;

    Ok(())
}

// ---- Rencana klinis ----

/// Isi form rencana klinis rawat inap.
#[derive(Clone, Debug)]
pub struct IsiRencana {
    pub pendaftaran_id: i64,
    pub pasien_id: Option<i64>,
    pub dokter_id: Option<i64>,
    pub jenis_ruang: Option<String>,
    pub tanggal: Date,
    pub indikasi: String,
}

/// Simpan rencana klinis dokter atas satu pendaftaran; status awal selalu `proses`. Pasien
/// diturunkan dari pendaftaran bila tidak dikirim; pasien kiriman yang berbeda ditolak.
pub async fn simpan_rencana(data: IsiRencana, oleh: i64) -> laravel::Result<Rencana> {
    let indikasi = data.indikasi.trim().to_owned();
    if indikasi.is_empty() {
        return Err(galat_bisnis(domain::RENCANA_INDIKASI_KOSONG));
    }

    let pendaftaran = Pendaftaran::find_or_fail(data.pendaftaran_id).await?;
    let pasien_id = match (pendaftaran.pasien_id, data.pasien_id) {
        (Some(tercatat), Some(diminta)) if tercatat != diminta => {
            return Err(galat_bisnis(domain::RENCANA_PASIEN_TIDAK_COCOK));
        }
        (tercatat, diminta) => tercatat.or(diminta),
    };

    create!(Rencana {
        pendaftaran_id: data.pendaftaran_id,
        pasien_id,
        dokter_id: data.dokter_id,
        jenis_ruang: data.jenis_ruang,
        tanggal: data.tanggal,
        indikasi,
        status: "proses".to_owned(),
        dibuat_oleh: Some(oleh),
    })
    .await
}

// ---- Mutasi ruang ----

/// Halaman mutasi: daftar mutasi terpaginasi dan pilihan kamar.
pub async fn halaman_mutasi() -> laravel::Result<Value> {
    let daftar = MutasiRuang::query()
        .with((MutasiRuang::kamar_asal_baris, MutasiRuang::kamar_tujuan_baris))
        .order_by(MutasiRuang::id.desc())
        .paginate(25)
        .await?;
    let halaman = daftar.map(|m| {
        json!({
            "id": m.id,
            "pendaftaran_id": m.pendaftaran_id,
            "pasien_id": m.pasien_id,
            "kamar_asal": m.kamar_asal,
            "kamar_tujuan": m.kamar_tujuan,
            "kelas_asal": m.kelas_asal,
            "kelas_tujuan": m.kelas_tujuan,
            "tanggal": m.tanggal,
            "alasan": m.alasan,
            "kamarAsal": (*m.kamar_asal_baris).as_ref().map(|k| json!({ "id": k.id, "nama_kamar": k.nama_kamar })),
            "kamarTujuan": (*m.kamar_tujuan_baris).as_ref().map(|k| json!({ "id": k.id, "nama_kamar": k.nama_kamar })),
        })
    });

    let kamars: Vec<Value> = Kamar::query()
        .order_by(Kamar::nama_kamar)
        .order_by(Kamar::id)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|k| json!({ "id": k.id, "nama_kamar": k.nama_kamar, "kelas": k.kelas }))
        .collect();

    Ok(json!({
        "daftar": halaman,
        "kamars": kamars,
    }))
}

/// Catat mutasi ruang: nama kamar diambil dari master bila idnya dikirim, teks manual hanya
/// untuk kamar tanpa data lokal.
pub async fn catat_mutasi(data: IsiMutasi, oleh: i64) -> laravel::Result<MutasiRuang> {
    if data.kamar_asal_id.is_some() && data.kamar_asal_id == data.kamar_tujuan_id {
        return Err(ke_galat_framework(domain::galat_kamar_sama()));
    }

    let nama = |id: Option<i64>| async move {
        match id {
            Some(id) => Ok::<_, laravel::Error>(Some(Kamar::find_or_fail(id).await?.nama_kamar)),
            None => Ok(None),
        }
    };
    let kamar_asal = nama(data.kamar_asal_id).await?;
    let kamar_tujuan = match nama(data.kamar_tujuan_id).await? {
        Some(nama) => nama,
        None => data.kamar_tujuan.clone().unwrap_or_default().trim().to_owned(),
    };

    if kamar_tujuan.is_empty() {
        return Err(ke_galat_framework(domain::galat_tujuan_kosong()));
    }
    if kamar_asal.as_deref() == Some(kamar_tujuan.as_str()) {
        return Err(ke_galat_framework(domain::galat_kamar_sama()));
    }

    create!(MutasiRuang {
        pendaftaran_id: data.pendaftaran_id,
        pasien_id: data.pasien_id,
        kamar_asal_id: data.kamar_asal_id,
        kamar_tujuan_id: data.kamar_tujuan_id,
        kamar_asal: kamar_asal.or(data.kamar_asal),
        kamar_tujuan,
        kelas_asal: data.kelas_asal,
        kelas_tujuan: data.kelas_tujuan,
        tanggal: data.tanggal,
        alasan: data.alasan,
        dibuat_oleh: Some(oleh),
    })
    .await
}

/// Isi form mutasi ruang.
#[derive(Clone, Debug, Default)]
pub struct IsiMutasi {
    pub pendaftaran_id: Option<i64>,
    pub pasien_id: Option<i64>,
    pub kamar_asal_id: Option<i64>,
    pub kamar_tujuan_id: Option<i64>,
    pub kamar_asal: Option<String>,
    pub kamar_tujuan: Option<String>,
    pub kelas_asal: Option<String>,
    pub kelas_tujuan: Option<String>,
    pub tanggal: Date,
    pub alasan: Option<String>,
}

// ---- Tarif kamar ----

/// Halaman tarif kamar: daftar terpaginasi dan pilihan ruangan aktif.
pub async fn halaman_tarif() -> laravel::Result<Value> {
    let daftar = TarifKamar::query()
        .with(TarifKamar::ruang)
        .order_by(TarifKamar::id.desc())
        .paginate(25)
        .await?;
    let halaman = daftar.map(|t| {
        json!({
            "id": t.id,
            "ruang_id": t.ruang_id,
            "kode_kamar": t.kode_kamar,
            "nama_ruang": t.nama_ruang,
            "kelas": t.kelas,
            "tarif_per_hari": t.tarif_per_hari.to_f64().unwrap_or(0.0),
            "aktif": t.aktif,
            "ruang": (*t.ruang).as_ref().map(|r| json!({ "id": r.id, "kode": r.kode, "nama": r.nama })),
        })
    });

    let ruangans: Vec<Value> = Ruangan::query()
        .filter(Ruangan::aktif.eq(true))
        .order_by(Ruangan::nama)
        .order_by(Ruangan::id)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|r| json!({ "id": r.id, "kode": r.kode, "nama": r.nama }))
        .collect();

    Ok(json!({
        "daftar": halaman,
        "ruangans": ruangans,
    }))
}

/// Isi form tarif kamar.
#[derive(Clone, Debug)]
pub struct IsiTarif {
    pub ruang_id: Option<i64>,
    pub kode_kamar: Option<String>,
    pub nama_ruang: String,
    pub kelas: String,
    pub tarif_per_hari: f64,
    pub aktif: Option<bool>,
}

/// Simpan tarif secara idempoten pada kunci ruang dan kelas; nama ruang diisi dari master bila
/// id ruangnya dikirim.
pub async fn simpan_tarif(mut data: IsiTarif) -> laravel::Result<()> {
    if let Some(ruang_id) = data.ruang_id {
        data.nama_ruang = Ruangan::find_or_fail(ruang_id).await?.nama;
    }

    // Idempoten: perbarui baris pasangan ruang-kelas yang sama, bila tidak ada buat baru.
    let ada: Option<TarifKamar> = TarifKamar::query()
        .filter(TarifKamar::nama_ruang.eq(data.nama_ruang.clone()))
        .filter(TarifKamar::kelas.eq(data.kelas.clone()))
        .first()
        .await?;

    match ada {
        Some(mut tarif) => {
            tarif
                .update()
                .ruang_id(data.ruang_id)
                .kode_kamar(data.kode_kamar.clone())
                .tarif_per_hari(Decimal::try_from(data.tarif_per_hari).unwrap_or_default())
                .aktif(data.aktif.unwrap_or(true))
                .await?;
        }
        None => {
            create!(TarifKamar {
                ruang_id: data.ruang_id,
                kode_kamar: data.kode_kamar.clone(),
                nama_ruang: data.nama_ruang.clone(),
                kelas: data.kelas.clone(),
                tarif_per_hari: Decimal::try_from(data.tarif_per_hari).unwrap_or_default(),
                aktif: data.aktif.unwrap_or(true),
            })
            .await?;
        }
    }

    Ok(())
}

/// Perbarui tarif kamar tertentu.
pub async fn ubah_tarif(id: i64, mut data: IsiTarif) -> laravel::Result<()> {
    if let Some(ruang_id) = data.ruang_id {
        data.nama_ruang = Ruangan::find_or_fail(ruang_id).await?.nama;
    }

    let mut tarif = TarifKamar::find_or_fail(id).await?;
    let aktif_lama = tarif.aktif;
    update!(tarif {
        ruang_id: data.ruang_id,
        kode_kamar: data.kode_kamar.clone(),
        nama_ruang: data.nama_ruang.clone(),
        kelas: data.kelas.clone(),
        tarif_per_hari: Decimal::try_from(data.tarif_per_hari).unwrap_or_default(),
        aktif: data.aktif.unwrap_or(aktif_lama),
    })
    .await?;

    Ok(())
}

/// Hapus tarif kamar.
pub async fn hapus_tarif(id: i64) -> laravel::Result<()> {
    TarifKamar::find_or_fail(id).await?.delete().await?;

    Ok(())
}

// ---- Rekonsiliasi obat ----

/// Halaman rekonsiliasi: baris rekonsiliasi dari penyedianya dan pilihan kunjungan.
pub async fn halaman_rekonsiliasi(pendaftaran_id: Option<i64>) -> laravel::Result<Value> {
    let penyedia = laravel::resolve::<dyn PerekamRekonsiliasi>()
        .await
        .map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    let baris = penyedia.daftar(pendaftaran_id).await.map_err(ke_galat_framework)?;

    let kunjungan: Vec<Value> = Pendaftaran::query()
        .with(Pendaftaran::pasien)
        .order_by(Pendaftaran::id.desc())
        .limit(50)
        .get()
        .await?
        .iter()
        .map(|p| {
            json!({
                "id": p.id,
                "pasien_id": p.pasien_id,
                "nomor_register": p.nomor_register,
                "pasien": (*p.pasien).as_ref().map(|pasien| json!({
                    "id": pasien.id, "nama": pasien.nama, "no_rm": pasien.no_rm,
                })),
            })
        })
        .collect();

    let terpilih = match pendaftaran_id.filter(|id| *id > 0) {
        Some(_) => penyedia.daftar(pendaftaran_id).await.map_err(ke_galat_framework)?,
        None => json!([]),
    };

    Ok(json!({
        "baris": baris,
        "terpilih": terpilih,
        "titik": domain::TitikRekonsiliasi::daftar(),
        "pendaftarans": kunjungan,
    }))
}

/// Rekam satu titik rekonsiliasi atas satu kunjungan lewat penyedianya.
pub async fn rekonsiliasi(
    pendaftaran_id: i64,
    titik: domain::TitikRekonsiliasi,
    daftar: &[ObatRekonsiliasi],
    catatan: Option<&str>,
    petugas: i64,
) -> laravel::Result<()> {
    Pendaftaran::find_or_fail(pendaftaran_id).await?;

    let penyedia = laravel::resolve::<dyn PerekamRekonsiliasi>()
        .await
        .map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    penyedia
        .catat(pendaftaran_id, titik, daftar, catatan, petugas)
        .await
        .map_err(ke_galat_framework)?;

    Ok(())
}

// ---- Master ruangan, kamar, tempat tidur ----

/// Masukan ruangan master.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanRuangan {
    #[validate(required, max_length(20))]
    pub kode: String,
    #[validate(required, max_length(100))]
    pub nama: String,
    #[validate(required, max_length(50))]
    pub jenis_ruang: String,
    #[validate(min_value(0))]
    pub kelas: Option<i64>,
    pub aktif: Option<bool>,
}

/// Masukan kamar master.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanKamar {
    #[validate(required, exists(super::models::Ruangan::id))]
    pub rawat_inap_ruangan_id: i64,
    #[validate(required, max_length(100))]
    pub nama_kamar: String,
    #[validate(required, min_value(0))]
    pub kelas: i64,
}

/// Masukan tempat tidur master.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanTempatTidur {
    #[validate(required, exists(super::models::Kamar::id))]
    pub rawat_inap_kamar_id: i64,
    #[validate(required, max_length(100))]
    pub nama_tempat_tidur: String,
    #[validate(required, one_of(["kosong", "terisi", "perbaikan"]))]
    pub status: String,
    #[validate(min_value(0))]
    pub tarif_harian: Option<f64>,
}

fn galat_bisnis(pesan: &str) -> laravel::Error {
    ke_galat_framework(Galat::baru(JenisGalat::AturanBisnis, pesan.to_owned()))
}

/// Halaman master ruangan: ruangan beserta banyaknya kamar dan tempat tidurnya.
pub async fn halaman_ruangan() -> laravel::Result<Value> {
    let kamars = Kamar::query().get().await?;
    let tidurs = TempatTidur::query().get().await?;
    let kamar_per_ruangan: BTreeMap<i64, i64> = kamars.iter().fold(BTreeMap::new(), |mut acc, k| {
        *acc.entry(k.rawat_inap_ruangan_id).or_insert(0) += 1;
        acc
    });
    let ruangan_of_kamar: BTreeMap<i64, i64> = kamars.iter().map(|k| (k.id, k.rawat_inap_ruangan_id)).collect();
    let kasur_per_ruangan: BTreeMap<i64, i64> = tidurs.iter().fold(BTreeMap::new(), |mut acc, t| {
        if let Some(ruangan) = ruangan_of_kamar.get(&t.rawat_inap_kamar_id) {
            *acc.entry(*ruangan).or_insert(0) += 1;
        }
        acc
    });

    let ruangans = Ruangan::query()
        .order_by(Ruangan::nama)
        .order_by(Ruangan::id)
        .get()
        .await?
        .iter()
        .map(|r| {
            json!({
                "id": r.id,
                "kode": r.kode,
                "nama": r.nama,
                "jenis_ruang": r.jenis_ruang,
                "kelas": r.kelas,
                "aktif": r.aktif,
                "jumlah_kamar": kamar_per_ruangan.get(&r.id).copied().unwrap_or(0),
                "jumlah_kasur": kasur_per_ruangan.get(&r.id).copied().unwrap_or(0),
            })
        })
        .collect::<Vec<_>>();

    Ok(json!({ "ruangans": ruangans }))
}

/// Halaman master kamar: kamar beserta nama ruangannya dan banyaknya tempat tidur.
pub async fn halaman_kamar() -> laravel::Result<Value> {
    let tidurs = TempatTidur::query().get().await?;
    let kasur_per_kamar: BTreeMap<i64, i64> = tidurs.iter().fold(BTreeMap::new(), |mut acc, t| {
        *acc.entry(t.rawat_inap_kamar_id).or_insert(0) += 1;
        acc
    });
    let kamars = Kamar::query()
        .with(Kamar::ruangan)
        .order_by(Kamar::id.desc())
        .get()
        .await?
        .iter()
        .map(|k| {
            json!({
                "id": k.id,
                "nama_kamar": k.nama_kamar,
                "kelas": k.kelas,
                "ruangan_id": k.rawat_inap_ruangan_id,
                "nama_ruangan": k.ruangan.try_loaded().map(|r| r.nama.clone()),
                "jumlah_kasur": kasur_per_kamar.get(&k.id).copied().unwrap_or(0),
            })
        })
        .collect::<Vec<_>>();

    Ok(json!({ "kamars": kamars, "ruangans": opsi_ruangan().await? }))
}

/// Halaman master tempat tidur: kasur beserta kamar dan ruangannya.
pub async fn halaman_kelola_tempat_tidur() -> laravel::Result<Value> {
    let tidurs = TempatTidur::query()
        .with(TempatTidur::kamar.with(Kamar::ruangan))
        .order_by(TempatTidur::id.desc())
        .get()
        .await?
        .iter()
        .map(|t| {
            let kamar = t.kamar.try_loaded();
            json!({
                "id": t.id,
                "nama_tempat_tidur": t.nama_tempat_tidur,
                "status": t.status,
                "tarif_harian": t.tarif_harian.as_ref().and_then(|v| v.to_f64()),
                "kamar_id": t.rawat_inap_kamar_id,
                "nama_kamar": kamar.map(|k| k.nama_kamar.clone()),
                "nama_ruangan": kamar
                    .and_then(|k| k.ruangan.try_loaded())
                    .map(|r| r.nama.clone()),
            })
        })
        .collect::<Vec<_>>();

    Ok(json!({ "tempatTidurs": tidurs, "kamars": opsi_kamar().await? }))
}

async fn opsi_ruangan() -> laravel::Result<Vec<Value>> {
    Ok(Ruangan::query()
        .order_by(Ruangan::nama)
        .order_by(Ruangan::id)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|r| json!({ "id": r.id, "kode": r.kode, "nama": r.nama }))
        .collect())
}

async fn opsi_kamar() -> laravel::Result<Vec<Value>> {
    Ok(Kamar::query()
        .with(Kamar::ruangan)
        .order_by(Kamar::id)
        .limit(200)
        .get()
        .await?
        .iter()
        .map(|k| {
            json!({
                "id": k.id,
                "nama_kamar": k.nama_kamar,
                "nama_ruangan": k.ruangan.try_loaded().map(|r| r.nama.clone()),
            })
        })
        .collect())
}

/// Simpan ruangan baru; kode harus unik.
pub async fn simpan_ruangan(input: MasukanRuangan) -> laravel::Result<()> {
    if Ruangan::query()
        .filter(Ruangan::kode.eq(input.kode.clone()))
        .exists()
        .await?
    {
        return Err(galat_bisnis("Kode ruangan sudah dipakai."));
    }

    create!(Ruangan {
        kode: input.kode,
        nama: input.nama,
        jenis_ruang: input.jenis_ruang,
        kelas: input.kelas,
        aktif: input.aktif.unwrap_or(true),
    })
    .await?;

    Ok(())
}

/// Ubah ruangan; kode tidak boleh menabrak ruangan lain.
pub async fn ubah_ruangan(id: i64, input: MasukanRuangan) -> laravel::Result<()> {
    let mut ruangan = Ruangan::find_or_fail(id).await?;
    if Ruangan::query()
        .filter(Ruangan::kode.eq(input.kode.clone()))
        .filter(Ruangan::id.ne(id))
        .exists()
        .await?
    {
        return Err(galat_bisnis("Kode ruangan sudah dipakai."));
    }

    ruangan
        .update()
        .kode(input.kode)
        .nama(input.nama)
        .jenis_ruang(input.jenis_ruang)
        .kelas(input.kelas)
        .aktif(input.aktif.unwrap_or(true))
        .await?;

    Ok(())
}

/// Hapus ruangan; ditolak bila masih punya kamar.
pub async fn hapus_ruangan(id: i64) -> laravel::Result<()> {
    if Kamar::query()
        .filter(Kamar::rawat_inap_ruangan_id.eq(id))
        .exists()
        .await?
    {
        return Err(galat_bisnis("Ruangan masih memiliki kamar dan tidak dapat dihapus."));
    }

    Ruangan::find_or_fail(id).await?.delete().await?;
    Ok(())
}

/// Simpan kamar baru.
pub async fn simpan_kamar(input: MasukanKamar) -> laravel::Result<()> {
    create!(Kamar {
        rawat_inap_ruangan_id: input.rawat_inap_ruangan_id,
        nama_kamar: input.nama_kamar,
        kelas: input.kelas,
    })
    .await?;

    Ok(())
}

/// Ubah kamar.
pub async fn ubah_kamar(id: i64, input: MasukanKamar) -> laravel::Result<()> {
    Kamar::find_or_fail(id)
        .await?
        .update()
        .rawat_inap_ruangan_id(input.rawat_inap_ruangan_id)
        .nama_kamar(input.nama_kamar)
        .kelas(input.kelas)
        .await?;

    Ok(())
}

/// Hapus kamar; ditolak bila masih punya tempat tidur.
pub async fn hapus_kamar(id: i64) -> laravel::Result<()> {
    if TempatTidur::query()
        .filter(TempatTidur::rawat_inap_kamar_id.eq(id))
        .exists()
        .await?
    {
        return Err(galat_bisnis(
            "Kamar masih memiliki tempat tidur dan tidak dapat dihapus.",
        ));
    }

    Kamar::find_or_fail(id).await?.delete().await?;
    Ok(())
}

/// Simpan tempat tidur baru.
pub async fn simpan_tempat_tidur(input: MasukanTempatTidur) -> laravel::Result<()> {
    create!(TempatTidur {
        rawat_inap_kamar_id: input.rawat_inap_kamar_id,
        nama_tempat_tidur: input.nama_tempat_tidur,
        status: input.status,
        tarif_harian: input.tarif_harian.map(|v| Decimal::try_from(v).unwrap_or_default()),
    })
    .await?;

    Ok(())
}

/// Ubah tempat tidur.
pub async fn ubah_tempat_tidur(id: i64, input: MasukanTempatTidur) -> laravel::Result<()> {
    TempatTidur::find_or_fail(id)
        .await?
        .update()
        .rawat_inap_kamar_id(input.rawat_inap_kamar_id)
        .nama_tempat_tidur(input.nama_tempat_tidur)
        .status(input.status)
        .tarif_harian(input.tarif_harian.map(|v| Decimal::try_from(v).unwrap_or_default()))
        .await?;

    Ok(())
}

/// Hapus tempat tidur; ditolak bila sedang terisi.
pub async fn hapus_tempat_tidur(id: i64) -> laravel::Result<()> {
    let tidur = TempatTidur::find_or_fail(id).await?;
    if tidur.status == "terisi" {
        return Err(galat_bisnis("Tempat tidur sedang terisi dan tidak dapat dihapus."));
    }

    tidur.delete().await?;
    Ok(())
}
