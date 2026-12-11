//! Aturan kasir yang murni: tagihan, kembalian, diskon, piutang, deposit, virtual account, dan
//! tutup kas. Tanpa framework; waktu, kunci, dan penyimpanan diserahkan pemanggil.

use crate::kernel::galat::{Galat, JenisGalat};

/// Kategori komponen tagihan yang sah, seperti daftar pada validasi aplikasi lama.
pub const KATEGORI: &[&str] = &[
    "administrasi",
    "prosedur_non_bedah",
    "prosedur_bedah",
    "konsultasi",
    "tenaga_ahli",
    "keperawatan",
    "penunjang",
    "radiologi",
    "laboratorium",
    "bank_darah",
    "rehab_medik",
    "akomodasi",
    "akomodasi_intensif",
    "obat",
    "alkes",
    "bmhp",
    "sewa_alat",
];

/// Kategori sah menurut kode yang dikirim; `None` berarti tak dikenal.
pub fn kategori_dari_kode(kode: &str) -> Option<Kategori> {
    KATEGORI.iter().position(|k| *k == kode).map(Kategori)
}

/// Satu kategori komponen; dibedakan dengan urutannya pada daftar [`KATEGORI`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kategori(pub usize);

impl Kategori {
    /// Kode kategori seperti yang dikirim halaman lama.
    pub fn kode(self) -> &'static str {
        KATEGORI[self.0]
    }
}

/// Jenis diskon pada tagihan, mengikuti pembagian pengurang laporan keuangan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JenisDiskon {
    Umum,
    Administrasi,
    Dokter,
    Sarana,
    Paramedis,
}

impl JenisDiskon {
    /// Kode yang dikirim halaman lama.
    pub fn dari_kode(kode: &str) -> Option<Self> {
        match kode {
            "umum" => Some(Self::Umum),
            "administrasi" => Some(Self::Administrasi),
            "dokter" => Some(Self::Dokter),
            "sarana" => Some(Self::Sarana),
            "paramedis" => Some(Self::Paramedis),
            _ => None,
        }
    }

    /// Diskon yang datang dari keputusan dokter wajib menyebut dokter penyetujunya.
    pub fn dari_dokter(self) -> bool {
        self == Self::Dokter
    }
}

/// Status piutang.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusPiutang {
    Terbuka,
    Selesai,
    Batal,
}

impl StatusPiutang {
    pub fn dari_kode(kode: &str) -> Option<Self> {
        match kode {
            "terbuka" => Some(Self::Terbuka),
            "selesai" => Some(Self::Selesai),
            "batal" => Some(Self::Batal),
            _ => None,
        }
    }

    pub fn kode(self) -> &'static str {
        match self {
            Self::Terbuka => "terbuka",
            Self::Selesai => "selesai",
            Self::Batal => "batal",
        }
    }
}

/// Status virtual account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusVirtualAccount {
    Terbit,
    Dibayar,
    Kedaluwarsa,
    Batal,
}

impl StatusVirtualAccount {
    pub fn dari_kode(kode: &str) -> Option<Self> {
        match kode {
            "terbit" => Some(Self::Terbit),
            "dibayar" => Some(Self::Dibayar),
            "kedaluwarsa" => Some(Self::Kedaluwarsa),
            "batal" => Some(Self::Batal),
            _ => None,
        }
    }

    pub fn kode(self) -> &'static str {
        match self {
            Self::Terbit => "terbit",
            Self::Dibayar => "dibayar",
            Self::Kedaluwarsa => "kedaluwarsa",
            Self::Batal => "batal",
        }
    }
}

/// Keadaan satu tagihan yang dibutuhkan aturan total bersih.
#[derive(Clone, Copy, Debug, Default)]
pub struct KeadaanTagihan {
    pub jumlah_komponen: f64,
    pub potongan: f64,
    pub ppn: f64,
}

/// Total bersih tagihan: komponen dikurangi potongan, ditambah PPN.
pub fn total_tagihan(keadaan: KeadaanTagihan) -> f64 {
    bulat2(keadaan.jumlah_komponen - keadaan.potongan + keadaan.ppn)
}

/// Pembulatan ke atas ke kelipatan konfigurasi; nol bila sudah pas atau kelipatannya nol.
pub fn pembulatan(total: f64, kelipatan: i64) -> f64 {
    if kelipatan <= 0 || total <= 0.0 {
        return 0.0;
    }
    let kelipatan = kelipatan as f64;
    let sisa = total % kelipatan;
    if sisa > 0.0 { bulat2(kelipatan - sisa) } else { 0.0 }
}

/// Uraian pembayaran tiga kanal yang dikirim form kasir.
#[derive(Clone, Copy, Debug, Default)]
pub struct PembayaranKanal {
    pub nominal_1: f64,
    pub nominal_2: f64,
    pub nominal_3: f64,
}

/// Kembalian dan kekurangan yang dihitung server: klien tidak boleh menentukan tandanya.
/// Kembalian nol bila pembayaran tidak melebihi tagihan; kekurangan nol bila sudah lunas.
pub fn kembalian_dan_kurang(tagihan: f64, dibayar: PembayaranKanal) -> (f64, f64) {
    let total_bayar = dibayar.nominal_1 + dibayar.nominal_2 + dibayar.nominal_3;
    let kembalian = (total_bayar - tagihan).max(0.0);
    let kurang = (tagihan - total_bayar).max(0.0);
    (bulat2(kembalian), bulat2(kurang))
}

/// Keadaan piutang untuk aturan angsuran.
#[derive(Clone, Copy, Debug)]
pub struct KeadaanPiutang {
    pub status: StatusPiutang,
    pub total: f64,
    pub terbayar: f64,
}

/// Angsuran ditolak bila piutang tidak terbuka atau nominalnya melebihi sisa.
pub fn cek_angsuran(piutang: KeadaanPiutang, nominal: f64) -> Result<(), Galat> {
    if nominal <= 0.0 {
        return Err(galat_aturan("Nominal harus lebih besar dari nol."));
    }
    if piutang.status != StatusPiutang::Terbuka {
        return Err(galat_aturan(
            "Piutang sudah selesai atau batal; tidak menerima angsuran baru.",
        ));
    }
    if piutang.terbayar + nominal > piutang.total {
        return Err(galat_aturan("Angsuran melebihi sisa piutang."));
    }
    Ok(())
}

/// Keadaan deposit untuk aturan penarikan.
#[derive(Clone, Copy, Debug)]
pub struct KeadaanDeposit {
    pub saldo: f64,
}

/// Penarikan ditolak bila saldo tidak mencukupi; setor selalu menerima nominal positif.
pub fn cek_deposit(keadaan: KeadaanDeposit, nominal: f64) -> Result<(), Galat> {
    if nominal <= 0.0 {
        return Err(galat_aturan("Nominal harus lebih besar dari nol."));
    }
    if nominal > keadaan.saldo {
        return Err(galat_aturan("Saldo deposit pasien tidak mencukupi untuk penarikan."));
    }
    Ok(())
}

/// Keadaan virtual account untuk aturan pembayaran.
#[derive(Clone, Copy, Debug)]
pub struct KeadaanVa {
    pub status: StatusVirtualAccount,
    pub nominal: f64,
    /// Tanggal (detik) kedaluwarsa VA bila ada, dibandingkan waktu sekarang.
    pub berakhir_pada: Option<i64>,
    pub sekarang: i64,
}

/// Pembayaran VA: hanya VA terbit yang masih berlaku, dan nominal wajib cocok persis.
pub fn cek_va_terbayar(keadaan: KeadaanVa, dibayar: f64) -> Result<(), Galat> {
    if keadaan.status != StatusVirtualAccount::Terbit {
        return Err(galat_aturan(
            "Virtual account sudah tidak terbit; statusnya tidak dapat diubah.",
        ));
    }
    if keadaan.berakhir_pada.is_some_and(|batas| keadaan.sekarang >= batas) {
        return Err(galat_aturan(
            "Virtual account sudah tidak terbit; statusnya tidak dapat diubah.",
        ));
    }
    if (dibayar - keadaan.nominal).abs() > 0.001 {
        return Err(galat_aturan("Nominal bayar tidak sesuai nominal virtual account."));
    }
    Ok(())
}

/// Keadaan billing gabungan untuk aturan penggabungan periode perawatan.
#[derive(Clone, Copy, Debug)]
pub struct KeadaanBilling {
    pub tanggal_masuk: i64,
    /// Tanggal keluar bila diisi; hari itu juga bila tidak.
    pub tanggal_keluar: Option<i64>,
}

/// Hasil penggabungan billing: komponen yang terisi.
#[derive(Clone, Copy, Debug)]
pub struct HasilBilling {
    pub akomodasi: f64,
    pub total: f64,
}

/// Jumlah hari perawatan minimal satu hari; akomodasi tarif per hari dikali jumlah hari.
pub fn hitung_billing(
    keadaan: KeadaanBilling,
    tarif_per_hari: f64,
    visite: f64,
    tindakan: f64,
    obat: f64,
) -> Result<HasilBilling, Galat> {
    let keluar = keadaan.tanggal_keluar.unwrap_or(keadaan.tanggal_masuk);
    if keluar < keadaan.tanggal_masuk {
        return Err(galat_aturan("Tanggal keluar tidak boleh sebelum tanggal masuk."));
    }
    let jumlah_hari = (keluar - keadaan.tanggal_masuk).max(1);
    let akomodasi = bulat2(tarif_per_hari * jumlah_hari as f64);
    Ok(HasilBilling {
        akomodasi,
        total: bulat2(akomodasi + visite + tindakan + obat),
    })
}

/// Keadaan transaksi kasir satu hari untuk tutup kas.
#[derive(Clone, Debug)]
pub struct TransaksiHari {
    pub total: f64,
    /// Tiga kanal nominal pembayaran; nol berarti tidak dipakai.
    pub nominal: [f64; 3],
    /// Tiga kanal metode pembayaran; `cash` masuk tunai, sisanya non-tunai.
    pub metode: [Option<String>; 3],
}

/// Rekap satu tanggal: jumlah transaksi, total tagihan, uang tunai, dan non-tunai.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RekapHari {
    pub jumlah_transaksi: u32,
    pub total_tagihan: f64,
    pub tunai: f64,
    pub non_tunai: f64,
}

/// Jumlahkan rekap transaksi hari itu; nominal lama berformat Indonesia sehingga diurai dulu.
pub fn rekap_hari(transaksi: &[TransaksiHari]) -> RekapHari {
    let mut rekap = RekapHari::default();
    for t in transaksi {
        rekap.jumlah_transaksi += 1;
        rekap.total_tagihan = bulat2(rekap.total_tagihan + t.total);
        for (nominal, metode) in t.nominal.iter().zip(t.metode.iter()) {
            if *nominal <= 0.0 {
                continue;
            }
            if metode.as_deref().is_some_and(|m| m.eq_ignore_ascii_case("cash")) {
                rekap.tunai = bulat2(rekap.tunai + nominal);
            } else {
                rekap.non_tunai = bulat2(rekap.non_tunai + nominal);
            }
        }
    }
    rekap
}

/// Kas diharapkan = kas awal + uang tunai; selisih dihitung bila jumlah fisik diisi.
pub fn kas_diharapkan_dan_selisih(kas_awal: f64, tunai: f64, kas_aktual: Option<f64>) -> (f64, Option<f64>) {
    let diharapkan = bulat2(kas_awal + tunai);
    (diharapkan, kas_aktual.map(|aktual| bulat2(aktual - diharapkan)))
}

/// Tanggal tutup kas wajib berformat YYYY-MM-DD.
pub fn cek_tanggal_tutup(tanggal: &str) -> Result<(), Galat> {
    if tanggal.len() != 10 || tanggal.as_bytes()[4] != b'-' || tanggal.as_bytes()[7] != b'-' {
        return Err(galat_aturan(
            "Tanggal tutup kas tidak valid. Gunakan format YYYY-MM-DD.",
        ));
    }
    let angka = |bagian: &str| bagian.len() == 2 && bagian.bytes().all(|b| b.is_ascii_digit());
    if !(tanggal[..4].bytes().all(|b| b.is_ascii_digit()) && angka(&tanggal[5..7]) && angka(&tanggal[8..])) {
        return Err(galat_aturan(
            "Tanggal tutup kas tidak valid. Gunakan format YYYY-MM-DD.",
        ));
    }
    Ok(())
}

/// Urai nominal berformat Indonesia ("50.000", "1.234,50") menjadi angka, seperti pembaca
/// tutup kas aplikasi lama.
pub fn urai_nominal(nilai: &str) -> f64 {
    let nilai = nilai.trim();
    if nilai.is_empty() {
        return 0.0;
    }
    let punya_titik = nilai.contains('.');
    let punya_koma = nilai.contains(',');
    let rapi = if punya_titik && punya_koma {
        nilai.replace('.', "").replace(',', ".")
    } else if punya_koma {
        nilai.replace(',', ".")
    } else {
        nilai.replace('.', "")
    };
    rapi.parse::<f64>().unwrap_or(0.0)
}

/// Pembulatan dua desimal untuk nominal uang.
pub fn bulat2(nilai: f64) -> f64 {
    (nilai * 100.0).round() / 100.0
}

/// Galat aturan bisnis dengan pesan yang terbaca pengguna.
fn galat_aturan(pesan: &str) -> Galat {
    Galat::baru(JenisGalat::AturanBisnis, pesan)
}

/// Format nominal berformat Indonesia untuk pesan pengguna ("250.000").
pub fn format_nominal(nilai: f64) -> String {
    let bulat = nilai.round() as i64;
    let teks = bulat.abs().to_string();
    let mut berpemisah = String::new();
    for (i, c) in teks.chars().enumerate() {
        if i > 0 && (teks.len() - i).is_multiple_of(3) {
            berpemisah.push('.');
        }
        berpemisah.push(c);
    }
    if bulat < 0 {
        format!("-{berpemisah}")
    } else {
        berpemisah
    }
}
