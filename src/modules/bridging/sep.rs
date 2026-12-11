//! Aksi SEP: daftar, terbit, ubah, hapus lunak, tandai bridging, dan pengiriman ke VClaim
//! (perilaku `LayananSep` + `LayananSepBridging` aplikasi lama). Galatnya kegagalan inti
//! [`Galat`] dengan pesan persis seperti `SepException`; handler menerjemahkannya menjadi
//! flash atau JSON.

use laravel::model::{create, update};
use laravel::pagination::Paginator;
use serde::Serialize;

use crate::kernel::galat::Galat;
use crate::modules::pasien::Pasien;

use super::domain::{self, DataSep, Kredensial, StatusBridging, StatusSep};
use super::kredensial::vclaim;
use super::models::Sep;
use super::transport;

/// Baris SEP pada prop halaman.
#[derive(Serialize)]
pub struct BarisSep {
    pub id: i64,
    pub no_sep: String,
    pub no_kartu: String,
    pub no_rm: Option<String>,
    pub nama_pasien: String,
    pub tanggal_sep: String,
    pub jenis_pelayanan: String,
    pub status: String,
    pub status_bridging: String,
    pub pasien: Option<BarisPasienSep>,
}

/// Pasien terkait SEP pada prop halaman; nama-namanya sama dengan prop lama.
#[derive(Serialize)]
pub struct BarisPasienSep {
    pub id: i64,
    pub nama: String,
    pub no_rm: String,
    pub no_bpjs: Option<String>,
}

/// Masukan terbit SEP; validasi persis dari aplikasi lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanSep {
    #[validate(min_value(1))]
    pub pasien_id: Option<i64>,
    #[validate(min_value(1))]
    pub pendaftaran_id: Option<i64>,
    #[validate(required, max_length(20))]
    pub no_sep: String,
    #[validate(required, max_length(20))]
    pub no_kartu: String,
    #[validate(max_length(20))]
    pub no_rm: Option<String>,
    #[validate(required, max_length(150))]
    pub nama_pasien: String,
    #[validate(required)]
    pub tanggal_sep: jiff::civil::Date,
    #[validate(required, max_length(10))]
    pub jenis_pelayanan: String,
    #[validate(max_length(10))]
    pub kelas_rawat: Option<String>,
    #[validate(max_length(10))]
    pub kode_diagnosa: Option<String>,
    #[validate(max_length(10))]
    pub kode_poli: Option<String>,
    #[validate(max_length(20))]
    pub kode_dokter: Option<String>,
    #[validate(max_length(40))]
    pub no_rujukan: Option<String>,
    #[validate(max_length(20))]
    pub ppk_rujukan: Option<String>,
    pub tgl_rujukan: Option<jiff::civil::Date>,
    pub asal_rujukan: Option<String>,
    pub catatan: Option<String>,
}

/// Saring halaman SEP: `?q=` dan `?pendaftaran=`.
#[laravel::query]
pub struct Saring {
    pub q: Option<String>,
    pub pendaftaran: Option<i64>,
}

/// Halaman daftar SEP dengan saring kata kunci; daftar kunjungan dibaca dari modul
/// pendaftaran lewat API publiknya — prop `pendaftarans` kosong sampai tersambung.
pub async fn halaman(saring: &Saring, pendaftaran_terpilih: Option<i64>) -> laravel::Result<Paginator<BarisSep>> {
    let _ = pendaftaran_terpilih;
    let mut kueri = Sep::query().order_by(Sep::id.desc());
    if let Some(kata) = saring.q.as_deref().map(str::trim).filter(|k| !k.is_empty()) {
        let bagian = Sep::no_sep.contains(kata) | Sep::nama_pasien.contains(kata) | Sep::no_kartu.contains(kata);
        kueri = kueri.filter(bagian);
    }
    let daftar = kueri.paginate(25).await?;

    let id_pasien: Vec<i64> = daftar.items().iter().filter_map(|s| s.pasien_id).collect();
    let pasien_map: std::collections::BTreeMap<i64, Pasien> = if id_pasien.is_empty() {
        Default::default()
    } else {
        Pasien::query()
            .filter(Pasien::id.is_in(&id_pasien))
            .get()
            .await?
            .into_iter()
            .map(|p| (p.id, p))
            .collect()
    };

    Ok(daftar.map(|s| BarisSep {
        id: s.id,
        no_sep: s.no_sep.clone(),
        no_kartu: s.no_kartu.clone(),
        no_rm: s.no_rm.clone(),
        nama_pasien: s.nama_pasien.clone(),
        tanggal_sep: s.tanggal_sep.to_string(),
        jenis_pelayanan: s.jenis_pelayanan.clone(),
        status: s.status.clone(),
        status_bridging: s.status_bridging.clone(),
        pasien: s.pasien_id.and_then(|id| pasien_map.get(&id)).map(|p| BarisPasienSep {
            id: p.id,
            nama: p.nama.clone(),
            no_rm: p.no_rm.clone(),
            no_bpjs: p.no_bpjs.clone(),
        }),
    }))
}

/// Pilihan pasien untuk form SEP, 200 teratas menurut nama seperti halaman lama.
pub async fn pasien_pilihan() -> laravel::Result<Vec<BarisPasienSep>> {
    Ok(Pasien::query()
        .order_by(Pasien::nama)
        .limit(200)
        .get()
        .await?
        .into_iter()
        .map(|p| BarisPasienSep {
            id: p.id,
            nama: p.nama.clone(),
            no_rm: p.no_rm.clone(),
            no_bpjs: p.no_bpjs.clone(),
        })
        .collect())
}

/// Terbitkan SEP baru: nomor ganda ditolak, status alur langsung `terbit`, dan identitas
/// pasien melengkapi form bila dipilih.
pub async fn terbitkan(oleh: Option<i64>, input: MasukanSep) -> Result<Sep, Galat> {
    let input = dengan_pasien(input).await.map_err(dari_framework)?;
    if input.jenis_pelayanan != "ranap" && input.jenis_pelayanan != "rajal" {
        return Err(galat_bisnis("Jenis pelayanan harus ranap atau rajal."));
    }
    if !domain::kartu_sah(&input.no_kartu) {
        return Err(galat_bisnis(&domain::galat_kartu_tidak_valid()));
    }
    let sudah = Sep::query()
        .filter(Sep::no_sep.eq(&input.no_sep))
        .exists()
        .await
        .map_err(dari_framework)?;
    if sudah {
        return Err(galat_bisnis(&domain::galat_sudah_terbit()));
    }

    create!(Sep {
        no_sep: input.no_sep.clone(),
        no_kartu: input.no_kartu.clone(),
        pasien_id: input.pasien_id,
        pendaftaran_id: input.pendaftaran_id,
        no_rm: input.no_rm.clone(),
        nama_pasien: input.nama_pasien.clone(),
        tanggal_sep: input.tanggal_sep,
        jenis_pelayanan: input.jenis_pelayanan.clone(),
        kelas_rawat: input.kelas_rawat.clone(),
        kode_diagnosa: input.kode_diagnosa.clone(),
        kode_poli: input.kode_poli.clone(),
        kode_dokter: input.kode_dokter.clone(),
        no_rujukan: input.no_rujukan.clone(),
        ppk_rujukan: input.ppk_rujukan.clone(),
        tgl_rujukan: input.tgl_rujukan,
        asal_rujukan: input.asal_rujukan.clone().unwrap_or_else(|| "1".to_owned()),
        status: StatusSep::Terbit.kode().to_owned(),
        status_bridging: StatusBridging::Menunggu.kode().to_owned(),
        catatan: input.catatan.clone(),
        dibuat_oleh: oleh,
    })
    .await
    .map_err(dari_framework)
}

/// Perbarui SEP yang belum dihapus; status alur dan bridging tidak diubah form.
pub async fn perbarui(sep: Sep, input: MasukanSep) -> Result<Sep, Galat> {
    let mut sep = sep;
    let input = dengan_pasien(input).await.map_err(dari_framework)?;
    let status = StatusSep::dari_kode(&sep.status).unwrap_or(StatusSep::Draf);
    if status == StatusSep::Hapus {
        return Err(galat_bisnis(&domain::galat_tidak_boleh_ubah()));
    }
    let ganda = Sep::query()
        .filter(Sep::no_sep.eq(&input.no_sep))
        .filter(Sep::id.ne(sep.id))
        .exists()
        .await
        .map_err(dari_framework)?;
    if ganda {
        return Err(galat_bisnis(&domain::galat_sudah_terbit()));
    }

    sep.update()
        .no_kartu(input.no_kartu.clone())
        .pasien_id(input.pasien_id)
        .pendaftaran_id(input.pendaftaran_id)
        .no_rm(input.no_rm.clone())
        .nama_pasien(input.nama_pasien.clone())
        .tanggal_sep(input.tanggal_sep)
        .jenis_pelayanan(input.jenis_pelayanan.clone())
        .kelas_rawat(input.kelas_rawat.clone())
        .kode_diagnosa(input.kode_diagnosa.clone())
        .kode_poli(input.kode_poli.clone())
        .kode_dokter(input.kode_dokter.clone())
        .no_rujukan(input.no_rujukan.clone())
        .ppk_rujukan(input.ppk_rujukan.clone())
        .tgl_rujukan(input.tgl_rujukan)
        .asal_rujukan(input.asal_rujukan.clone().unwrap_or_else(|| "1".to_owned()))
        .catatan(input.catatan.clone())
        .await
        .map_err(dari_framework)?;

    Ok(Sep::query()
        .filter(Sep::id.eq(sep.id))
        .first()
        .await
        .map_err(dari_framework)?
        .expect("SEP ada"))
}

/// Hapuskan SEP lunak: status alur menjadi hapus, bukan hapus baris.
pub async fn hapuskan(sep: Sep) -> Result<Sep, Galat> {
    let status = StatusSep::dari_kode(&sep.status).unwrap_or(StatusSep::Draf);
    if status == StatusSep::Hapus {
        return Err(galat_bisnis(&domain::galat_sudah_dihapus()));
    }

    let mut sep = sep;
    update!(sep {
        status: StatusSep::Hapus.kode().to_owned(),
    })
    .await
    .map_err(dari_framework)?;

    Ok(sep)
}

/// Tandai hasil kirim bridging tanpa memanggil transport apa pun; status tak dikenal ditolak.
pub async fn tandai_bridging(mut sep: Sep, status: StatusBridging) -> Result<Sep, Galat> {
    sep.update()
        .status_bridging(status.kode().to_owned())
        .await
        .map_err(dari_framework)?;

    Ok(Sep::query()
        .filter(Sep::id.eq(sep.id))
        .first()
        .await
        .map_err(dari_framework)?
        .expect("SEP ada"))
}

/// Kirim SEP ke VClaim: berhenti pada `menunggu` tanpa kredensial, gagal pada jawaban yang
/// tidak sukses, dan sukses menetapkan status bridging.
pub async fn kirim(pelaku: Option<&crate::kernel::pelaku::Pelaku>, sep: Sep) -> Result<Sep, Galat> {
    let status = StatusSep::dari_kode(&sep.status).unwrap_or(StatusSep::Draf);
    if status == StatusSep::Hapus {
        return Err(galat_bisnis(&domain::galat_sudah_dihapus()));
    }
    let kredensial = vclaim().await.map_err(dari_framework)?;
    if !kredensial.siap() {
        return tandai_bridging(sep, StatusBridging::Menunggu).await;
    }
    if !domain::kartu_sah(&sep.no_kartu) {
        return Err(galat_bisnis(&domain::galat_kartu_tidak_valid()));
    }

    let payload = domain::payload_t_sep(&data_sep(&sep), &kredensial, pelaku.map(|p| p.nama.as_str()), false);
    match transport::kirim(pelaku, &kredensial, "post", "SEP/2.0/insert", payload).await {
        Ok(hasil) if domain::jawaban_sukses(hasil.kode_http, &hasil.isi) => {
            tandai_bridging(sep, StatusBridging::Sukses).await
        }
        Ok(_) | Err(_) => tandai_bridging(sep, StatusBridging::Gagal).await,
    }
}

/// Kirim ulang perubahan SEP yang sudah pernah sukses terkirim.
pub async fn perbarui_bpjs(pelaku: Option<&crate::kernel::pelaku::Pelaku>, sep: Sep) -> Result<Sep, Galat> {
    let kredensial = vclaim().await.map_err(dari_framework)?;
    siap_diubah(&sep, &kredensial)?;

    let payload = domain::payload_t_sep(&data_sep(&sep), &kredensial, pelaku.map(|p| p.nama.as_str()), true);
    match transport::kirim(pelaku, &kredensial, "put", "SEP/2.0/update", payload).await {
        Ok(hasil) if domain::jawaban_sukses(hasil.kode_http, &hasil.isi) => {
            tandai_bridging(sep, StatusBridging::Sukses).await
        }
        Ok(_) | Err(_) => tandai_bridging(sep, StatusBridging::Gagal).await,
    }
}

/// Batalkan SEP di VClaim; sukses menandai bridging, penolakan BPJS menjadi galat dengan
/// pesan metaData-nya.
pub async fn hapus_di_bpjs(pelaku: Option<&crate::kernel::pelaku::Pelaku>, sep: Sep) -> Result<Sep, Galat> {
    let kredensial = vclaim().await.map_err(dari_framework)?;
    siap_diubah(&sep, &kredensial)?;

    let payload = serde_json::json!({
        "request": { "t_sep": {
            "noSep": sep.no_sep,
            "user": pelaku.map(|p| p.nama.clone()).unwrap_or_default(),
        } }
    });
    let hasil = transport::kirim(pelaku, &kredensial, "delete", "SEP/2.0/delete", payload)
        .await
        .map_err(|galat| galat_bisnis(&domain::galat_bridging_gagal(&galat)))?;

    if !domain::jawaban_sukses(hasil.kode_http, &hasil.isi) {
        let pesan = domain::pesan_jawaban(&hasil.isi);
        let pesan = if pesan.is_empty() {
            "BPJS menolak pembatalan SEP.".to_owned()
        } else {
            pesan
        };
        return Err(galat_bisnis(&domain::galat_bridging_gagal(&pesan)));
    }

    tandai_bridging(sep, StatusBridging::Sukses).await
}

/// SEP yang akan diubah ke VClaim wajib belum dihapus, kredensial siap, pernah sukses
/// terkirim, dan kartunya sah.
fn siap_diubah(sep: &Sep, kredensial: &Kredensial) -> Result<(), Galat> {
    let status = StatusSep::dari_kode(&sep.status).unwrap_or(StatusSep::Draf);
    if status == StatusSep::Hapus {
        return Err(galat_bisnis(&domain::galat_sudah_dihapus()));
    }
    if !kredensial.siap() {
        return Err(galat_bisnis(&domain::galat_bridging_belum_siap()));
    }
    if StatusBridging::dari_kode(&sep.status_bridging) != Some(StatusBridging::Sukses) {
        return Err(galat_bisnis(&domain::galat_belum_dikirim()));
    }
    if !domain::kartu_sah(&sep.no_kartu) {
        return Err(galat_bisnis(&domain::galat_kartu_tidak_valid()));
    }
    Ok(())
}

/// Kolom SEP menjadi bentuk yang murni untuk pembangun bodi VClaim.
fn data_sep(sep: &Sep) -> DataSep {
    DataSep {
        no_sep: sep.no_sep.clone(),
        no_kartu: sep.no_kartu.clone(),
        no_rm: sep.no_rm.clone().unwrap_or_default(),
        tanggal_sep: sep.tanggal_sep.to_string(),
        jenis_pelayanan: sep.jenis_pelayanan.clone(),
        kelas_rawat: sep.kelas_rawat.clone().unwrap_or_default(),
        kode_diagnosa: sep.kode_diagnosa.clone().unwrap_or_default(),
        kode_poli: sep.kode_poli.clone().unwrap_or_default(),
        kode_dokter: sep.kode_dokter.clone().unwrap_or_default(),
        no_rujukan: sep.no_rujukan.clone().unwrap_or_default(),
        ppk_rujukan: sep.ppk_rujukan.clone().unwrap_or_default(),
        tgl_rujukan: sep.tgl_rujukan.map(|d| d.to_string()).unwrap_or_default(),
        asal_rujukan: sep.asal_rujukan.clone(),
        catatan: sep.catatan.clone().unwrap_or_default(),
    }
}

/// Lengkapi no_rm, nama, dan no_kartu dari pasien bila dipilih, seperti `denganPasien` lama.
async fn dengan_pasien(input: MasukanSep) -> laravel::Result<MasukanSep> {
    let mut input = input;
    let Some(pasien_id) = input.pasien_id else {
        return Ok(input);
    };
    let Some(pasien) = Pasien::query().filter(Pasien::id.eq(pasien_id)).first().await? else {
        return Err(laravel::Error::msg("Pasien tidak ditemukan."));
    };

    input.nama_pasien = pasien.nama.clone();
    input.no_rm = Some(pasien.no_rm.clone());
    if let Some(no_bpjs) = pasien.no_bpjs.filter(|no| !no.is_empty()) {
        input.no_kartu = no_bpjs;
    }

    Ok(input)
}

/// SEP dari id-nya; tidak ada menjadi galat kegagalan inti.
pub async fn baca(sep_id: i64) -> Result<Sep, Galat> {
    Sep::query()
        .filter(Sep::id.eq(sep_id))
        .first()
        .await
        .map_err(dari_framework)?
        .ok_or_else(|| Galat::baru(crate::kernel::galat::JenisGalat::TidakAda, "SEP tidak ditemukan."))
}

/// Galat aturan bisnis dengan pesan persis seperti SepException lama.
fn galat_bisnis(pesan: &str) -> Galat {
    Galat::baru(crate::kernel::galat::JenisGalat::AturanBisnis, pesan)
}

/// Galat framework menjadi kegagalan inti.
fn dari_framework(galat: laravel::Error) -> Galat {
    Galat::baru(crate::kernel::galat::JenisGalat::Sistem, galat.to_string())
}
