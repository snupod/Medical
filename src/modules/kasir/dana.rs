//! Aksi dana kasir: piutang + angsuran, deposit pasien, dan virtual account
//! (perilaku `LayananPiutang`, `LayananDeposit`, `LayananVirtualAccount` aplikasi lama).

use jiff::civil::Date;
use laravel::db;
use laravel::model::create;
use laravel::pagination::Paginator;
use serde::Serialize;

use crate::adaptor::galat::dari_galat_framework;
use crate::adaptor::waktu::sekarang;
use crate::modules::pasien::Pasien;

use super::domain::{self, KeadaanPiutang, KeadaanVa, StatusPiutang, StatusVirtualAccount};
use super::models::{Deposit, Piutang, PiutangAngsuran, Tagihan, TagihanPendaftaran, VirtualAccount};
use super::nomor::{JenisDokumen, berikut};

/// Konversi nominal hitung (f64) ke desimal kolom.
fn desimal(angka: f64) -> laravel::numeric::Decimal {
    laravel::numeric::Decimal::try_from(angka).unwrap_or_default()
}

/// Baca nominal desimal kolom sebagai f64 untuk DTO dan domain.
fn angka(nilai: &laravel::numeric::Decimal) -> f64 {
    nilai.to_f64().unwrap_or(0.0)
}

/// Baris piutang pada prop halaman.
#[derive(Serialize)]
pub struct BarisPiutang {
    pub id: i64,
    pub nomor: String,
    pub pasien_id: Option<i64>,
    pub nama_pasien: Option<String>,
    pub no_rm: Option<String>,
    pub total: f64,
    pub terbayar: f64,
    pub status: String,
    pub tanggal: String,
    pub keterangan: Option<String>,
}

/// Baris deposit pada prop halaman.
#[derive(Serialize)]
pub struct BarisDeposit {
    pub id: i64,
    pub nomor: String,
    pub pasien_id: Option<i64>,
    pub nama_pasien: Option<String>,
    pub jenis: String,
    pub nominal: f64,
    pub saldo: f64,
    pub tanggal: String,
    pub referensi: Option<String>,
}

/// Baris virtual account pada prop halaman.
#[derive(Serialize)]
pub struct BarisVa {
    pub id: i64,
    pub nomor: String,
    pub akun: String,
    pub sub_akun: Option<String>,
    pub nominal: f64,
    pub bank: Option<String>,
    pub status: String,
    pub berakhir_pada: Option<String>,
    pub dibayar_pada: Option<String>,
    pub dibayar_nominal: Option<f64>,
    pub nomor_tagihan: Option<String>,
}

/// Masukan piutang baru, sama dengan validasi `piutangStore` lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPiutang {
    #[validate(required, min_value(1))]
    pub pasien_id: i64,
    #[validate(min_value(1))]
    pub pembayaran_tagihan_id: Option<i64>,
    #[validate(required, min_value(0.01))]
    pub total: f64,
    #[validate(max_length(500))]
    pub keterangan: Option<String>,
}

/// Masukan angsuran piutang.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanAngsur {
    #[validate(required, min_value(0.01))]
    pub nominal: f64,
}

/// Masukan penandaan VA terbayar; nominal kosong berarti sesuai nominal VA.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanVaTerbayar {
    #[validate(min_value(0.01))]
    pub nominal: Option<f64>,
}

/// Masukan deposit setor atau tarik.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanDeposit {
    #[validate(required, min_value(1))]
    pub pasien_id: i64,
    #[validate(required, min_value(0.01))]
    pub nominal: f64,
    #[validate(max_length(190))]
    pub referensi: Option<String>,
}

/// Masukan penerbitan virtual account.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanVa {
    #[validate(required, min_value(1))]
    pub pembayaran_tagihan_id: i64,
    #[validate(required, max_length(30))]
    pub akun: String,
    #[validate(max_length(10))]
    pub sub_akun: Option<String>,
    #[validate(max_length(40))]
    pub bank: Option<String>,
    pub berakhir_pada: Option<jiff::civil::Date>,
    /// Pemilik VA yang dikirim halaman; pengaitan otomatis dari kunjungan tagihan menyusul
    /// bersama API publik modul pendaftaran (tertunda).
    #[validate(min_value(1))]
    pub pasien_id: Option<i64>,
}

/// Halaman dana: piutang, deposit, dan virtual account terbaru. Nama pasien dan nomor
/// tagihan dimuat sekali per halaman, bukan per baris.
pub async fn halaman() -> laravel::Result<(Paginator<BarisPiutang>, Paginator<BarisDeposit>, Paginator<BarisVa>)> {
    let piutangs = Piutang::query().order_by(Piutang::id.desc()).paginate(15).await?;
    let deposits = Deposit::query().order_by(Deposit::id.desc()).paginate(15).await?;
    let va = VirtualAccount::query()
        .order_by(VirtualAccount::id.desc())
        .paginate(15)
        .await?;

    let pasien_map = muat_peta_pasien(&piutangs, &deposits, &va).await?;
    let tagihan_map = muat_peta_tagihan(&va).await?;

    Ok((
        piutangs.map(|p| ke_baris_piutang(p, &pasien_map)),
        deposits.map(|d| ke_baris_deposit(d, &pasien_map)),
        va.map(|v| ke_baris_va(v, &tagihan_map)),
    ))
}

/// Muat nama dan nomor rekam medis pasien pada ketiga halaman, sekali per halaman.
async fn muat_peta_pasien(
    piutangs: &Paginator<Piutang>,
    deposits: &Paginator<Deposit>,
    va: &Paginator<VirtualAccount>,
) -> laravel::Result<std::collections::BTreeMap<i64, (String, String)>> {
    let mut id_pasien: Vec<i64> = piutangs
        .items()
        .iter()
        .filter_map(|p| p.pasien_id)
        .chain(deposits.items().iter().filter_map(|d| d.pasien_id))
        .collect();
    id_pasien.extend(va.items().iter().filter_map(|v| v.pasien_id));
    id_pasien.sort();
    id_pasien.dedup();
    if id_pasien.is_empty() {
        return Ok(Default::default());
    }

    Ok(Pasien::query()
        .filter(Pasien::id.is_in(&id_pasien))
        .get()
        .await?
        .into_iter()
        .map(|p| (p.id, (p.nama, p.no_rm)))
        .collect())
}

/// Muat nomor tagihan untuk virtual account pada halaman, sekali per halaman.
async fn muat_peta_tagihan(va: &Paginator<VirtualAccount>) -> laravel::Result<std::collections::BTreeMap<i64, String>> {
    let id_tagihan: Vec<i64> = va.items().iter().filter_map(|v| v.pembayaran_tagihan_id).collect();
    if id_tagihan.is_empty() {
        return Ok(Default::default());
    }

    Ok(Tagihan::query()
        .filter(Tagihan::id.is_in(&id_tagihan))
        .get()
        .await?
        .into_iter()
        .map(|t| (t.id, t.nomor))
        .collect())
}

/// Satu baris piutang untuk prop halaman.
fn ke_baris_piutang(p: Piutang, pasien_map: &std::collections::BTreeMap<i64, (String, String)>) -> BarisPiutang {
    let (nama, no_rm) = nama_dan_rm(pasien_map, p.pasien_id);
    BarisPiutang {
        id: p.id,
        nomor: p.nomor,
        pasien_id: p.pasien_id,
        nama_pasien: nama,
        no_rm,
        total: angka(&p.total),
        terbayar: angka(&p.terbayar),
        status: p.status,
        tanggal: p.tanggal.to_string(),
        keterangan: p.keterangan,
    }
}

/// Satu baris deposit untuk prop halaman.
fn ke_baris_deposit(d: Deposit, pasien_map: &std::collections::BTreeMap<i64, (String, String)>) -> BarisDeposit {
    let (nama, _) = nama_dan_rm(pasien_map, d.pasien_id);
    BarisDeposit {
        id: d.id,
        nomor: d.nomor,
        pasien_id: d.pasien_id,
        nama_pasien: nama,
        jenis: d.jenis,
        nominal: angka(&d.nominal),
        saldo: angka(&d.saldo),
        tanggal: d.tanggal.to_string(),
        referensi: d.referensi,
    }
}

/// Satu baris virtual account untuk prop halaman.
fn ke_baris_va(v: VirtualAccount, tagihan_map: &std::collections::BTreeMap<i64, String>) -> BarisVa {
    BarisVa {
        id: v.id,
        nomor: v.nomor,
        akun: v.akun,
        sub_akun: v.sub_akun,
        nominal: angka(&v.nominal),
        bank: v.bank,
        status: v.status,
        berakhir_pada: v.berakhir_pada.map(|t| t.to_string()),
        dibayar_pada: v.dibayar_pada.map(|t| t.to_string()),
        dibayar_nominal: v.dibayar_nominal.as_ref().and_then(|x| x.to_f64()),
        nomor_tagihan: v.pembayaran_tagihan_id.and_then(|id| tagihan_map.get(&id).cloned()),
    }
}

/// Nama dan nomor rekam medis pasien dari peta yang sudah dimuat per halaman.
fn nama_dan_rm(
    pasien_map: &std::collections::BTreeMap<i64, (String, String)>,
    pasien_id: Option<i64>,
) -> (Option<String>, Option<String>) {
    pasien_id
        .and_then(|id| pasien_map.get(&id))
        .map(|(nama, no_rm)| (Some(nama.clone()), Some(no_rm.clone())))
        .unwrap_or((None, None))
}

/// Buat piutang terbuka atas pasien; nominal wajib lebih besar dari nol.
pub async fn buat_piutang(petugas: Option<i64>, input: MasukanPiutang) -> laravel::Result<Piutang> {
    if input.total <= 0.0 {
        return Err(galat_aturan_laravel("Nominal harus lebih besar dari nol."));
    }
    let tanggal_hari_ini = tanggal_hari()?;
    let nomor = berikut(JenisDokumen::Piutang, &tanggal_hari_ini).await?;

    let piutang = create!(Piutang {
        nomor,
        pasien_id: Some(input.pasien_id),
        pembayaran_tagihan_id: input.pembayaran_tagihan_id,
        total: desimal(domain::bulat2(input.total)),
        terbayar: laravel::numeric::Decimal::default(),
        status: StatusPiutang::Terbuka.kode().to_owned(),
        tanggal: sekarang(),
        keterangan: input.keterangan.clone(),
        buat_oleh: petugas,
    })
    .await?;

    Ok(piutang)
}

/// Catat angsuran piutang: hanya piutang terbuka, tidak boleh melebihi sisa, dan lunas otomatis
/// menjadi selesai.
pub async fn angsur(
    petugas: Option<i64>,
    mut piutang: Piutang,
    input: MasukanAngsur,
) -> laravel::Result<PiutangAngsuran> {
    let Some(status) = StatusPiutang::dari_kode(&piutang.status) else {
        return Err(galat_status_piutang());
    };
    domain::cek_angsuran(
        KeadaanPiutang {
            status,
            total: angka(&piutang.total),
            terbayar: angka(&piutang.terbayar),
        },
        input.nominal,
    )
    .map_err(galat_dari)?;

    db::transaction(async move |_| {
        let terakhir: Option<u32> = db::query!(
            "SELECT MAX(urutan) FROM pembayaran_piutang_angsurans WHERE pembayaran_piutang_id = {piutang.id}"
        )
        .scalar::<Option<u32>>()
        .await?
        .flatten();

        let angsuran = create!(PiutangAngsuran {
            pembayaran_piutang_id: piutang.id,
            urutan: terakhir.unwrap_or(0) + 1,
            nominal: desimal(domain::bulat2(input.nominal)),
            tanggal: sekarang(),
            petugas,
        })
        .await?;

        let terbayar = domain::bulat2(angka(&piutang.terbayar) + input.nominal);
        let status = if terbayar >= angka(&piutang.total) {
            StatusPiutang::Selesai.kode()
        } else {
            StatusPiutang::Terbuka.kode()
        };
        laravel::model::update!(piutang {
            terbayar: desimal(terbayar),
            status: status.to_owned()
        })
        .await
        .map_err(dari_galat_framework)?;

        Ok(angsuran)
    })
    .await
}

/// Batalkan piutang terbuka yang belum menerima angsuran apa pun.
pub async fn batalkan(mut piutang: Piutang) -> laravel::Result<Piutang> {
    let status = StatusPiutang::dari_kode(&piutang.status).ok_or_else(galat_status_piutang)?;
    if status != StatusPiutang::Terbuka {
        return Err(galat_aturan_laravel(
            "Piutang sudah selesai atau batal; tidak menerima angsuran baru.",
        ));
    }
    let ada_angsuran = PiutangAngsuran::query()
        .filter(PiutangAngsuran::pembayaran_piutang_id.eq(piutang.id))
        .exists()
        .await?;
    if ada_angsuran {
        return Err(galat_aturan_laravel(
            "Piutang yang sudah menerima angsuran tidak dapat dibatalkan.",
        ));
    }

    piutang
        .update()
        .status(StatusPiutang::Batal.kode().to_owned())
        .await
        .map_err(dari_galat_framework)?;

    Ok(piutang)
}

/// Catat deposit setor; saldo berjalan naik.
pub async fn setor(petugas: Option<i64>, input: MasukanDeposit) -> laravel::Result<Deposit> {
    simpan_deposit(petugas, input, "setor").await
}

/// Catat penarikan deposit; saldo tidak boleh jatuh negatif.
pub async fn tarik(petugas: Option<i64>, input: MasukanDeposit) -> laravel::Result<Deposit> {
    simpan_deposit(petugas, input, "tarik").await
}

/// Simpan satu kartu deposit; penarikan menolak saldo kurang dari nominal.
async fn simpan_deposit(petugas: Option<i64>, input: MasukanDeposit, jenis: &str) -> laravel::Result<Deposit> {
    let saldo = saldo_deposit(input.pasien_id).await?;
    if jenis == "tarik" {
        domain::cek_deposit(domain::KeadaanDeposit { saldo }, input.nominal).map_err(galat_dari)?;
    }

    let tanggal_hari_ini = tanggal_hari()?;
    let nomor = berikut(JenisDokumen::Deposit, &tanggal_hari_ini).await?;
    let nominal = domain::bulat2(input.nominal);
    let saldo_baru = if jenis == "setor" {
        domain::bulat2(saldo + nominal)
    } else {
        domain::bulat2(saldo - nominal)
    };

    create!(Deposit {
        nomor,
        pasien_id: Some(input.pasien_id),
        jenis: jenis.to_owned(),
        nominal: desimal(nominal),
        saldo: desimal(saldo_baru),
        tanggal: sekarang(),
        referensi: input.referensi.clone(),
        petugas,
    })
    .await
}

/// Bayar tagihan dengan saldo deposit pasien: tarik dengan referensi nomor tagihan, dan
/// pembayaran melebihi nilai tagihan ditolak.
pub async fn bayar_tagihan(
    petugas: Option<i64>,
    pasien_id: i64,
    tagihan: Tagihan,
    nominal: f64,
) -> laravel::Result<Deposit> {
    if nominal <= 0.0 {
        return Err(galat_aturan_laravel("Nominal harus lebih besar dari nol."));
    }
    let komponen = super::tagihan::jumlah_komponen(&tagihan).await?;
    let nilai = domain::total_tagihan(domain::KeadaanTagihan {
        jumlah_komponen: komponen,
        potongan: angka(&tagihan.potongan),
        ppn: angka(&tagihan.ppn),
    });
    if nominal > nilai {
        return Err(galat_aturan_laravel("Pembayaran deposit melebihi nilai tagihan."));
    }

    simpan_deposit(
        petugas,
        MasukanDeposit {
            pasien_id,
            nominal,
            referensi: Some(format!("BAYAR:{}", tagihan.nomor)),
        },
        "tarik",
    )
    .await
}

/// Saldo deposit pasien: jumlah setor dikurangi jumlah tarik; dua kueri agregat.
pub async fn saldo_deposit(pasien_id: i64) -> laravel::Result<f64> {
    let setor: laravel::numeric::Decimal = db::query!(
        "SELECT COALESCE(SUM(nominal), 0) FROM pembayaran_deposits WHERE pasien_id = {pasien_id} AND jenis = 'setor'"
    )
    .scalar::<laravel::numeric::Decimal>()
    .await?
    .unwrap_or_default();
    let tarik: laravel::numeric::Decimal = db::query!(
        "SELECT COALESCE(SUM(nominal), 0) FROM pembayaran_deposits WHERE pasien_id = {pasien_id} AND jenis = 'tarik'"
    )
    .scalar::<laravel::numeric::Decimal>()
    .await?
    .unwrap_or_default();

    Ok(domain::bulat2(angka(&setor) - angka(&tarik)))
}

/// Terbitkan virtual account untuk tagihan; nominalnya jumlah komponen bila tidak dikirim.
pub async fn terbit_va(input: MasukanVa) -> laravel::Result<VirtualAccount> {
    let tagihan = Tagihan::query()
        .filter(Tagihan::id.eq(input.pembayaran_tagihan_id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Tagihan tidak ditemukan."))?;
    let komponen = super::tagihan::jumlah_komponen(&tagihan).await?;
    let nominal = domain::bulat2(if komponen > 0.0 {
        komponen
    } else {
        angka(&tagihan.total)
    });
    if nominal <= 0.0 {
        return Err(galat_aturan_laravel("Nominal harus lebih besar dari nol."));
    }

    let tanggal_hari_ini = tanggal_hari()?;
    let nomor = berikut(JenisDokumen::VirtualAccount, &tanggal_hari_ini).await?;

    // Pemilik VA diambil dari kunjungan pertama tagihan lewat penghubung milik modul ini dan
    // kunjungan modul pendaftaran; bila form mengirim pasien_id, itu yang dipakai.
    let mut pasien_id = input.pasien_id;
    if pasien_id.is_none()
        && let Some(hubungan) = TagihanPendaftaran::query()
            .filter(TagihanPendaftaran::pembayaran_tagihan_id.eq(tagihan.id))
            .first()
            .await?
        && let Some(kunjungan) = crate::modules::pendaftaran::Pendaftaran::query()
            .filter(crate::modules::pendaftaran::Pendaftaran::id.eq(hubungan.pendaftaran_id))
            .first()
            .await?
    {
        pasien_id = kunjungan.pasien_id;
    }

    create!(VirtualAccount {
        nomor,
        pembayaran_tagihan_id: Some(tagihan.id),
        pasien_id,
        akun: input.akun.clone(),
        sub_akun: input.sub_akun.clone(),
        nominal: desimal(nominal),
        bank: input.bank.clone(),
        status: StatusVirtualAccount::Terbit.kode().to_owned(),
        berakhir_pada: input.berakhir_pada.map(berakhir_va),
    })
    .await
}

/// Tandai VA terbayar: hanya VA terbit yang masih berlaku, dan nominal wajib cocok persis.
pub async fn tandai_terbayar(mut va: VirtualAccount, nominal: Option<f64>) -> laravel::Result<VirtualAccount> {
    let status = StatusVirtualAccount::dari_kode(&va.status).ok_or_else(galat_status_va)?;
    let dibayar = nominal.unwrap_or_else(|| angka(&va.nominal));
    domain::cek_va_terbayar(
        KeadaanVa {
            status,
            nominal: angka(&va.nominal),
            berakhir_pada: va.berakhir_pada.map(|t| t.as_second()),
            sekarang: sekarang().as_second(),
        },
        dibayar,
    )
    .map_err(galat_dari)?;

    laravel::model::update!(va {
        status: StatusVirtualAccount::Dibayar.kode().to_owned(),
        dibayar_pada: Some(sekarang()),
        dibayar_nominal: Some(desimal(domain::bulat2(dibayar)))
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(va)
}

/// Kedaluwarsakan VA terbit.
pub async fn kedaluwarsakan(va: VirtualAccount) -> laravel::Result<VirtualAccount> {
    ubah_status_va(&va, StatusVirtualAccount::Kedaluwarsa).await
}

/// Batalkan VA terbit.
pub async fn batalkan_va(va: VirtualAccount) -> laravel::Result<VirtualAccount> {
    ubah_status_va(&va, StatusVirtualAccount::Batal).await
}

/// Ubah status VA yang masih terbit; lainnya ditolak dengan pesan lama.
async fn ubah_status_va(va: &VirtualAccount, status: StatusVirtualAccount) -> laravel::Result<VirtualAccount> {
    if StatusVirtualAccount::dari_kode(&va.status) != Some(StatusVirtualAccount::Terbit) {
        return Err(galat_aturan_laravel(
            "Virtual account sudah tidak terbit; statusnya tidak dapat diubah.",
        ));
    }

    let mut milik = va.clone();
    milik
        .update()
        .status(status.kode().to_owned())
        .await
        .map_err(dari_galat_framework)?;

    Ok(milik)
}

/// Konversi tanggal menjadi akhir hari UTC (hari itu, 23:59:59) untuk batas berlaku VA.
fn berakhir_va(tanggal: Date) -> laravel::time::Timestamp {
    tanggal
        .to_datetime(jiff::civil::time(23, 59, 59, 0))
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .expect("akhir hari UTC selalu sah")
        .into()
}

/// Tanggal hari ini menurut zona aplikasi.
fn tanggal_hari() -> laravel::Result<String> {
    Ok(crate::kernel::waktu::tanggal(sekarang())
        .map_err(|galat| laravel::Error::msg(galat.to_string()))?
        .to_string())
}

/// Galat aturan bisnis dana.
fn galat_dari(galat: crate::kernel::galat::Galat) -> laravel::Error {
    crate::adaptor::galat::ke_galat_framework(galat)
}

fn galat_aturan(pesan: &str) -> crate::kernel::galat::Galat {
    crate::kernel::galat::Galat::baru(crate::kernel::galat::JenisGalat::AturanBisnis, pesan)
}

fn galat_aturan_laravel(pesan: &str) -> laravel::Error {
    galat_dari(galat_aturan(pesan))
}

fn galat_status_piutang() -> laravel::Error {
    laravel::Error::msg("Status piutang tidak dikenal.")
}

fn galat_status_va() -> laravel::Error {
    laravel::Error::msg("Status virtual account tidak dikenal.")
}
