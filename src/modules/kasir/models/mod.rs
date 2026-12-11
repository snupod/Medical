//! Model modul `kasir`: transaksi pembayaran, tagihan, dana pasien, billing, dan tutup kas.

use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

/// Transaksi pembayaran satu faktur kasir.
#[model]
pub struct Kasir {
    pub id: i64,
    pub kode_faktur: String,
    pub no_rawat: Option<String>,
    pub pasien_id: Option<i64>,
    pub no_rm: String,
    pub nama: String,
    pub sex: Option<String>,
    pub usia: Option<String>,
    pub alamat: Option<String>,
    pub poli_id: Option<i64>,
    pub poli: String,
    pub dokter_id: Option<i64>,
    pub dokter: Option<String>,
    pub jenis_perawatan: String,
    pub penjamin_id: Option<i64>,
    pub penjamin: String,
    pub tanggal: Date,
    pub sub_total: Decimal,
    pub potongan_harga: Decimal,
    pub administrasi: Decimal,
    pub materai: Decimal,
    pub total: Decimal,
    pub kembalian: Decimal,
    pub payment_method_1: Option<String>,
    pub payment_nominal_1: Option<Decimal>,
    pub payment_type_1: Option<String>,
    pub payment_ref_1: Option<String>,
    pub payment_method_2: Option<String>,
    pub payment_nominal_2: Option<Decimal>,
    pub payment_type_2: Option<String>,
    pub payment_ref_2: Option<String>,
    pub payment_method_3: Option<String>,
    pub payment_nominal_3: Option<Decimal>,
    pub payment_type_3: Option<String>,
    pub payment_ref_3: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Satu baris rincian faktur: tindakan, obat, atau diskon.
#[model]
pub struct KasirDetail {
    pub id: i64,
    pub kode_faktur: String,
    pub no_rawat: Option<String>,
    pub no_rm: String,
    pub nama_obat_tindakan: Option<String>,
    pub harga_obat_tindakan: Option<Decimal>,
    pub pelaksana: Option<String>,
    pub qty: Decimal,
    pub subtotal: Decimal,
    pub nama_diskon: Option<String>,
    pub harga_diskon: Option<Decimal>,
    pub total: Decimal,
    pub tanggal: Date,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Tagihan pasien; terkunci setelah dibayar dan tidak dapat diubah lagi.
#[model(table = "pembayaran_tagihans")]
pub struct Tagihan {
    pub id: i64,
    pub nomor: String,
    pub tanggal: Timestamp,
    pub jenis: u32,
    pub pembulatan: Decimal,
    pub potongan: Decimal,
    pub ppn: Decimal,
    pub total: Decimal,
    pub terkunci: bool,
    pub dikunci_oleh: Option<i64>,
    pub dikunci_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Kunjungan yang dinaungi satu tagihan.
#[model(table = "pembayaran_tagihan_pendaftarans")]
pub struct TagihanPendaftaran {
    pub id: i64,
    pub pembayaran_tagihan_id: i64,
    pub pendaftaran_id: i64,
}

/// Komponen kategori pendanaan satu tagihan.
#[model(table = "pembayaran_tagihan_komponens")]
pub struct TagihanKomponen {
    pub id: i64,
    pub pembayaran_tagihan_id: i64,
    pub kategori: String,
    pub total: Decimal,
}

/// Diskon pada tagihan; diskon dokter wajib menyebut dokter penyetujuinya.
#[model(table = "pembayaran_diskons")]
pub struct Diskon {
    pub id: i64,
    pub pembayaran_tagihan_id: i64,
    pub jenis: String,
    pub dokter_id: Option<i64>,
    pub total: Decimal,
    pub alasan: String,
    pub petugas: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Piutang pasien: terbuka, selesai, atau batal.
#[model(table = "pembayaran_piutangs")]
pub struct Piutang {
    pub id: i64,
    pub nomor: String,
    pub pasien_id: Option<i64>,
    pub pembayaran_tagihan_id: Option<i64>,
    pub total: Decimal,
    pub terbayar: Decimal,
    pub status: String,
    pub tanggal: Timestamp,
    pub keterangan: Option<String>,
    pub buat_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Angsuran piutang; urutannya unik per piutang.
#[model(table = "pembayaran_piutang_angsurans")]
pub struct PiutangAngsuran {
    pub id: i64,
    pub pembayaran_piutang_id: i64,
    pub urutan: u32,
    pub nominal: Decimal,
    pub tanggal: Timestamp,
    pub petugas: Option<i64>,
}

/// Kartu deposit pasien: setor atau tarik dengan saldo berjalan.
#[model(table = "pembayaran_deposits")]
pub struct Deposit {
    pub id: i64,
    pub nomor: String,
    pub pasien_id: Option<i64>,
    pub jenis: String,
    pub nominal: Decimal,
    pub saldo: Decimal,
    pub tanggal: Timestamp,
    pub referensi: Option<String>,
    pub petugas: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Virtual account tagihan: terbit, dibayar, kedaluwarsa, atau batal.
#[model(table = "pembayaran_virtual_accounts")]
pub struct VirtualAccount {
    pub id: i64,
    pub nomor: String,
    pub pembayaran_tagihan_id: Option<i64>,
    pub pasien_id: Option<i64>,
    pub akun: String,
    pub sub_akun: Option<String>,
    pub nominal: Decimal,
    pub bank: Option<String>,
    pub status: String,
    pub berakhir_pada: Option<Timestamp>,
    pub dibayar_pada: Option<Timestamp>,
    pub dibayar_nominal: Option<Decimal>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Gabungan billing rawat inap: akomodasi, visite, tindakan, dan obat.
#[model]
pub struct BillingGabungan {
    pub id: i64,
    pub pendaftaran_id: i64,
    pub pasien_id: Option<i64>,
    pub tanggal_masuk: Date,
    pub tanggal_keluar: Option<Date>,
    pub ruang_id: Option<i64>,
    pub nama_ruang: Option<String>,
    pub kelas: Option<String>,
    pub total_akomodasi: Decimal,
    pub total_visite: Decimal,
    pub total_tindakan: Decimal,
    pub total_obat: Decimal,
    pub total: Decimal,
    pub status: String,
    pub tagihan_id: Option<i64>,
    pub dibuat_oleh: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Penutupan kas harian; rekannya beku agar laporan lampau tidak berubah.
#[model]
pub struct KasirTutup {
    pub id: i64,
    pub tanggal: Date,
    pub jumlah_transaksi: u32,
    pub total_tagihan: Decimal,
    pub tunai: Decimal,
    pub non_tunai: Decimal,
    pub kas_awal: Decimal,
    pub kas_diharapkan: Decimal,
    pub kas_aktual: Option<Decimal>,
    pub selisih: Option<Decimal>,
    pub catatan: Option<String>,
    pub ditutup_oleh: Option<i64>,
    pub ditutup_pada: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
