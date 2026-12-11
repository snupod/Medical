//! Aturan bridging yang murni: status SEP, galat dengan pesan persis seperti aplikasi lama,
//! bentuk bodi VClaim, dan penilaian jawaban BPJS.

use std::str::FromStr;

use serde_json::{Value, json};

/// Status alur SEP: draf, terbit, hapus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusSep {
    Draf,
    Terbit,
    Hapus,
}

impl StatusSep {
    pub fn dari_kode(kode: &str) -> Option<Self> {
        match kode {
            "draf" => Some(Self::Draf),
            "terbit" => Some(Self::Terbit),
            "hapus" => Some(Self::Hapus),
            _ => None,
        }
    }

    pub fn kode(self) -> &'static str {
        match self {
            Self::Draf => "draf",
            Self::Terbit => "terbit",
            Self::Hapus => "hapus",
        }
    }
}

/// Status bridging SEP yang diakui: menunggu, terkirim, sukses, gagal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusBridging {
    Menunggu,
    Terkirim,
    Sukses,
    Gagal,
}

impl StatusBridging {
    pub fn dari_kode(kode: &str) -> Option<Self> {
        match kode {
            "menunggu" => Some(Self::Menunggu),
            "terkirim" => Some(Self::Terkirim),
            "sukses" => Some(Self::Sukses),
            "gagal" => Some(Self::Gagal),
            _ => None,
        }
    }

    pub fn kode(self) -> &'static str {
        match self {
            Self::Menunggu => "menunggu",
            Self::Terkirim => "terkirim",
            Self::Sukses => "sukses",
            Self::Gagal => "gagal",
        }
    }
}

/// Galat SEP dengan pesan persis seperti `SepException` aplikasi lama.
pub fn galat_sudah_terbit() -> String {
    "No. SEP sudah terbit dan tidak dapat diterbitkan ulang.".to_owned()
}

pub fn galat_tidak_boleh_ubah() -> String {
    "SEP berstatus hapus dan tidak dapat diubah.".to_owned()
}

pub fn galat_sudah_dihapus() -> String {
    "SEP sudah dihapus.".to_owned()
}

pub fn galat_kartu_tidak_valid() -> String {
    "Nomor kartu BPJS harus 16 digit angka.".to_owned()
}

pub fn galat_bridging_gagal(pesan: &str) -> String {
    format!("Pengiriman SEP ke BPJS gagal: {pesan}")
}

pub fn galat_bridging_belum_siap() -> String {
    "Kredensial BPJS VClaim belum dikonfigurasi. Isi kredensial untuk memakai layanan ini.".to_owned()
}

pub fn galat_peserta_tidak_ditemukan(pesan: &str) -> String {
    if pesan.is_empty() {
        "Peserta tidak ditemukan di BPJS.".to_owned()
    } else {
        format!("Peserta tidak ditemukan di BPJS. {pesan}")
    }
}

pub fn galat_rujukan_tidak_ditemukan(pesan: &str) -> String {
    if pesan.is_empty() {
        "Rujukan tidak ditemukan di BPJS.".to_owned()
    } else {
        format!("Rujukan tidak ditemukan di BPJS. {pesan}")
    }
}

pub fn galat_belum_dikirim() -> String {
    "SEP belum pernah terkirim ke BPJS; kirim terlebih dahulu sebelum memperbarui.".to_owned()
}

/// Nomor kartu BPJS wajib 16 digit angka.
pub fn kartu_sah(no_kartu: &str) -> bool {
    no_kartu.len() == 16 && no_kartu.bytes().all(|b| b.is_ascii_digit())
}

/// Kredensial VClaim yang dibutuhkan satu panggilan.
#[derive(Clone, Debug, Default)]
pub struct Kredensial {
    pub url: String,
    pub cons_id: String,
    pub secret: String,
    pub user_key: String,
    pub ppk: String,
}

impl Kredensial {
    /// URL dan trio kredensial sudah terisi sehingga panggilan VClaim mungkin.
    pub fn siap(&self) -> bool {
        !self.url.is_empty() && !self.cons_id.is_empty() && !self.secret.is_empty() && !self.user_key.is_empty()
    }

    /// Kredensial lengkap sampai ke ppk, syarat bodi VClaim dapat dibangun.
    pub fn lengkap(&self) -> bool {
        self.siap() && !self.ppk.is_empty()
    }
}

/// Kolom SEP yang dipakai pembangun bodi VClaim; bentuknya bebas framework.
#[derive(Clone, Debug, Default)]
pub struct DataSep {
    pub no_sep: String,
    pub no_kartu: String,
    pub no_rm: String,
    pub tanggal_sep: String,
    pub jenis_pelayanan: String,
    pub kelas_rawat: String,
    pub kode_diagnosa: String,
    pub kode_poli: String,
    pub kode_dokter: String,
    pub no_rujukan: String,
    pub ppk_rujukan: String,
    pub tgl_rujukan: String,
    pub asal_rujukan: String,
    pub catatan: String,
}

/// Bangun bodi `t_sep` VClaim dari kolom SEP lokal (pola t_sep 2.0), sama seperti
/// `LayananSepBridging::payload` aplikasi lama. `sertakan_no_sep` dipakai untuk update.
pub fn payload_t_sep(
    sep: &DataSep,
    kredensial: &Kredensial,
    nama_petugas: Option<&str>,
    sertakan_no_sep: bool,
) -> Value {
    let jenis = if sep.jenis_pelayanan == "ranap" { "1" } else { "2" };
    let mut tsep = json!({
        "noKartu": sep.no_kartu,
        "tglSep": sep.tanggal_sep,
        "ppkPelayanan": kredensial.ppk,
        "jnsPelayanan": jenis,
        "klsRawat": {
            "klsRawatHak": if sep.kelas_rawat.is_empty() { "3".to_owned() } else { sep.kelas_rawat.clone() },
            "klsRawatNaik": "",
            "pembiayaan": "",
            "penanggungJawab": "",
        },
        "noMR": sep.no_rm,
        "rujukan": {
            "asalRujukan": if sep.asal_rujukan.is_empty() { "1".to_owned() } else { sep.asal_rujukan.clone() },
            "tglRujukan": if sep.tgl_rujukan.is_empty() { sep.tanggal_sep.clone() } else { sep.tgl_rujukan.clone() },
            "noRujukan": sep.no_rujukan,
            "ppkRujukan": if sep.ppk_rujukan.is_empty() { kredensial.ppk.clone() } else { sep.ppk_rujukan.clone() },
        },
        "catatan": sep.catatan,
        "diagAwal": sep.kode_diagnosa,
        "poli": { "tujuan": sep.kode_poli, "eksekutif": "0" },
        "cob": { "cob": "0" },
        "katarak": { "katarak": "0" },
        "jaminan": {
            "lakaLantas": "0",
            "penjamin": { "penjamin": "", "tglKejadian": "", "keterangan": "" },
            "suplesi": {
                "suplesi": "0",
                "noSepSuplesi": "",
                "lokasiLaka": { "kdPropinsi": "", "kdKabupaten": "", "kdKecamatan": "" },
            },
        },
        "tujuanKunj": {
            "tujuanKunj": "0",
            "flagProcedure": "",
            "kdPenunjang": "",
            "assesmentPel": "",
            "skdp": { "noSurat": "", "kodeDPJP": "" },
        },
        "dpjpLayan": sep.kode_dokter,
        "noTelp": "",
        "user": nama_petugas.unwrap_or_default(),
    });
    if sertakan_no_sep {
        tsep["noSep"] = json!(sep.no_sep);
    }

    json!({ "request": { "t_sep": tsep } })
}

/// Jawaban BPJS dinilai sukses bila HTTP 200 dan metaData code 200 atau 201.
pub fn jawaban_sukses(kode_http: u32, isi: &Value) -> bool {
    let meta = isi
        .get("metaData")
        .and_then(|m| m.get("code"))
        .and_then(Value::as_str)
        .unwrap_or_default();

    kode_http == 200 && (meta == "200" || meta == "201")
}

/// Pesan metaData dari jawaban BPJS.
pub fn pesan_jawaban(isi: &Value) -> String {
    isi.get("metaData")
        .and_then(|m| m.get("message"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// Batasi isi jejak agar tabel tidak memakan: isi besar dipangkas dengan penanda.
pub fn batasi_jejak(data: Option<Value>, batis: usize) -> Option<Value> {
    let data = data?;
    match serde_json::to_string(&data) {
        Ok(teks) if teks.len() > batis => Some(json!({
            "__terpangkas": true,
            "cuplikan": &teks[..batis],
        })),
        _ => Some(data),
    }
}

/// Data Antrean PCare satu kunjungan yang dibutuhkan bodi `antrean/panggil`.
#[derive(Clone, Debug, Default)]
pub struct AntreanPcare {
    pub tanggal_periksa: String,
    pub kode_poli: String,
    pub nomor_kartu: String,
    pub kode_dokter: String,
    pub nomor_antrean: String,
    pub angka_antrean: Option<u32>,
}

/// Bangun bodi Antrean WS PCare (`antrean/panggil`) untuk satu status; `waktu_ms` milidetik
/// sejak epoch dari pemanggil (domain tetap tanpa sumber waktu), seperti `time()*1000` lama.
pub fn payload_antrean_pcare(kunjungan: &AntreanPcare, status: u8, waktu_ms: i64) -> Value {
    json!({
        "tanggalperiksa": kunjungan.tanggal_periksa,
        "kodepoli": kunjungan.kode_poli,
        "kodedokter": kunjungan.kode_dokter,
        "nomorkartu": kunjungan.nomor_kartu,
        "status": status,
        "waktu": waktu_ms,
        "nomorantrean": kunjungan.nomor_antrean,
        "angkaantrean": kunjungan.angka_antrean,
        "keterangan": "",
    })
}

/// Jawaban Antrean WS dinilai sukses bila `metadata.code` 200 atau 1 (dua bentuk yang
/// dipakai gateway Antrean PCare; beda dari VClaim yang menulis `metaData`).
pub fn jawaban_antrean_sukses(isi: &Value) -> bool {
    let meta = isi
        .get("metadata")
        .or_else(|| isi.get("metaData"))
        .cloned()
        .unwrap_or(Value::Null);
    matches!(
        meta.get("code")
            .map(|k| k == &json!(200) || k == &json!("200") || k == &json!(1) || k == &json!("1")),
        Some(true)
    )
}

/// Angka bulat dari teks pemeriksaan, gaya cast `(int)` lama: teks yang tidak terbaca menjadi 0.
pub fn angka(nilai: Option<&str>) -> i64 {
    nilai.and_then(|t| t.trim().parse::<i64>().ok()).unwrap_or(0)
}

/// Keluhan dari `tableData` SOAP dokter (`keluhanList`): "keluhan sejak durasi" dipecah koma,
/// persis perakitan lama; teks yang tak terbaca menjadi kosong.
pub fn keluhan_dari_table_data(table_data: Option<&str>) -> String {
    let Some(teks) = table_data else {
        return String::new();
    };
    let Ok(data) = serde_json::from_str::<Value>(teks) else {
        return String::new();
    };
    let Some(daftar) = data.get("keluhanList").and_then(Value::as_array) else {
        return String::new();
    };

    daftar
        .iter()
        .filter_map(|item| {
            let keluhan = item.get("keluhan").and_then(Value::as_str).unwrap_or_default();
            if keluhan.is_empty() {
                return None;
            }
            let durasi = item.get("durasi").and_then(Value::as_str).unwrap_or_default();
            Some(if durasi.is_empty() {
                keluhan.to_owned()
            } else {
                format!("{keluhan} sejak {durasi}")
            })
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Tanggal `dd-mm-YYYY` untuk PCare (`tglDaftar`/`tglEstRujuk` lama memakai `d-m-Y`).
pub fn tanggal_panjang(tanggal: jiff::civil::Date) -> String {
    format!("{:02}-{:02}-{}", tanggal.day(), tanggal.month() as i64, tanggal.year())
}

/// Sama seperti [`tanggal_panjang`] dari teks `YYYY-MM-DD...` (awalan tanggal saja); teks yang
/// tidak terbaca menjadi kosong.
pub fn tanggal_panjang_iso(iso: &str) -> String {
    let potong: String = iso.chars().take(10).collect();
    match jiff::civil::Date::from_str(&potong) {
        Ok(tanggal) => tanggal_panjang(tanggal),
        Err(_) => String::new(),
    }
}

/// Isi PCare kunjungan satu rujukan: gabungan kunjungan (pendaftaran beserta induknya),
/// pemeriksaan (SOAP dokter beserta ICD dan obatnya), dan rujukan lanjut; bentuknya bebas
/// framework.
#[derive(Clone, Debug, Default)]
pub struct DataRujukanPcare {
    pub no_kartu: String,
    pub tgl_daftar: String,
    pub kd_poli: String,
    pub kd_dokter: String,
    pub keluhan: String,
    pub sistole: i64,
    pub diastole: i64,
    pub berat_badan: i64,
    pub tinggi_badan: i64,
    pub resp_rate: i64,
    pub heart_rate: i64,
    pub lingkar_perut: i64,
    pub suhu: String,
    pub anamnesa: Option<String>,
    pub kode_diag1: Option<String>,
    pub terapi_obat: String,
    pub terapi_non_obat: String,
    pub kd_ppk: String,
    pub tgl_est_rujuk: String,
    pub kd_tacc: i64,
    pub alasan_tacc: Option<String>,
    pub kd_sub_spesialis: Option<String>,
    pub kd_sarana: Option<String>,
    pub kd_khusus: Option<String>,
    pub kd_sub_spesialis_khusus: Option<String>,
}

/// Bangun bodi PCare `kunjungan/v1` (`add_rujukan` lama) dari data gabungan di atas. `noKunjungan`
/// kosong — nomornya dibuat PCare; rujukan khusus (IGD) mengganti blok `subSpesialis` dengan
/// `khusus` seperti pembedaan lama.
pub fn payload_rujukan_pcare(data: &DataRujukanPcare) -> Value {
    let rujuk_lanjut = blok_rujuk_lanjut(data);

    json!({
        "noKunjungan": null,
        "noKartu": data.no_kartu,
        "tglDaftar": data.tgl_daftar,
        "kdPoli": data.kd_poli,
        "keluhan": if data.keluhan.is_empty() { json!("Rujukan") } else { json!(data.keluhan) },
        "kdSadar": "04",
        "sistole": data.sistole,
        "diastole": data.diastole,
        "beratBadan": data.berat_badan,
        "tinggiBadan": data.tinggi_badan,
        "respRate": data.resp_rate,
        "heartRate": data.heart_rate,
        "lingkarPerut": data.lingkar_perut,
        "kdStatusPulang": "4",
        "tglPulang": data.tgl_est_rujuk,
        "kdDokter": data.kd_dokter,
        "kdDiag1": data.kode_diag1,
        "kdDiag2": null,
        "kdDiag3": null,
        "kdPoliRujukInternal": null,
        "rujukLanjut": rujuk_lanjut,
        "kdTacc": data.kd_tacc,
        "alasanTacc": data.alasan_tacc,
        "anamnesa": data.anamnesa,
        "alergiMakan": "00",
        "alergiUdara": "00",
        "alergiObat": "00",
        "kdPrognosa": "01",
        "terapiObat": data.terapi_obat,
        "terapiNonObat": data.terapi_non_obat,
        "bmhp": "",
        "suhu": data.suhu,
    })
}

/// Blok `rujukLanjut`: rujukan khusus (IGD) mengganti blok `subSpesialis` dengan `khusus`
/// seperti pembedaan lama.
fn blok_rujuk_lanjut(data: &DataRujukanPcare) -> Value {
    let khusus = data.kd_khusus.as_deref().is_some_and(|k| !k.is_empty());
    if khusus {
        json!({
            "kdppk": data.kd_ppk,
            "tglEstRujuk": data.tgl_est_rujuk,
            "subSpesialis": null,
            "khusus": {
                "kdKhusus": data.kd_khusus,
                "kdSubSpesialis": data.kd_sub_spesialis_khusus,
                "catatan": "Rujukan Khusus",
            },
        })
    } else {
        json!({
            "kdppk": data.kd_ppk,
            "tglEstRujuk": data.tgl_est_rujuk,
            "subSpesialis": {
                "kdSubSpesialis1": data.kd_sub_spesialis.clone().unwrap_or_default(),
                "kdSarana": data.kd_sarana,
            },
            "khusus": null,
        })
    }
}
