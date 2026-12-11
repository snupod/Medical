//! Model modul `pelayanan`: kunjungan, mesin statusnya, dan hasil pemeriksaan.

use laravel::model::model;
use laravel::time::{Timestamp, civil::Date, civil::Time};
use serde_json::Value;

/// Satu kunjungan yang sudah masuk tata pelayanan.
#[model]
pub struct Pelayanan {
    pub id: i64,
    /// Nama pengguna yang terakhir menyimpan baris ini (stempel audit).
    pub user_input: Option<String>,
    pub nomor_rm: String,
    /// Aplikasi lama menyimpan id pasien, poli, dan dokter sebagai teks.
    pub pasien_id: String,
    pub nomor_register: String,
    pub tanggal_kujungan: Date,
    pub poli_id: String,
    pub dokter_id: String,
    pub kunjungan: Option<String>,
    pub status: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Mesin status satu kunjungan: tahap daftar, perawat, dokter, dan bidan.
#[model(table = "pelayanan_statuses")]
pub struct StatusKunjungan {
    pub id: i64,
    pub nomor_register: String,
    pub pasien_id: Option<i64>,
    pub tanggal_kujungan: Option<Timestamp>,
    #[default]
    pub status_daftar: i32,
    #[default]
    pub status_perawat: i32,
    #[default]
    pub status_dokter: i32,
    #[default]
    pub status_bidan: i32,
    pub waktu_panggil_dokter: Option<Timestamp>,
    pub waktu_panggil_bidan: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// SO perawat: hasil pemeriksaan perawat.
#[model(table = "pelayanan_so_perawats")]
pub struct SoPerawat {
    pub id: i64,
    pub user_input: Option<String>,
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: String,
    pub penjamin: String,
    pub tanggal_lahir: Option<Date>,
    pub umur: Option<String>,
    /// Dokumen JSON `tableData` halaman lama, dibaca apa adanya.
    pub table_data: Option<String>,
    pub sistol: Option<String>,
    pub distol: Option<String>,
    pub tensi: Option<String>,
    pub suhu: Option<String>,
    pub nadi: Option<String>,
    pub rr: Option<String>,
    pub tinggi: Option<String>,
    pub berat: Option<String>,
    pub spo2: Option<String>,
    pub lingkar_perut: Option<String>,
    pub nilai_bmi: Option<String>,
    pub status_bmi: Option<String>,
    pub jenis_alergi: Option<String>,
    pub alergi: Option<String>,
    pub eye: Option<i32>,
    pub verbal: Option<i32>,
    pub motorik: Option<i32>,
    pub kesadaran: Option<String>,
    pub summernote: Option<String>,
    pub files: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// SOAP dokter: hasil pemeriksaan dokter.
#[model(table = "pelayanan_soap_dokters")]
pub struct SoapDokter {
    pub id: i64,
    pub user_input: Option<String>,
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: String,
    pub penjamin: String,
    pub tanggal_lahir: Option<Date>,
    pub umur: Option<String>,
    pub table_data: Option<String>,
    pub sistol: Option<String>,
    pub distol: Option<String>,
    pub tensi: Option<String>,
    pub suhu: Option<String>,
    pub nadi: Option<String>,
    pub rr: Option<String>,
    pub tinggi: Option<String>,
    pub berat: Option<String>,
    pub spo2: Option<String>,
    pub lingkar_perut: Option<String>,
    pub nilai_bmi: Option<String>,
    pub status_bmi: Option<String>,
    pub jenis_alergi: Option<String>,
    pub alergi: Option<String>,
    pub eye: Option<i32>,
    pub verbal: Option<i32>,
    pub motorik: Option<i32>,
    pub htt: Option<String>,
    pub anamnesa: Option<String>,
    pub assesmen: Option<String>,
    pub expertise: Option<String>,
    pub evaluasi: Option<String>,
    pub plan: Option<String>,
    pub files: Option<String>,
    /// '1' berarti resep kosong (apotek bisa lewat), '0' menunggu apotek.
    #[default]
    pub status_apotek: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// SOAP bidan: cermin SOAP dokter untuk poli KIA.
#[model(table = "pelayanan_soap_bidans")]
pub struct SoapBidan {
    pub id: i64,
    pub user_input: Option<String>,
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: Option<String>,
    pub penjamin: Option<String>,
    pub tanggal_lahir: Option<Date>,
    pub umur: Option<String>,
    pub table_data: Option<String>,
    pub sistol: Option<String>,
    pub distol: Option<String>,
    pub tensi: Option<String>,
    pub suhu: Option<String>,
    pub nadi: Option<String>,
    pub rr: Option<String>,
    pub tinggi: Option<String>,
    pub berat: Option<String>,
    pub spo2: Option<String>,
    pub lingkar_perut: Option<String>,
    pub nilai_bmi: Option<String>,
    pub status_bmi: Option<String>,
    pub jenis_alergi: Option<String>,
    pub alergi: Option<String>,
    pub eye: Option<i32>,
    pub verbal: Option<i32>,
    pub motorik: Option<i32>,
    pub htt: Option<String>,
    pub anamnesa: Option<String>,
    pub assesmen: Option<String>,
    pub expertise: Option<String>,
    pub evaluasi: Option<String>,
    pub plan: Option<String>,
    pub files: Option<String>,
    #[default]
    pub status_apotek: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu baris obat resep SOAP dokter.
#[model(table = "pelayanan_soap_dokter_obats")]
pub struct SoapDokterObat {
    pub id: i64,
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: String,
    pub penjamin: String,
    pub tanggal_lahir: Option<Date>,
    pub penanda: String,
    pub racikan_id: Option<i64>,
    pub nama_racikan: Option<String>,
    pub nama_obat: String,
    pub jumlah_diberikan: Option<String>,
    pub instruksi: String,
    pub signa: String,
    pub signa_deskriptif: Option<String>,
    pub signa_frekuensi_obat: Option<String>,
    pub signa_frekuensi_hari: Option<String>,
    pub signa_dosis: Option<String>,
    pub signa_durasi: Option<String>,
    pub signa_durasi_satuan: Option<String>,
    pub satuan_gudang: String,
    pub satuan_signa: Option<String>,
    pub penggunaan: String,
    pub dtd: Option<String>,
    pub dtd_mode: Option<String>,
    pub dtd_satuan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu baris obat resep SOAP bidan.
#[model(table = "pelayanan_soap_bidan_obats")]
pub struct SoapBidanObat {
    pub id: i64,
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: Option<String>,
    pub penjamin: Option<String>,
    pub tanggal_lahir: Option<Date>,
    pub penanda: String,
    pub racikan_id: Option<i64>,
    pub nama_racikan: Option<String>,
    pub nama_obat: String,
    pub jumlah_diberikan: Option<String>,
    pub instruksi: String,
    pub signa: String,
    pub signa_deskriptif: Option<String>,
    pub signa_frekuensi_obat: Option<String>,
    pub signa_frekuensi_hari: Option<String>,
    pub signa_dosis: Option<String>,
    pub signa_durasi: Option<String>,
    pub signa_durasi_satuan: Option<String>,
    pub satuan_gudang: String,
    pub satuan_signa: Option<String>,
    pub penggunaan: String,
    pub dtd: Option<String>,
    pub dtd_mode: Option<String>,
    pub dtd_satuan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu baris tindakan SOAP dokter yang menunggu kasir.
#[model(table = "pelayanan_soap_dokter_tindakans")]
pub struct SoapDokterTindakan {
    pub id: i64,
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: String,
    pub penjamin: String,
    pub tanggal_lahir: Option<Date>,
    pub kode_tindakan: Option<String>,
    pub jenis_tindakan: Option<String>,
    pub kategori_tindakan: Option<String>,
    pub jenis_pelaksana: Option<String>,
    pub harga: Option<String>,
    /// 'matriks', 'master', atau 'manual' (jejak kepatuhan harga).
    pub sumber_tarif: Option<String>,
    pub nomor_sk: Option<String>,
    pub tanggal_sk: Option<Date>,
    /// '0' berarti menunggu kasir.
    #[default]
    pub status_kasir: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu baris tindakan SOAP bidan yang menunggu kasir.
#[model(table = "pelayanan_soap_bidan_tindakans")]
pub struct SoapBidanTindakan {
    pub id: i64,
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: Option<String>,
    pub penjamin: Option<String>,
    pub tanggal_lahir: Option<Date>,
    pub kode_tindakan: Option<String>,
    pub jenis_tindakan: Option<String>,
    pub kategori_tindakan: Option<String>,
    pub jenis_pelaksana: Option<String>,
    pub harga: Option<String>,
    pub sumber_tarif: Option<String>,
    pub nomor_sk: Option<String>,
    pub tanggal_sk: Option<Date>,
    /// '0' berarti menunggu kasir.
    #[default]
    pub status_kasir: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Diagnosa SOAP dokter: satu baris gabungan ICD-10 dan ICD-9.
#[model(table = "pelayanan_soap_dokter_icds")]
pub struct SoapDokterIcd {
    pub id: i64,
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: String,
    pub penjamin: String,
    pub tanggal_lahir: Option<Date>,
    pub nama_icd10: Option<String>,
    pub kode_icd10: Option<String>,
    pub priority_icd10: Option<String>,
    pub nama_icd9: Option<String>,
    pub kode_icd9: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Diagnosa SOAP bidan: satu baris gabungan ICD-10 dan ICD-9.
#[model(table = "pelayanan_soap_bidan_icds")]
pub struct SoapBidanIcd {
    pub id: i64,
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: Option<String>,
    pub penjamin: Option<String>,
    pub tanggal_lahir: Option<Date>,
    pub nama_icd10: Option<String>,
    pub kode_icd10: Option<String>,
    pub priority_icd10: Option<String>,
    pub nama_icd9: Option<String>,
    pub kode_icd9: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu baris diet SOAP dokter.
#[model(table = "pelayanan_soap_dokter_diets")]
pub struct SoapDokterDiet {
    pub id: i64,
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: String,
    pub penjamin: String,
    pub tanggal_lahir: Option<Date>,
    pub jenis_diet: Option<String>,
    pub jenis_diet_makanan: Option<String>,
    pub jenis_diet_makanan_tidak: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu baris diet SOAP bidan.
#[model(table = "pelayanan_soap_bidan_diets")]
pub struct SoapBidanDiet {
    pub id: i64,
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: Option<String>,
    pub penjamin: Option<String>,
    pub tanggal_lahir: Option<Date>,
    pub jenis_diet: Option<String>,
    pub jenis_diet_makanan: Option<String>,
    pub jenis_diet_makanan_tidak: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Konfirmasi berkas setelah permintaan radiologi/laboratorium.
#[model(table = "pelayanan_soap_konfirmasi")]
pub struct SoapKonfirmasi {
    pub id: i64,
    pub user_input: Option<String>,
    pub nomor_rm: String,
    pub nama: String,
    pub no_rawat: String,
    pub seks: Option<String>,
    pub penjamin: Option<String>,
    pub tanggal_lahir: Option<String>,
    pub umur: Option<String>,
    pub keterangan: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu berkas konfirmasi yang disimpan pada disk `public`.
#[model(table = "pelayanan_soap_konfirmasi_files")]
pub struct SoapKonfirmasiFile {
    pub id: i64,
    pub konfirmasi_id: i64,
    pub original_name: String,
    pub stored_path: String,
    pub mime_type: Option<String>,
    pub size_kb: Option<i64>,
    pub description: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Permintaan pemeriksaan penunjang atau surat oleh dokter/bidan.
#[model(table = "pelayanan_permintaans")]
pub struct Permintaan {
    pub id: i64,
    pub user_input: Option<String>,
    pub nomor_rm: Option<String>,
    pub no_rawat: String,
    pub jenis_permintaan: String,
    pub judul: Option<String>,
    pub keterangan: Option<String>,
    pub detail_permintaan: Option<String>,
    pub tanggal_permintaan: Option<Timestamp>,
    /// 0 draf, 1 diajukan, 2 diproses, 3 selesai/cetak.
    #[default]
    pub status: i32,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu permintaan yang sudah pernah dicetak.
#[model(table = "permintaan_cetak")]
pub struct PermintaanCetak {
    pub id: i64,
    pub no_rawat: String,
    pub nomor_rm: Option<String>,
    pub jenis_permintaan: String,
    pub detail_permintaan: Option<String>,
    pub judul: Option<String>,
    pub keterangan: Option<String>,
    /// 'draft', 'printed', atau 'cancelled'.
    #[default]
    pub status: String,
    pub tanggal_cetak: Option<Timestamp>,
    pub created_by: Option<String>,
    pub printed_by: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Header rujukan; revisinya membuat baris detail baru.
#[model(table = "pelayanan_rujukan")]
pub struct Rujukan {
    pub id: i64,
    pub nomor_rm: String,
    pub nomor_register: String,
    pub penjamin: Option<String>,
    pub tanggal_rujukan: Option<Date>,
    pub user_input_id: Option<String>,
    pub user_input_name: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu revisi isi rujukan.
#[model(table = "pelayanan_rujukan_detail")]
pub struct RujukanDetail {
    pub id: i64,
    pub pelayanan_rujukan_id: i64,
    pub jenis_rujukan: Option<String>,
    pub tujuan_rujukan: Option<String>,
    pub opsi_rujukan: Option<String>,
    pub sarana: Option<String>,
    pub kategori_rujukan: Option<String>,
    pub alasan_tacc: Option<String>,
    pub spesialis_kode: Option<String>,
    pub sub_spesialis: Option<String>,
    pub tujuan_rujukan_spesialis: Option<String>,
    pub igd_rujukan_khusus: Option<String>,
    pub subspesialis_khusus: Option<String>,
    pub tanggal_rujukan_khusus: Option<Date>,
    pub tujuan_rujukan_khusus: Option<String>,
    pub nama_faskes: Option<String>,
    pub alamat_faskes: Option<String>,
    pub telepon_faskes: Option<String>,
    pub kelas: Option<String>,
    pub kecamatan: Option<String>,
    pub jarak: Option<String>,
    pub jam_buka: Option<String>,
    pub kapasitas: Option<String>,
    pub jumlah_rujukan: Option<String>,
    pub persentase_kapasitas: Option<String>,
    pub rujukan_lanjut: Option<String>,
    pub kode_sip: Option<String>,
    pub response_bpjs: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu gigi pada odontogram kunjungan.
#[model(table = "odontogram")]
pub struct Odontogram {
    pub id: i64,
    pub user_input: Option<String>,
    pub nomor_rm: Option<String>,
    pub nama: Option<String>,
    pub no_rawat: String,
    pub seks: Option<String>,
    pub penjamin: Option<String>,
    pub tanggal_lahir: Option<Date>,
    pub tooth_number: String,
    pub diagnosis_code: String,
    pub diagnosis_name: Option<String>,
    pub procedure_code: Option<String>,
    pub procedure_name: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu visite dokter.
#[model]
pub struct Visite {
    pub id: i64,
    pub pendaftaran_id: Option<i64>,
    pub pasien_id: Option<i64>,
    pub dokter_id: i64,
    pub tanggal: Date,
    pub jam: Option<Time>,
    pub catatan: Option<String>,
    /// 'terjadwal', 'selesai', atau 'batal'.
    #[default]
    pub status: String,
    pub dibuat_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu surat medis yang diterbitkan atas satu kunjungan; isinya spesifik per jenis.
#[model]
pub struct Surat {
    pub id: i64,
    /// Nomor dokumen `ymd-0001` dari pencacah `nomor_dokumens`.
    pub nomor: String,
    pub pendaftaran_id: i64,
    /// sakit | sehat | kelahiran | opname | transfer
    pub jenis: String,
    pub tanggal: Timestamp,
    /// Isi spesifik per jenis (hari sakit, diagnosis, data bayi, dsb.).
    pub detail: Value,
    pub petugas: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Rekonsiliasi obat satu titik atas satu kunjungan; daftar obatnya JSON.
#[model(table = "pelayanan_rekonsiliasi_obats")]
pub struct RekonsiliasiObat {
    pub id: i64,
    pub pendaftaran_id: i64,
    /// admisi | discharge | transfer
    pub titik: String,
    /// Larik obat {name, dosis, rute, frekuensi, berlanjut}.
    pub daftar: Value,
    pub catatan: Option<String>,
    pub dibuat_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Skala penilaian satu tabel (Morse dulu): komponen JSON, skor dihitung server.
#[model(table = "pelayanan_penilaians")]
pub struct Penilaian {
    pub id: i64,
    pub pendaftaran_id: i64,
    /// morse | barthel | dekubitus | dst. (nama skala terdaftar).
    pub jenis_skala: String,
    /// Jawaban per komponen: {nama_komponen: nilai}.
    pub komponen: Value,
    /// Dihitung server; `None` berarti skala belum punya aturan skor otomatis.
    pub skor: Option<i32>,
    pub kesimpulan: Option<String>,
    pub dibuat_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu entri CPPT atas satu kunjungan; entri final terkunci dan koreksi menjadi entri baru.
#[model]
pub struct Cppt {
    pub id: i64,
    pub pendaftaran_id: i64,
    pub pasien_id: Option<i64>,
    /// Profesional yang menulis entri.
    pub oleh: Option<i64>,
    /// draf | final
    #[default]
    pub status: String,
    pub subjektif: Option<String>,
    pub objektif: Option<String>,
    pub asesmen: Option<String>,
    pub rencana: Option<String>,
    /// Koreksi merujuk entri lama agar riwayat tidak hilang.
    pub mengoreksi_cppt_id: Option<i64>,
    pub diverifikasi_oleh: Option<i64>,
    pub diverifikasi_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu triase IGD beserta skor GCS dan tanda vitalnya; skor dihitung server.
#[model]
pub struct Triase {
    pub id: i64,
    pub pendaftaran_id: i64,
    pub pasien_id: Option<i64>,
    pub gcs_mata: Option<i8>,
    pub gcs_verbal: Option<i8>,
    pub gcs_motorik: Option<i8>,
    pub gcs: Option<i8>,
    pub kesadaran: Option<String>,
    pub sistolik: Option<i16>,
    pub diastolik: Option<i16>,
    pub frek_nafas: Option<i16>,
    pub frek_nadi: Option<i16>,
    pub suhu: Option<laravel::numeric::Decimal>,
    pub saturasi: Option<i16>,
    pub skala_nyeri: Option<i8>,
    /// resusitasi | emergency | urgent | less_urgent | non_urgent | doa
    pub tingkat: Option<String>,
    pub alasan_tingkat: Option<String>,
    /// Kolom asli `final`; `final_hasil` menghindari bentrok nama field.
    #[column("final")]
    #[default]
    pub final_hasil: bool,
    pub dibuat_oleh: Option<i64>,
    pub final_oleh: Option<i64>,
    pub final_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu operasi bedah; durasi dihitung server, implan wajib nomor serinya. Sumber data RL 4a.
#[model]
pub struct Operasi {
    pub id: i64,
    pub pendaftaran_id: i64,
    pub pasien_id: Option<i64>,
    pub operator: Option<i64>,
    pub asisten_operator: Option<i64>,
    pub operator_anastesi: Option<i64>,
    pub jenis_operasi: Option<String>,
    /// elective | emergency | cito
    pub golongan_operasi: Option<String>,
    pub nama_operasi: String,
    pub tanggal_mulai: Timestamp,
    pub tanggal_selesai: Option<Timestamp>,
    /// Dihitung server dari selisih mulai dan selesai.
    pub durasi_menit: Option<i64>,
    pub pre_bedah: Option<String>,
    pub pasca_bedah: Option<String>,
    pub laporan_operasi: Option<String>,
    pub alasan_pembatalan: Option<String>,
    pub komplikasi: Option<String>,
    #[default]
    pub menggunakan_implan: bool,
    pub jenis_implan: Option<String>,
    pub nama_implan: Option<String>,
    pub no_seri_implan: Option<String>,
    pub perdarahan: Option<i8>,
    /// dijadwalkan | dalam_proses | selesai | batal
    #[default]
    pub status: String,
    pub dibuat_oleh: Option<i64>,
    pub diverifikasi_oleh: Option<i64>,
    pub diverifikasi_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Pemeriksaan kehamilan atas satu kunjungan obstetri.
#[model(table = "obstetri_pemeriksaans")]
pub struct ObstetriPemeriksaan {
    pub id: i64,
    pub pendaftaran_id: i64,
    pub pasien_id: Option<i64>,
    pub usia_gestasi_minggu: Option<i8>,
    pub metode_rencana_lahir: Option<String>,
    pub gravidah: Option<i8>,
    pub paritas: Option<i8>,
    pub detak_jantung_janin: Option<i16>,
    pub posisi_janin: Option<String>,
    pub catatan: Option<String>,
    pub oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu persalinan; caranya enum terdaftar dan tanggal persalinannya sumber RL 4b.
#[model(table = "persalinans")]
pub struct Persalinan {
    pub id: i64,
    pub pendaftaran_id: i64,
    pub pasien_id: Option<i64>,
    /// spontan | forseps | vacuum | sectio_caesarea
    pub cara: String,
    pub tanggal_persalinan: Timestamp,
    pub umur_gestasi_minggu: Option<i8>,
    pub penyulit_maternal: Option<String>,
    pub penyulit_neonatal: Option<String>,
    pub oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu bayi yang lahir dari satu persalinan; sumber data RL 4b.
#[model(table = "kelahirans")]
pub struct Kelahiran {
    pub id: i64,
    pub persalinan_id: i64,
    pub nama_bayi: String,
    /// L | P
    pub jenis_kelamin: String,
    pub panjang_cm: Option<i16>,
    pub berat_gram: Option<i32>,
    pub astat_bayi: Option<String>,
    pub nama_ayah: Option<String>,
    pub nama_ibu: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Definisi satu paket audit keselamatan pasien (12 paket Kemenkes).
#[model]
pub struct AuditBundle {
    pub id: i64,
    pub nama: String,
    /// Kode paket, mis. `IADP`, unik di database.
    pub kode: String,
    pub deskripsi: Option<String>,
    #[default]
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu pertanyaan pada satu paket audit.
#[model]
pub struct AuditBundleItem {
    pub id: i64,
    pub audit_bundle_id: i64,
    pub pertanyaan: String,
    #[default]
    pub urutan: i8,
    #[default]
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Hasil satu audit beserta jawaban JSON dan skor yang dihitung server.
#[model]
pub struct AuditBundleHasil {
    pub id: i64,
    pub audit_bundle_id: i64,
    pub tanggal: Date,
    /// Bangsal/poli/unit tempat audit dijalankan.
    pub lokasi: Option<String>,
    /// Terisi bila audit ber-tautkan satu kunjungan.
    pub nomor_register: Option<String>,
    /// Larik jawaban sah [{item_id, ya, tidak_aplikabel}].
    pub jawaban: Value,
    pub skor_persen: i8,
    pub catatan: Option<String>,
    pub petugas_id: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
