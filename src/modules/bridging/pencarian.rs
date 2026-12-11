//! Pencarian peserta dan rujukan di VClaim; hasilnya diratakan seperti `LayananPesertaVclaim`
//! aplikasi lama agar formulir SEP tidak perlu tahu bentuk mentah BPJS.

use serde_json::{Value, json};

use crate::adaptor::waktu::sekarang;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::waktu::tanggal;

use super::domain::{self, Kredensial};
use super::kredensial::vclaim;
use super::transport;

/// Data peserta yang dipakai formulir SEP.
#[derive(serde::Serialize)]
pub struct Peserta {
    pub no_kartu: String,
    pub nama: String,
    pub nik: String,
    pub no_rm: String,
    pub tanggal_lahir: String,
    pub jenis_kelamin: String,
    pub hak_kelas: String,
    pub status_peserta: String,
    pub jenis_peserta: String,
    pub provider: String,
    pub kode_provider: String,
}

/// Data rujukan rumah sakit yang dipakai formulir SEP.
#[derive(serde::Serialize)]
pub struct Rujukan {
    pub no_rujukan: String,
    pub tanggal_rujukan: String,
    pub diagnosa: String,
    pub nama_diagnosa: String,
    pub poli: String,
    pub nama_poli: String,
    pub jenis_pelayanan: String,
    pub kelas_rawat: String,
    pub ppk_rujukan: String,
    pub nama_ppk_rujukan: String,
    pub no_kartu: String,
    pub nama_peserta: String,
}

/// Cari peserta berdasarkan nomor kartu pada tanggal SEP.
pub async fn peserta(no_kartu: &str, tanggal_opsi: Option<&str>) -> Result<Peserta, Galat> {
    if !domain::kartu_sah(no_kartu) {
        return Err(galat(&domain::galat_kartu_tidak_valid()));
    }
    let tanggal = match tanggal_opsi {
        Some(t) if !t.is_empty() => t.to_owned(),
        _ => tanggal(sekarang())
            .map_err(|galat| galat_sistem(&galat.to_string()))?
            .to_string(),
    };

    let kredensial = siap().await?;
    let hasil = panggil(
        &kredensial,
        &format!("Peserta/nokartu/{no_kartu}/tglSEP/{tanggal}"),
        "Peserta tidak ditemukan di BPJS.",
    )
    .await?;

    let peserta = &hasil["response"]["peserta"];
    if !peserta.is_object() {
        return Err(galat(&domain::galat_peserta_tidak_ditemukan("")));
    }

    Ok(Peserta {
        no_kartu: teks(peserta, "noKartu", no_kartu),
        nama: teks(peserta, "nama", ""),
        nik: teks(peserta, "nik", ""),
        no_rm: teks(&peserta["mr"], "noMR", ""),
        tanggal_lahir: teks(peserta, "tglLahir", ""),
        jenis_kelamin: teks(peserta, "sex", ""),
        hak_kelas: teks(&peserta["hakKelas"], "keterangan", ""),
        status_peserta: teks(&peserta["statusPeserta"], "keterangan", ""),
        jenis_peserta: teks(&peserta["jenisPeserta"], "keterangan", ""),
        provider: teks(&peserta["provUmum"], "nmProvider", ""),
        kode_provider: teks(&peserta["provUmum"], "kdProvider", ""),
    })
}

/// Cari rujukan rumah sakit berdasarkan nomor rujukan.
pub async fn rujukan(no_rujukan: &str) -> Result<Rujukan, Galat> {
    if no_rujukan.trim().is_empty() {
        return Err(galat(&domain::galat_rujukan_tidak_ditemukan("Nomor rujukan kosong.")));
    }

    let kredensial = siap().await?;
    let hasil = panggil(
        &kredensial,
        &format!("Rujukan/RS/{}", bersih_path(no_rujukan)),
        "Rujukan tidak ditemukan di BPJS.",
    )
    .await?;

    let rujukan = &hasil["response"]["rujukan"];
    if !rujukan.is_object() {
        return Err(galat(&domain::galat_rujukan_tidak_ditemukan("")));
    }

    Ok(Rujukan {
        no_rujukan: teks(rujukan, "noKunjungan", no_rujukan),
        tanggal_rujukan: teks(rujukan, "tglKunjungan", ""),
        diagnosa: teks(&rujukan["diagnosa"], "kode", ""),
        nama_diagnosa: teks(&rujukan["diagnosa"], "nama", ""),
        poli: teks(&rujukan["poliRujukan"], "kode", ""),
        nama_poli: teks(&rujukan["poliRujukan"], "nama", ""),
        jenis_pelayanan: teks(&rujukan["pelayanan"], "kode", ""),
        kelas_rawat: teks(rujukan, "kelasRawat", ""),
        ppk_rujukan: teks(&rujukan["provPerujuk"], "kdProvider", ""),
        nama_ppk_rujukan: teks(&rujukan["provPerujuk"], "nmProvider", ""),
        no_kartu: teks(&rujukan["peserta"], "noKartu", ""),
        nama_peserta: teks(&rujukan["peserta"], "nama", ""),
    })
}

/// Kirim permintaan GET dan pastikan BPJS menjawab sukses; isi metaData diteruskan pada
/// galat bila tidak.
async fn panggil(kredensial: &Kredensial, path: &str, pesan_gagal: &str) -> Result<Value, Galat> {
    let hasil = transport::kirim(None, kredensial, "get", path, json!({}))
        .await
        .map_err(|e| galat(&domain::galat_bridging_gagal(&e)))?;

    let kode = hasil.isi["metaData"]["code"].as_str().unwrap_or_default();
    if hasil.kode_http != 200 || kode != "200" {
        let pesan = domain::pesan_jawaban(&hasil.isi);
        return Err(galat(format!("{pesan_gagal} {pesan}").trim_end()));
    }

    Ok(hasil.isi)
}

/// Kredensial wajib siap sebelum pencarian; lama menjawab SepException bridgingBelumSiap.
async fn siap() -> Result<Kredensial, Galat> {
    let kredensial = vclaim().await.map_err(|galat| galat_sistem(&galat.to_string()))?;
    if !kredensial.siap() {
        return Err(galat(&domain::galat_bridging_belum_siap()));
    }

    Ok(kredensial)
}

/// Ambil teks dari objek jawaban; bawaan dipakai bila tidak ada.
fn teks(isi: &Value, kunci: &str, bawaan: &str) -> String {
    isi.get(kunci)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| bawaan.to_owned())
}

/// Path segmen yang aman: karakter di luar yang sah dibuang (BPJS memakai nomor alfanumerik).
fn bersih_path(no_rujukan: &str) -> String {
    no_rujukan
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '.')
        .collect()
}

fn galat(pesan: &str) -> Galat {
    Galat::baru(JenisGalat::TidakValid, pesan.to_owned())
}

fn galat_sistem(pesan: &str) -> Galat {
    Galat::baru(JenisGalat::Sistem, pesan.to_owned())
}
