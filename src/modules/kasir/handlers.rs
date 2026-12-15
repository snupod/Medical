//! Handler modul `kasir`: menerjemahkan HTTP menjadi panggilan aksi. Prefix dan izin sama
//! dengan aplikasi lama (`/kasir`, `/pembayaran/tagihan`, `/billing`, `/dana`, serta API
//! `/api/kasir/previewData`).

use laravel::auth::Authenticate;
use laravel::http::Json;
use laravel::http::Query;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::modules::akses::{User, can, pastikan_modul};
use crate::modules::master::{Asuransi, Bank, Penjamin, Poli};

use super::models::{BillingGabungan, Kasir, KasirDetail, KasirTutup, Piutang, Tagihan, VirtualAccount};
use super::{bayar, billing, dana, tagihan, tutup};

/// Halaman kasir: daftar faktur tercatat dengan saringnya. Daftar tindakan belum dibayar dan
/// transaksi apotek dibaca dari modul pelayanan dan apotek lewat API publiknya — prop
/// `tindakan`, `apotek`, dan `rujukanData` kosong sampai modul itu tersambung (tertunda).
pub async fn halaman(_pengguna: Authenticated<User>, Query(saringan): Query<bayar::Saringan>) -> laravel::Result<Page> {
    let daftar = bayar::daftar(&saringan).await?;
    let mut props: Props = props! {};
    props.insert(
        "kasirData".to_owned(),
        json!({
            "data": daftar.items(),
            "current_page": daftar.current_page(),
            "per_page": daftar.per_page(),
            "total": daftar.total(),
            "last_page": daftar.last_page(),
        }),
    );
    props.insert("tindakan".to_owned(), Value::Array(vec![]));
    props.insert("apotek".to_owned(), Value::Array(vec![]));
    props.insert("rujukanData".to_owned(), Value::Object(Default::default()));
    props.insert(
        "filters".to_owned(),
        json!({
            "search_rm": saringan.search_rm,
            "start_date": saringan.start_date,
            "end_date": saringan.end_date,
            "per_page": saringan.per_page,
        }),
    );

    Ok(inertia::render("module/kasir/index", props))
}

/// Halaman pembayaran satu faktur: rincian faktur tersimpan, identitas pasien (`pasien`),
/// data induk form, dan master tindakan tambahan dari modul master (`tindakanTambahan`,
/// bentuk sama dengan halaman lama).
pub async fn pembayaran(Params(kode_faktur): Params<String>) -> laravel::Result<Page> {
    let (faktur, rincian) = bayar::rincian_faktur(&kode_faktur).await?;
    let (penjamin, bank, asuransi) = data_induk().await?;
    let tindakan_tambahan = crate::modules::master::tindakan_tambahan().await?;
    let identitas = identitas_pembayaran(&faktur, &kode_faktur, &rincian).await?;
    let mut props: Props = props! {};
    props.insert("title".to_owned(), Value::String("Detail Pembayaran Kasir".to_owned()));
    props.insert("kode_faktur".to_owned(), Value::String(kode_faktur));
    props.insert(
        "no_rawat".to_owned(),
        faktur
            .as_ref()
            .and_then(|f| f.no_rawat.clone())
            .or_else(|| rincian.first().and_then(|r| r.no_rawat.clone()))
            .map(Value::String)
            .unwrap_or(Value::Null),
    );
    props.insert("pasien".to_owned(), identitas);
    props.insert("apotek".to_owned(), Value::Null);
    props.insert("apotekTabel".to_owned(), Value::Array(vec![]));
    props.insert("tindakan".to_owned(), Value::Null);
    props.insert(
        "tindakanTabel".to_owned(),
        serde_json::to_value(&rincian).expect("rincian terserialisasi"),
    );
    props.insert(
        "penjamin".to_owned(),
        serde_json::to_value(&penjamin).expect("penjamin terserialisasi"),
    );
    props.insert(
        "bank".to_owned(),
        serde_json::to_value(&bank).expect("bank terserialisasi"),
    );
    props.insert(
        "asuransi".to_owned(),
        serde_json::to_value(&asuransi).expect("asuransi terserialisasi"),
    );
    props.insert("tindakanTambahan".to_owned(), tindakan_tambahan);

    Ok(inertia::render("module/kasir/pembayaran/index", props))
}

/// Halaman cetak bill satu faktur terbayar; peramban mencetaknya sendiri.
pub async fn cetak_bill(Params(kode_faktur): Params<String>) -> laravel::Result<Page> {
    let cetak = bayar::data_cetak(&kode_faktur).await?;

    Ok(inertia::render("module/kasir/cetak", json!({ "cetak": cetak })))
}

/// Catat pembayaran faktur kasir; balasan JSON seperti aplikasi lama.
pub async fn simpan_bayar(Valid(input): Valid<bayar::MasukanBayar>) -> laravel::Result<Json<Value>> {
    let kasir = bayar::bayar(input).await?;

    Ok(Json(json!({
        "status": "success",
        "message": "Pembayaran kasir berhasil dilakukan.",
        "data": kasir,
    })))
}

/// Pratinjau rincian faktur untuk form pembayaran.
pub async fn pratinjau(Valid(input): Valid<MasukanPratinjau>) -> laravel::Result<Json<Value>> {
    let isi = bayar::pratinjau(&input.kode_faktur).await?;

    Ok(Json(json!(isi)))
}

/// Masukan pratinjau rincian faktur.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPratinjau {
    #[validate(required, max_length(40))]
    pub kode_faktur: String,
}

/// Halaman tutup kas: rekap, penutupan, dan riwayat.
pub async fn halaman_tutup(
    _pengguna: Authenticated<User>,
    Query(saringan): Query<tutup::Saringan>,
) -> laravel::Result<Page> {
    let hari_ini = crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang())
        .map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    let tanggal = saringan.tanggal.unwrap_or(hari_ini);
    let (ringkasan, penutupan, riwayat) = tutup::halaman(tanggal).await?;
    let mut props: Props = props! {};
    props.insert("tanggal".to_owned(), Value::String(tanggal.to_string()));
    props.insert(
        "ringkasan".to_owned(),
        serde_json::to_value(&ringkasan).expect("ringkasan terserialisasi"),
    );
    props.insert(
        "penutupan".to_owned(),
        serde_json::to_value(&penutupan).expect("penutupan terserialisasi"),
    );
    props.insert(
        "riwayat".to_owned(),
        serde_json::to_value(riwayat.items()).expect("riwayat terserialisasi"),
    );

    Ok(inertia::render("module/kasir/tutup/index", props))
}

/// Tutup kas satu tanggal.
pub async fn simpan_tutup(
    pengguna: Authenticated<User>,
    Valid(input): Valid<tutup::MasukanTutup>,
) -> laravel::Result<Redirect> {
    let penutup: KasirTutup = tutup::tutup(Some(pengguna.id), input).await?;

    let selisih_angka = penutup.selisih.as_ref().and_then(|v| v.to_f64()).unwrap_or(0.0);
    let pesan = if selisih_angka != 0.0 {
        format!(
            "Kas ditutup dengan selisih Rp {}.",
            super::domain::format_nominal(selisih_angka)
        )
    } else {
        "Kas ditutup dan cocok.".to_owned()
    };

    Ok(Redirect::back().with("success", pesan))
}

/// Buka kembali penutupan kas.
pub async fn buka_tutup(_pengguna: Authenticated<User>, Params(tanggal): Params<String>) -> laravel::Result<Redirect> {
    let tanggal = tanggal
        .parse()
        .map_err(|_| laravel::Error::msg("Tanggal tutup kas tidak valid. Gunakan format YYYY-MM-DD."))?;
    tutup::buka_kembali(tanggal).await?;

    Ok(Redirect::back().with("success", "Penutupan kas dibuka kembali."))
}

/// Halaman tagihan. Pilihan kunjungan final dibaca dari modul pendaftaran lewat API
/// publiknya, 50 terbaru seperti halaman lama.
pub async fn halaman_tagihan(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let tagihans = tagihan::halaman().await?;
    let kunjungans = crate::modules::pendaftaran::Pendaftaran::query()
        .filter(crate::modules::pendaftaran::Pendaftaran::final_hasil.eq(true))
        .order_by(crate::modules::pendaftaran::Pendaftaran::id.desc())
        .limit(50)
        .get()
        .await?;
    let daftar_dokter = crate::modules::sdm_payroll::Dokter::query()
        .order_by(crate::modules::sdm_payroll::Dokter::nama)
        .limit(200)
        .get()
        .await?;
    let mut props: Props = props! {};
    props.insert(
        "tagihans".to_owned(),
        serde_json::to_value(&tagihans).expect("tagihan terserialisasi"),
    );
    props.insert(
        "dokters".to_owned(),
        daftar_dokter
            .iter()
            .map(|d| json!({ "id": d.id, "nama": d.nama }))
            .collect::<Vec<_>>(),
    );
    props.insert(
        "kunjungans".to_owned(),
        serde_json::to_value(&kunjungans).expect("kunjungan terserialisasi"),
    );
    props.insert("filters".to_owned(), json!({ "terkunci": null }));

    Ok(inertia::render("module/pembayaran/tagihan/index", props))
}

/// Buat (rakit) tagihan satu kunjungan.
pub async fn buat_tagihan(Valid(input): Valid<tagihan::MasukanTagihan>) -> laravel::Result<Redirect> {
    tagihan::buat(input).await?;

    Ok(Redirect::back().with("success", "Tagihan dirakit dari kunjungan."))
}

/// Simpan rincian komponen tagihan.
pub async fn simpan_rincian(
    _pengguna: Authenticated<User>,
    Params(tagihan_id): Params<i64>,
    Valid(input): Valid<tagihan::MasukanRincian>,
) -> laravel::Result<Redirect> {
    tagihan::tambah_rincian(input, tagihan_baca(tagihan_id).await?).await?;

    Ok(Redirect::back().with("success", "Rincian tagihan diperbarui."))
}

/// Tambah diskon tagihan.
pub async fn simpan_diskon(
    pengguna: Authenticated<User>,
    Params(tagihan_id): Params<i64>,
    Valid(input): Valid<tagihan::MasukanDiskon>,
) -> laravel::Result<Redirect> {
    tagihan::tambah_diskon(Some(pengguna.id), input, tagihan_baca(tagihan_id).await?).await?;

    Ok(Redirect::back().with("success", "Diskon tagihan dicatat."))
}

/// Kunci tagihan.
pub async fn kunci_tagihan(
    pengguna: Authenticated<User>,
    Params(tagihan_id): Params<i64>,
) -> laravel::Result<Redirect> {
    tagihan::kunci(Some(pengguna.id), tagihan_baca(tagihan_id).await?).await?;

    Ok(Redirect::back().with("success", "Tagihan dikunci."))
}

/// Tagihan dari id-nya, 404 bila tidak ada.
async fn tagihan_baca(tagihan_id: i64) -> laravel::Result<Tagihan> {
    Tagihan::query()
        .filter(Tagihan::id.eq(tagihan_id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Tagihan tidak ditemukan."))
}

/// Halaman billing gabungan. Pilihan ruangan aktif, pasien, dan kunjungan dibaca dari modul
/// pemiliknya lewat API publik, seperti halaman lama.
pub async fn halaman_billing(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let daftar = billing::halaman().await?;
    let ruangans = crate::modules::rawat_inap::Ruangan::query()
        .filter(crate::modules::rawat_inap::Ruangan::aktif.eq(true))
        .order_by(crate::modules::rawat_inap::Ruangan::nama)
        .limit(200)
        .get()
        .await?;
    let daftar_pasien = crate::modules::pasien::Pasien::query()
        .order_by(crate::modules::pasien::Pasien::nama)
        .limit(200)
        .get()
        .await?;
    let kunjungans = crate::modules::pendaftaran::Pendaftaran::query()
        .order_by(crate::modules::pendaftaran::Pendaftaran::id.desc())
        .limit(200)
        .get()
        .await?;
    let mut props: Props = props! {};
    props.insert(
        "daftar".to_owned(),
        serde_json::to_value(&daftar).expect("billing terserialisasi"),
    );
    props.insert(
        "ruangans".to_owned(),
        serde_json::to_value(&ruangans).expect("ruangan terserialisasi"),
    );
    props.insert(
        "pasiens".to_owned(),
        serde_json::to_value(&daftar_pasien).expect("pasien terserialisasi"),
    );
    props.insert(
        "pendaftarans".to_owned(),
        serde_json::to_value(&kunjungans).expect("kunjungan terserialisasi"),
    );

    Ok(inertia::render("module/billing/index", props))
}

/// Gabung komponen billing satu periode perawatan.
pub async fn gabung_billing(
    pengguna: Authenticated<User>,
    Valid(input): Valid<billing::MasukanGabung>,
) -> laravel::Result<Redirect> {
    billing::gabung(input, Some(pengguna.id)).await?;

    Ok(Redirect::back().with("success", "Billing berhasil digabung."))
}

/// Kunci billing gabungan.
pub async fn kunci_billing(
    _pengguna: Authenticated<User>,
    Params(billing_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let billing: BillingGabungan = BillingGabungan::query()
        .filter(BillingGabungan::id.eq(billing_id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Billing tidak ditemukan."))?;
    billing::kunci(billing).await?;

    Ok(Redirect::back().with("success", "Billing dikunci."))
}

/// Halaman dana: piutang, deposit, dan virtual account. Pilihan pasien, kunjungan final, dan
/// tagihan terkunci dibaca dari modul pemiliknya lewat API publik, seperti halaman lama.
pub async fn halaman_dana(_pengguna: Authenticated<User>) -> laravel::Result<Page> {
    let (piutangs, deposits, va) = dana::halaman().await?;
    let daftar_pasien = crate::modules::pasien::Pasien::query()
        .order_by(crate::modules::pasien::Pasien::id.desc())
        .limit(50)
        .get()
        .await?;
    let kunjungans = crate::modules::pendaftaran::Pendaftaran::query()
        .filter(crate::modules::pendaftaran::Pendaftaran::final_hasil.eq(true))
        .order_by(crate::modules::pendaftaran::Pendaftaran::id.desc())
        .limit(50)
        .get()
        .await?;
    let tagihans_terkunci = Tagihan::query()
        .filter(Tagihan::terkunci.eq(true))
        .order_by(Tagihan::id.desc())
        .limit(100)
        .get()
        .await?;
    let mut props: Props = props! {};
    props.insert(
        "piutangs".to_owned(),
        serde_json::to_value(&piutangs).expect("piutang terserialisasi"),
    );
    props.insert(
        "deposits".to_owned(),
        serde_json::to_value(&deposits).expect("deposit terserialisasi"),
    );
    props.insert("va".to_owned(), serde_json::to_value(&va).expect("va terserialisasi"));
    props.insert(
        "pasiens".to_owned(),
        serde_json::to_value(&daftar_pasien).expect("pasien terserialisasi"),
    );
    props.insert(
        "pendaftarans".to_owned(),
        serde_json::to_value(&kunjungans).expect("kunjungan terserialisasi"),
    );
    props.insert(
        "tagihansTerkunci".to_owned(),
        serde_json::to_value(&tagihans_terkunci).expect("tagihan terserialisasi"),
    );

    Ok(inertia::render("module/kasir/dana/index", props))
}

/// Buat piutang baru.
pub async fn buat_piutang(
    pengguna: Authenticated<User>,
    Valid(input): Valid<dana::MasukanPiutang>,
) -> laravel::Result<Redirect> {
    let piutang: Piutang = dana::buat_piutang(Some(pengguna.id), input).await?;

    Ok(Redirect::back().with("success", format!("Piutang {} dibuat.", piutang.nomor)))
}

/// Catat angsuran piutang.
pub async fn angsur_piutang(
    pengguna: Authenticated<User>,
    Params(piutang_id): Params<i64>,
    Valid(input): Valid<dana::MasukanAngsur>,
) -> laravel::Result<Redirect> {
    dana::angsur(Some(pengguna.id), piutang_baca(piutang_id).await?, input).await?;

    Ok(Redirect::back().with("success", "Angsuran dicatat."))
}

/// Batalkan piutang.
pub async fn batal_piutang(
    _pengguna: Authenticated<User>,
    Params(piutang_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let piutang: Piutang = dana::batalkan(piutang_baca(piutang_id).await?).await?;

    Ok(Redirect::back().with("success", format!("Piutang {} dibatalkan.", piutang.nomor)))
}

/// Piutang dari id-nya, 404 bila tidak ada.
async fn piutang_baca(piutang_id: i64) -> laravel::Result<Piutang> {
    Piutang::query()
        .filter(Piutang::id.eq(piutang_id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Piutang tidak ditemukan."))
}

/// Setor deposit.
pub async fn setor_deposit(
    pengguna: Authenticated<User>,
    Valid(input): Valid<dana::MasukanDeposit>,
) -> laravel::Result<Redirect> {
    dana::setor(Some(pengguna.id), input).await?;

    Ok(Redirect::back().with("success", "Deposit dicatat."))
}

/// Tarik deposit.
pub async fn tarik_deposit(
    pengguna: Authenticated<User>,
    Valid(input): Valid<dana::MasukanDeposit>,
) -> laravel::Result<Redirect> {
    dana::tarik(Some(pengguna.id), input).await?;

    Ok(Redirect::back().with("success", "Penarikan deposit dicatat."))
}

/// Bayar tagihan dengan deposit pasien.
pub async fn bayar_dengan_deposit(
    pengguna: Authenticated<User>,
    Params(tagihan_id): Params<i64>,
    Valid(input): Valid<dana::MasukanDeposit>,
) -> laravel::Result<Redirect> {
    let tagihan = tagihan_baca(tagihan_id).await?;
    dana::bayar_tagihan(Some(pengguna.id), input.pasien_id, tagihan, input.nominal).await?;

    Ok(Redirect::back().with("success", "Tagihan dibayar dengan deposit."))
}

/// Terbitkan virtual account.
pub async fn terbit_va(
    _pengguna: Authenticated<User>,
    Valid(input): Valid<dana::MasukanVa>,
) -> laravel::Result<Redirect> {
    let va: VirtualAccount = dana::terbit_va(input).await?;

    Ok(Redirect::back().with("success", format!("VA {} diterbitkan.", va.nomor)))
}

/// Tandai VA terbayar.
pub async fn terbayar_va(
    Params(va_id): Params<i64>,
    Valid(input): Valid<dana::MasukanVaTerbayar>,
) -> laravel::Result<Redirect> {
    dana::tandai_terbayar(va_baca(va_id).await?, input.nominal).await?;

    Ok(Redirect::back().with("success", "VA ditandai terbayar."))
}

/// Kedaluwarsakan VA.
pub async fn kedaluwarsa_va(Params(va_id): Params<i64>) -> laravel::Result<Redirect> {
    dana::kedaluwarsakan(va_baca(va_id).await?).await?;

    Ok(Redirect::back().with("success", "VA kedaluwarsa."))
}

/// Batalkan VA.
pub async fn batal_va(Params(va_id): Params<i64>) -> laravel::Result<Redirect> {
    dana::batalkan_va(va_baca(va_id).await?).await?;

    Ok(Redirect::back().with("success", "VA dibatalkan."))
}

/// VA dari id-nya, 404 bila tidak ada.
async fn va_baca(va_id: i64) -> laravel::Result<VirtualAccount> {
    VirtualAccount::query()
        .filter(VirtualAccount::id.eq(va_id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Virtual account tidak ditemukan."))
}

/// Identitas pasien untuk form pembayaran (`pasien_id`, `no_rm`, `nama`, `sex`, `usia`,
/// `alamat`, `poli_id`, `poli`, `dokter_id`, `dokter`, `jenis_perawatan`, `penjamin_id`,
/// `penjamin`): faktur kasir tersimpan, lalu faktur apotek, lalu kunjungan pada `no_rawat`
/// rincian, lalu master pasien pada nomor rekam medis rincian. Kosong bila tak ditemukan.
async fn identitas_pembayaran(
    faktur: &Option<Kasir>,
    kode_faktur: &str,
    rincian: &[KasirDetail],
) -> laravel::Result<Value> {
    if let Some(f) = faktur {
        return Ok(json!({
            "pasien_id": f.pasien_id, "no_rm": f.no_rm, "nama": f.nama, "sex": f.sex,
            "usia": f.usia, "alamat": f.alamat, "poli_id": f.poli_id, "poli": f.poli,
            "dokter_id": f.dokter_id, "dokter": f.dokter,
            "jenis_perawatan": f.jenis_perawatan, "penjamin_id": f.penjamin_id, "penjamin": f.penjamin,
        }));
    }
    let apotek = crate::modules::apotek::Apotek::query()
        .filter(crate::modules::apotek::Apotek::kode_faktur.eq(kode_faktur))
        .first()
        .await?;
    if let Some(a) = &apotek {
        return identitas_dari_apotek(a).await;
    }
    if let Some(no_rawat) = rincian.first().and_then(|r| r.no_rawat.as_deref())
        && let Some(k) = crate::modules::pendaftaran::Pendaftaran::query()
            .filter(crate::modules::pendaftaran::Pendaftaran::nomor_register.eq(no_rawat))
            .first()
            .await?
    {
        return identitas_dari_kunjungan(&k).await;
    }
    identitas_dari_rincian(rincian).await
}

/// Identitas dari faktur apotek beserta master pasiennya untuk sex/usia.
async fn identitas_dari_apotek(a: &crate::modules::apotek::Apotek) -> laravel::Result<Value> {
    let pasien = pasien_dari(a.pasien_id, a.no_rm.as_deref()).await?;
    Ok(identitas_json(
        a.pasien_id.or_else(|| pasien.as_ref().map(|p| p.id)),
        a.no_rm
            .clone()
            .or_else(|| pasien.as_ref().map(|p| p.no_rm.clone()))
            .unwrap_or_default(),
        a.nama.clone(),
        pasien.as_ref(),
        a.alamat
            .clone()
            .or_else(|| pasien.as_ref().and_then(|p| p.alamat.clone())),
        a.poli_id,
        a.poli.clone().unwrap_or_default(),
        a.dokter_id,
        a.dokter.clone(),
        a.jenis_rawat.clone(),
        a.penjamin_id,
        a.penjamin.clone(),
    ))
}

/// Identitas dari master pasien pada nomor rekam medis rincian pertama.
async fn identitas_dari_rincian(rincian: &[KasirDetail]) -> laravel::Result<Value> {
    let no_rm = rincian.first().map(|r| r.no_rm.clone()).unwrap_or_default();
    let pasien = pasien_dari(None, Some(&no_rm)).await?;
    Ok(identitas_json(
        pasien.as_ref().map(|p| p.id),
        no_rm,
        pasien.as_ref().map(|p| p.nama.clone()).unwrap_or_default(),
        pasien.as_ref(),
        pasien.as_ref().and_then(|p| p.alamat.clone()),
        None,
        String::new(),
        None,
        None,
        "RAWAT JALAN".to_owned(),
        None,
        String::new(),
    ))
}

/// Identitas dari kunjungan pendaftaran beserta master pasien/poli/dokter/penjaminnya.
async fn identitas_dari_kunjungan(k: &crate::modules::pendaftaran::Pendaftaran) -> laravel::Result<Value> {
    let pasien = pasien_dari(k.pasien_id, Some(&k.nomor_rm)).await?;
    let poli = match k.poli_id {
        Some(id) => Poli::find(id).await?.map(|p| p.nama),
        None => None,
    };
    let dokter = match k.dokter_id {
        Some(id) => crate::modules::sdm_payroll::Dokter::find(id).await?.map(|d| d.nama),
        None => None,
    };
    let penjamin = match k.Penjamin {
        Some(id) => Penjamin::find(id).await?.map(|p| p.nama),
        None => None,
    };
    Ok(identitas_json(
        k.pasien_id.or_else(|| pasien.as_ref().map(|p| p.id)),
        pasien
            .as_ref()
            .map(|p| p.no_rm.clone())
            .unwrap_or_else(|| k.nomor_rm.clone()),
        pasien.as_ref().map(|p| p.nama.clone()).unwrap_or_default(),
        pasien.as_ref(),
        pasien.as_ref().and_then(|p| p.alamat.clone()),
        k.poli_id,
        poli.unwrap_or_default(),
        k.dokter_id,
        dokter,
        k.perawatan.clone().unwrap_or_else(|| "RAWAT JALAN".to_owned()),
        k.Penjamin,
        penjamin.unwrap_or_default(),
    ))
}

/// Pasien dari id bila ada, lalu dari nomor rekam medis.
async fn pasien_dari(id: Option<i64>, no_rm: Option<&str>) -> laravel::Result<Option<crate::modules::pasien::Pasien>> {
    if let Some(id) = id {
        return crate::modules::pasien::Pasien::find(id).await;
    }
    match no_rm.filter(|s| !s.is_empty()) {
        Some(no_rm) => {
            let pasien = crate::modules::pasien::Pasien::query()
                .filter(crate::modules::pasien::Pasien::no_rm.eq(no_rm))
                .first()
                .await?;
            Ok(pasien)
        }
        None => Ok(None),
    }
}

/// Umur pasien dalam tahun penuh pada hari ini (zona aplikasi), mis. "35 th".
fn usia_pasien(pasien: &crate::modules::pasien::Pasien) -> Option<String> {
    let lahir = pasien.tanggal_lahir?;
    let hari_ini = crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang()).ok()?;
    let tahun = lahir.until(hari_ini).ok()?.get_years();
    (tahun >= 0).then(|| format!("{tahun} th"))
}

/// Satu identitas pembayaran sebagai JSON untuk prop `pasien`.
#[allow(clippy::too_many_arguments)]
fn identitas_json(
    pasien_id: Option<i64>,
    no_rm: String,
    nama: String,
    pasien: Option<&crate::modules::pasien::Pasien>,
    alamat: Option<String>,
    poli_id: Option<i64>,
    poli: String,
    dokter_id: Option<i64>,
    dokter: Option<String>,
    jenis_perawatan: String,
    penjamin_id: Option<i64>,
    penjamin: String,
) -> Value {
    json!({
        "pasien_id": pasien_id, "no_rm": no_rm, "nama": nama,
        "sex": pasien.and_then(|p| p.jenis_kelamin.clone()), "usia": pasien.and_then(usia_pasien),
        "alamat": alamat, "poli_id": poli_id, "poli": poli,
        "dokter_id": dokter_id, "dokter": dokter,
        "jenis_perawatan": jenis_perawatan, "penjamin_id": penjamin_id, "penjamin": penjamin,
    })
}

/// Data induk form pembayaran dari modul master.
async fn data_induk() -> laravel::Result<(Vec<Penjamin>, Vec<Bank>, Vec<Asuransi>)> {
    let penjamin = Penjamin::query().order_by(Penjamin::nama).get().await?;
    let bank = Bank::query().order_by(Bank::nama).get().await?;
    let asuransi = Asuransi::query().order_by(Asuransi::nama).get().await?;

    Ok((penjamin, bank, asuransi))
}

/// Rute modul kasir: halaman dan API, izin sama seperti aplikasi lama.
pub fn routes(route: &mut Router) {
    routes_kasir(route);
    routes_tagihan(route);
    routes_billing(route);
    routes_dana_piutang(route);
    routes_dana_deposit_va(route);
}

/// Rute halaman kasir, tutup kas, dan pratinjau API.
fn routes_kasir(route: &mut Router) {
    route
        .prefix("/kasir")
        .middleware(Authenticate)
        .middleware(can("kasir.view".to_owned()))
        .group(|route| {
            route.get("/", halaman);
            route.get("/pembayaran/{kode_faktur}", pembayaran);
            route.get("/{kode_faktur}/cetak", cetak_bill);
        });

    route
        .prefix("/kasir")
        .middleware(Authenticate)
        .middleware(can("kasir.transaksi".to_owned()))
        .group(|route| {
            route.post("/add", simpan_bayar);
        });

    route
        .prefix("/kasir/tutup")
        .middleware(Authenticate)
        .middleware(can("kasir.tutup".to_owned()))
        .group(|route| {
            route.get("/", halaman_tutup);
            route.post("/", simpan_tutup);
            route.delete("/{tanggal}", buka_tutup);
        });

    route
        .prefix("/api/kasir")
        .middleware(Authenticate)
        .middleware(can("kasir.view".to_owned()))
        .group(|route| {
            route.post("/previewData", pratinjau);
        });
}

/// Rute tagihan pembayaran.
fn routes_tagihan(route: &mut Router) {
    route
        .prefix("/pembayaran/tagihan")
        .middleware(Authenticate)
        .middleware(pastikan_modul("kasir".to_owned()))
        .middleware(can("tagihan.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_tagihan);
        });

    route
        .prefix("/pembayaran/tagihan")
        .middleware(Authenticate)
        .middleware(pastikan_modul("kasir".to_owned()))
        .middleware(can("tagihan.create".to_owned()))
        .group(|route| {
            route.post("/", buat_tagihan);
            route.post("/{tagihan}/rincian", simpan_rincian);
            route.post("/{tagihan}/diskon", simpan_diskon);
            route.post("/{tagihan}/kunci", kunci_tagihan);
        });
}

/// Rute billing gabungan.
fn routes_billing(route: &mut Router) {
    route
        .prefix("/billing")
        .middleware(Authenticate)
        .middleware(can("billing.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_billing);
        });

    route
        .prefix("/billing")
        .middleware(Authenticate)
        .middleware(can("billing.gabung".to_owned()))
        .group(|route| {
            route.post("/", gabung_billing);
        });

    route
        .prefix("/billing")
        .middleware(Authenticate)
        .middleware(can("billing.kunci".to_owned()))
        .group(|route| {
            route.post("/{billing}/kunci", kunci_billing);
        });
}

/// Rute halaman dana dan piutang.
fn routes_dana_piutang(route: &mut Router) {
    route
        .prefix("/dana")
        .middleware(Authenticate)
        .middleware(can("kasir.view".to_owned()))
        .group(|route| {
            route.get("/", halaman_dana);
        });

    route
        .prefix("/dana")
        .middleware(Authenticate)
        .middleware(can("kasir.piutang_create".to_owned()))
        .group(|route| {
            route.post("/piutang", buat_piutang);
        });

    route
        .prefix("/dana")
        .middleware(Authenticate)
        .middleware(can("kasir.piutang_lunasi".to_owned()))
        .group(|route| {
            route.post("/piutang/{piutang}/angsur", angsur_piutang);
            route.post("/piutang/{piutang}/batal", batal_piutang);
        });
}

/// Rute deposit dan virtual account pada dana.
fn routes_dana_deposit_va(route: &mut Router) {
    route
        .prefix("/dana")
        .middleware(Authenticate)
        .middleware(can("kasir.deposit".to_owned()))
        .group(|route| {
            route.post("/deposit/setor", setor_deposit);
            route.post("/deposit/tarik", tarik_deposit);
            route.post("/deposit/bayar-tagihan/{tagihan}", bayar_dengan_deposit);
        });

    route
        .prefix("/dana")
        .middleware(Authenticate)
        .middleware(can("kasir.virtual_account".to_owned()))
        .group(|route| {
            route.post("/va/terbit", terbit_va);
            route.post("/va/{virtual_account}/terbayar", terbayar_va);
            route.post("/va/{virtual_account}/kadaluwarsa", kedaluwarsa_va);
            route.post("/va/{virtual_account}/batal", batal_va);
        });
}
