//! Model modul `pasien`.

use laravel::model::model;

use laravel::time::Timestamp;

use super::domain::DataWajib;

/// Pasien. Kolom yang berisi id data induk adalah kunci asing bernama jelas; aplikasi lama
/// menyimpannya sebagai teks atau bilangan tanpa kunci asing (lihat `PERUBAHAN`).
#[model]
pub struct Pasien {
    pub id: i64,
    /// Nama pengguna yang terakhir menyimpan (stempel audit).
    pub user_input: Option<String>,
    pub uuid: String,
    pub no_rm: String,
    pub nik: Option<String>,
    pub nama: String,
    pub tempat_lahir: Option<String>,
    pub tanggal_lahir: Option<jiff::civil::Date>,
    /// `L` atau `P`; dipakai rentang rujukan laboratorium.
    pub jenis_kelamin: Option<String>,
    pub kode_ihs: Option<String>,
    pub no_bpjs: Option<String>,
    pub tgl_exp_bpjs: Option<String>,
    pub kelas_bpjs: Option<String>,
    pub jenis_peserta_bpjs: Option<String>,
    pub provide: Option<String>,
    pub kodeprovide: Option<String>,
    pub hubungan_keluarga: Option<String>,
    pub alamat: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
    pub kode_pos: Option<String>,
    pub provinsi_kode: Option<String>,
    pub kabupaten_kode: Option<String>,
    pub kecamatan_kode: Option<String>,
    pub desa_kode: Option<String>,
    pub telepon: Option<String>,
    pub kewarganegaraan: String,
    /// 1 berarti data belum lengkap, 2 berarti sudah terverifikasi (`domain::Verifikasi`).
    pub verifikasi: Option<i64>,
    /// Pasien sudah menandatangani persetujuan umum.
    #[default]
    pub gen_const: bool,
    pub penjamin_2_no: Option<String>,
    pub penjamin_3_no: Option<String>,
    /// Nama berkas foto pada disk `pasien`.
    pub foto: Option<String>,
    pub pst_prol: Option<String>,
    pub pst_prb: Option<String>,
    pub kelamin_id: Option<i64>,
    pub goldar_id: Option<i64>,
    pub agama_id: Option<i64>,
    pub pernikahan_id: Option<i64>,
    pub pendidikan_id: Option<i64>,
    pub pekerjaan_id: Option<i64>,
    pub suku_id: Option<i64>,
    pub bahasa_id: Option<i64>,
    pub bangsa_id: Option<i64>,
    pub penjamin_2_asuransi_id: Option<i64>,
    pub penjamin_3_asuransi_id: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu entri riwayat pasien; `history` adalah dokumen JSON utuh dari modul yang mencatat.
#[model]
pub struct PasienHistory {
    pub id: i64,
    pub user_input: Option<String>,
    pub no_rm: String,
    pub nama: String,
    pub history: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Data wajib sebagaimana tersimpan pada baris pasien.
impl From<&Pasien> for DataWajib {
    fn from(p: &Pasien) -> Self {
        Self {
            tempat_lahir: p.tempat_lahir.clone(),
            tanggal_lahir: p.tanggal_lahir,
            provinsi_kode: p.provinsi_kode.clone(),
            kabupaten_kode: p.kabupaten_kode.clone(),
            kecamatan_kode: p.kecamatan_kode.clone(),
            desa_kode: p.desa_kode.clone(),
            rt: p.rt.clone(),
            rw: p.rw.clone(),
            kode_pos: p.kode_pos.clone(),
            alamat: p.alamat.clone(),
            kelamin_id: p.kelamin_id,
            goldar_id: p.goldar_id,
            pernikahan_id: p.pernikahan_id,
            kewarganegaraan: Some(p.kewarganegaraan.clone()),
            agama_id: p.agama_id,
            pendidikan_id: p.pendidikan_id,
            pekerjaan_id: p.pekerjaan_id,
            telepon: p.telepon.clone(),
            suku_id: p.suku_id,
            bangsa_id: p.bangsa_id,
            bahasa_id: p.bahasa_id,
        }
    }
}
