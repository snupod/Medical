//! Riwayat pasien (linimasa CPPT): modul lain mencatat lewat [`catat_riwayat`], halaman pasien
//! membacanya. Tabel riwayat hanya ditulis lewat sini.

use laravel::model::create;
use serde::Serialize;
use serde_json::Value;

use crate::kernel::pelaku::Pelaku;

use super::domain;
use super::models::{Pasien, PasienHistory};

/// Data pasien pada halaman riwayat.
#[derive(Serialize)]
pub struct PasienRingkas {
    pub id: i64,
    pub no_rm: String,
    pub nik: Option<String>,
    pub nama: String,
    pub tanggal_lahir: Option<String>,
    /// Id kelamin; lama kolom `seks` berteks.
    pub seks: Option<String>,
    pub telepon: Option<String>,
    pub alamat: Option<String>,
}

/// Satu baris SOAP pengganti yang ditampilkan layar lama.
#[derive(Serialize)]
pub struct SoapDetail {
    pub tipe_soap: &'static str,
    pub content: &'static str,
}

/// Satu entri linimasa.
#[derive(Serialize)]
pub struct Entri {
    pub id: i64,
    pub nomor_register: String,
    pub tanggal_waktu: Option<String>,
    pub profesi: &'static str,
    pub aksi: Option<&'static str>,
    pub nama_dokter: Option<String>,
    pub nama_perawat: Option<String>,
    pub nama_klinik: Option<String>,
    pub soap_details: Vec<SoapDetail>,
    pub history: Value,
    pub data: Value,
}

/// Isi halaman riwayat: pasien dan entri terbarunya.
#[derive(Serialize)]
pub struct Riwayat {
    pub pasien: PasienRingkas,
    pub entries: Vec<Entri>,
}

/// Catat satu entri riwayat pasien; `isi` disimpan utuh sebagai JSON. Dipakai modul lain lewat API
/// publik ini. `oleh` adalah pengguna yang mencatat, kosong untuk proses tanpa pengguna.
pub async fn catat_riwayat(
    oleh: Option<&Pelaku>,
    no_rm: &str,
    nama: &str,
    isi: &Value,
) -> laravel::Result<PasienHistory> {
    create!(PasienHistory {
        user_input: oleh.map(|pelaku| pelaku.nama.clone()),
        no_rm: no_rm.to_owned(),
        nama: nama.to_owned(),
        history: isi.to_string(),
    })
    .await
}

/// Halaman riwayat pasien bernomor rekam medis `no_rm`: kosong bila pasiennya tidak ada. Entri
/// dibatasi [`domain::BATAS_RIWAYAT`] yang terbaru (aturan: daftar selalu dibatasi; aplikasi lama
/// memuat semuanya). Dua kueri.
pub async fn riwayat(no_rm: &str) -> laravel::Result<Option<Riwayat>> {
    let Some(pasien) = Pasien::query().filter(Pasien::no_rm.eq(no_rm)).first().await? else {
        return Ok(None);
    };

    let histori = PasienHistory::query()
        .filter(PasienHistory::no_rm.eq(no_rm))
        .order_by(PasienHistory::created_at.desc())
        .order_by(PasienHistory::id.desc())
        .limit(domain::BATAS_RIWAYAT as u64)
        .get()
        .await?;

    Ok(Some(Riwayat {
        pasien: PasienRingkas {
            id: pasien.id,
            no_rm: pasien.no_rm,
            nik: pasien.nik,
            nama: pasien.nama,
            tanggal_lahir: pasien.tanggal_lahir.map(|tanggal| tanggal.to_string()),
            seks: pasien.kelamin_id.map(|id| id.to_string()),
            telepon: pasien.telepon,
            alamat: pasien.alamat,
        },
        entries: histori.iter().map(Entri::dari).collect(),
    }))
}

/// Teks pada `kunci` bila isinya teks yang bukan kosong.
fn teks(dokumen: &Value, kunci: &str) -> Option<String> {
    dokumen
        .get(kunci)
        .and_then(Value::as_str)
        .filter(|isi| !isi.is_empty())
        .map(str::to_owned)
}

impl Entri {
    /// Ubah satu baris riwayat menjadi entri linimasa, seperti `riwayat` aplikasi lama. Nama dokter
    /// dan klinik yang tidak tercatat pada entri dulu dilengkapi dari tabel pelayanan; pelengkap itu
    /// menyusul bersama modul `pelayanan`.
    fn dari(histori: &PasienHistory) -> Self {
        let history: Value = serde_json::from_str(&histori.history).unwrap_or(Value::Null);
        let data = history.get("data").cloned().unwrap_or(Value::Null);
        let tipe = teks(&history, "type");
        let (jenis, aksi) = domain::uraikan_tipe(tipe.as_deref().unwrap_or_default());

        Self {
            nomor_register: teks(&history, "no_rawat")
                .or_else(|| teks(&data, "no_rawat"))
                .unwrap_or_else(|| "-".to_owned()),
            tanggal_waktu: histori.created_at.map(|waktu| waktu.to_string()),
            profesi: domain::profesi(jenis),
            aksi,
            nama_dokter: teks(&history, "dokter_name").or_else(|| teks(&data, "dokter_name")),
            nama_perawat: teks(&history, "perawat_name").or_else(|| teks(&data, "perawat_name")),
            nama_klinik: teks(&history, "klinik_name").or_else(|| teks(&data, "klinik_name")),
            soap_details: if domain::punya_detail_soap(jenis) {
                vec![
                    SoapDetail {
                        tipe_soap: "subjective",
                        content: "-",
                    },
                    SoapDetail {
                        tipe_soap: "objective",
                        content: "-",
                    },
                ]
            } else {
                Vec::new()
            },
            id: histori.id,
            history,
            data,
        }
    }
}
