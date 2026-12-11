//! Aksi tagihan: buat terbuka per kunjungan, rincian komponen, diskon, dan kunci
//! (perilaku `LayananTagihan` + `LayananDiskon` aplikasi lama).

use laravel::db;
use laravel::model::{create, update};
use laravel::pagination::Paginator;
use laravel::validation::invalid;
use serde::Serialize;

use crate::adaptor::galat::{dari_galat_framework, ke_galat_framework};
use crate::adaptor::waktu::sekarang;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::waktu::tanggal;

use super::domain::{self, JenisDiskon, KeadaanTagihan};
use super::models::{BillingGabungan, Diskon, Tagihan, TagihanKomponen, TagihanPendaftaran};
use super::nomor::{JenisDokumen, berikut};

/// Konversi nominal hitung (f64) ke desimal kolom.
fn desimal(angka: f64) -> laravel::numeric::Decimal {
    laravel::numeric::Decimal::try_from(angka).unwrap_or_default()
}

/// Baca nominal desimal kolom sebagai f64 untuk DTO dan domain.
fn angka(nilai: &laravel::numeric::Decimal) -> f64 {
    nilai.to_f64().unwrap_or(0.0)
}

/// Kelipatan pembulatan tagihan; di aplikasi lama dibaca dari konfigurasi dengan bawaan ini.
pub const KELIPATAN_PEMBULATAN: i64 = 500;

/// Baris tagihan pada prop halaman.
#[derive(Serialize)]
pub struct BarisTagihan {
    pub id: i64,
    pub nomor: String,
    pub tanggal: String,
    pub jenis: u32,
    pub potongan: f64,
    pub ppn: f64,
    pub pembulatan: f64,
    pub total: f64,
    pub terkunci: bool,
    pub komponen: Vec<BarisKomponen>,
}

/// Baris komponen tagihan.
#[derive(Serialize)]
pub struct BarisKomponen {
    pub kategori: String,
    pub total: f64,
}

/// Masukan pembuatan tagihan dari satu kunjungan; bentuknya sama dengan halaman lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanTagihan {
    #[validate(required, min_value(1))]
    pub pendaftaran_id: i64,
    #[validate(min_value(0))]
    pub potongan: Option<f64>,
}

/// Masukan rincian komponen.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanRincian {
    #[validate(required)]
    pub kategori: String,
    #[validate(required, min_value(0))]
    pub total: f64,
}

/// Masukan diskon tagihan.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanDiskon {
    #[validate(required)]
    pub jenis: String,
    #[validate(required, min_value(0))]
    pub total: f64,
    #[validate(required, max_length(500))]
    pub alasan: String,
    #[validate(min_value(1))]
    pub dokter_id: Option<i64>,
}

/// Halaman daftar tagihan: terbaru dengan komponennya. Dua kueri berapa pun isinya.
pub async fn halaman() -> laravel::Result<Paginator<BarisTagihan>> {
    let daftar = Tagihan::query().order_by(Tagihan::id.desc()).paginate(25).await?;
    let id_kumpulan: Vec<i64> = daftar.items().iter().map(|t| t.id).collect();
    let mut komponen: Vec<TagihanKomponen> = Vec::new();
    if !id_kumpulan.is_empty() {
        komponen = TagihanKomponen::query()
            .filter(TagihanKomponen::pembayaran_tagihan_id.is_in(&id_kumpulan))
            .order_by(TagihanKomponen::id)
            .get()
            .await?;
    }
    Ok(daftar.map(|t| BarisTagihan {
        id: t.id,
        nomor: t.nomor,
        tanggal: t.tanggal.to_string(),
        jenis: t.jenis,
        potongan: angka(&t.potongan),
        ppn: angka(&t.ppn),
        pembulatan: angka(&t.pembulatan),
        total: angka(&t.total),
        terkunci: t.terkunci,
        komponen: komponen
            .iter()
            .filter(|k| k.pembayaran_tagihan_id == t.id)
            .map(|k| BarisKomponen {
                kategori: k.kategori.clone(),
                total: angka(&k.total),
            })
            .collect(),
    }))
}

/// Buat tagihan terbuka untuk satu kunjungan dan rakit komponennya; tagihan terbuka yang
/// sudah menaungi kunjungan itu dipakai ulang, jadi memanggil lagi tidak menggandakan.
/// Gerbang aplikasi lama dijaga: kunjungan wajib final sebelum tagihan dirakit.
pub async fn buat(input: MasukanTagihan) -> laravel::Result<Tagihan> {
    let kunjungan = kunjungan_final(input.pendaftaran_id).await?;
    let tanggal_hari_ini = tanggal_hari()?;

    db::transaction(async move |_| {
        if let Some(tagihan) = tagihan_terbuka(input.pendaftaran_id).await? {
            return Ok(tagihan);
        }

        let tagihan = buat_tagihan_baru(input.pendaftaran_id, &tanggal_hari_ini).await?;
        rakit_komponen(&tagihan, &kunjungan).await?;
        tetapkan_potongan_awal(&tagihan, input.potongan).await?;
        hitung_ulang(&tagihan).await?;

        Ok(tagihan)
    })
    .await
}

/// Muat kunjungan dan pastikan sudah final sebelum tagihan dibuat.
async fn kunjungan_final(pendaftaran_id: i64) -> laravel::Result<crate::modules::pendaftaran::Pendaftaran> {
    let kunjungan = crate::modules::pendaftaran::Pendaftaran::query()
        .filter(crate::modules::pendaftaran::Pendaftaran::id.eq(pendaftaran_id))
        .first()
        .await?;
    let Some(kunjungan) = kunjungan else {
        invalid!(pendaftaran_id => "Kunjungan tidak ditemukan.");
    };
    if !kunjungan.final_hasil {
        return Err(galat(
            "Ada kunjungan yang belum difinal. Tagihan tidak dapat dibuat sebelum kunjungan selesai.",
        ));
    }

    Ok(kunjungan)
}

/// Tagihan terbuka yang sudah menaungi kunjungan itu, bila ada.
async fn tagihan_terbuka(pendaftaran_id: i64) -> laravel::Result<Option<Tagihan>> {
    let hubungan: Option<TagihanPendaftaran> = TagihanPendaftaran::query()
        .filter(TagihanPendaftaran::pendaftaran_id.eq(pendaftaran_id))
        .first()
        .await
        .map_err(dari_galat_framework)?;

    if let Some(hubungan) = hubungan
        && let Some(tagihan) = Tagihan::query()
            .filter(Tagihan::id.eq(hubungan.pembayaran_tagihan_id))
            .filter(Tagihan::terkunci.eq(false))
            .first()
            .await
            .map_err(dari_galat_framework)?
    {
        return Ok(Some(tagihan));
    }

    Ok(None)
}

/// Buat tagihan terbuka baru dan kaitkan dengan kunjungannya.
async fn buat_tagihan_baru(pendaftaran_id: i64, tanggal_hari_ini: &str) -> laravel::Result<Tagihan> {
    let nomor = berikut(JenisDokumen::Tagihan, tanggal_hari_ini).await?;
    let tagihan = create!(Tagihan {
        nomor,
        tanggal: sekarang(),
        jenis: 1,
        total: laravel::numeric::Decimal::default(),
        potongan: laravel::numeric::Decimal::default(),
        ppn: laravel::numeric::Decimal::default(),
        pembulatan: laravel::numeric::Decimal::default(),
        terkunci: false,
    })
    .await?;
    create!(TagihanPendaftaran {
        pembayaran_tagihan_id: tagihan.id,
        pendaftaran_id,
    })
    .await?;

    Ok(tagihan)
}

/// Rakit komponen kunjungan: registrasi, tindakan, laboratorium, radiologi, obat, dan
/// akomodasi; idempoten karena komponen ditulis per kategori.
async fn rakit_komponen(
    tagihan: &Tagihan,
    kunjungan: &crate::modules::pendaftaran::Pendaftaran,
) -> laravel::Result<()> {
    for (kategori, total) in komponen_kunjungan(kunjungan).await? {
        if total > 0.0 {
            upsert_komponen(tagihan.id, kategori, domain::bulat2(total)).await?;
        }
    }

    Ok(())
}

/// Tetapkan potongan awal dari masukan, atau total diskon tersimpan bila masukan kosong.
async fn tetapkan_potongan_awal(tagihan: &Tagihan, potongan_input: Option<f64>) -> laravel::Result<()> {
    let diskon_tersimpan = total_diskon(tagihan).await.unwrap_or(0.0);
    let potongan = potongan_input.unwrap_or(diskon_tersimpan);
    if potongan > 0.0 {
        tetapkan_potongan(tagihan, potongan).await?;
    }

    Ok(())
}

/// Catat komponen kategori pada tagihan, lalu hitung ulang total dan pembulatannya.
/// Tagihan terkunci menolak perubahan dengan pesan lama.
pub async fn tambah_rincian(input: MasukanRincian, tagihan: Tagihan) -> laravel::Result<TagihanKomponen> {
    let Some(kategori) = domain::kategori_dari_kode(&input.kategori) else {
        return Err(galat("Kategori rincian tidak dikenal."));
    };
    if tagihan.terkunci {
        return Err(galat("Tagihan sudah dikunci. Rincian tidak dapat diubah."));
    }

    let mut baris: Option<TagihanKomponen> = TagihanKomponen::query()
        .filter(TagihanKomponen::pembayaran_tagihan_id.eq(tagihan.id))
        .filter(TagihanKomponen::kategori.eq(kategori.kode()))
        .first()
        .await
        .map_err(dari_galat_framework)?;

    if let Some(lama) = &mut baris {
        laravel::model::update!(lama {
            total: desimal(input.total)
        })
        .await
        .map_err(dari_galat_framework)?;
    } else {
        baris = Some(
            create!(TagihanKomponen {
                pembayaran_tagihan_id: tagihan.id,
                kategori: kategori.kode().to_owned(),
                total: desimal(input.total),
            })
            .await?,
        );
    }
    hitung_ulang(&tagihan).await?;

    Ok(baris.expect("komponen baru saja dibuat"))
}

/// Tambah diskon pada tagihan: diskon dokter wajib menyebut dokter penyetujuinya, diskon lain
/// tidak boleh memakainya, dan jumlah diskon tidak melebihi nilai komponen.
pub async fn tambah_diskon(petugas: Option<i64>, input: MasukanDiskon, tagihan: Tagihan) -> laravel::Result<Diskon> {
    let Some(jenis) = JenisDiskon::dari_kode(&input.jenis) else {
        return Err(galat("Jenis diskon tidak dikenal."));
    };
    if jenis.dari_dokter() && input.dokter_id.is_none() {
        return Err(galat("Diskon dokter wajib menyebut dokter yang menyetujui."));
    }
    if !jenis.dari_dokter() && input.dokter_id.is_some() {
        return Err(galat("Diskon non-dokter tidak boleh dipasangkan dokter."));
    }
    if tagihan.terkunci {
        return Err(galat("Tagihan sudah dikunci. Rincian tidak dapat diubah."));
    }

    let mut sudah = 0.0;
    for d in Diskon::query()
        .filter(Diskon::pembayaran_tagihan_id.eq(tagihan.id))
        .get()
        .await
        .map_err(dari_galat_framework)?
    {
        sudah += angka(&d.total);
    }
    let komponen = jumlah_komponen(&tagihan).await?;
    if sudah + input.total > komponen {
        return Err(galat("Total diskon melebihi nilai tagihan."));
    }

    let baris = create!(Diskon {
        pembayaran_tagihan_id: tagihan.id,
        jenis: kode_jenis(jenis).to_owned(),
        dokter_id: input.dokter_id,
        total: desimal(input.total),
        alasan: input.alasan.clone(),
        petugas,
    })
    .await?;
    hitung_ulang(&tagihan).await?;

    Ok(baris)
}

/// Kunci tagihan: isi potongan dari diskon, pembulatan, total bersih, dan tandai terkunci
/// atas nama petugas yang mengunci. Tagihan tanpa rincian tidak dapat dikunci.
pub async fn kunci(petugas: Option<i64>, tagihan: Tagihan) -> laravel::Result<Tagihan> {
    if tagihan.terkunci {
        return Ok(tagihan);
    }
    let komponen = jumlah_komponen(&tagihan).await?;
    if komponen <= 0.0 {
        return Err(galat("Tagihan tanpa rincian tidak dapat dikunci."));
    }
    let potongan = total_diskon(&tagihan).await?;
    let keadaan = KeadaanTagihan {
        jumlah_komponen: komponen,
        potongan,
        ppn: angka(&tagihan.ppn),
    };
    let bersih = domain::total_tagihan(keadaan);
    let pembulatan = domain::pembulatan(bersih, KELIPATAN_PEMBULATAN);

    let mut tagihan = tagihan;
    update!(tagihan {
        potongan: desimal(domain::bulat2(potongan)),
        pembulatan: desimal(pembulatan),
        total: desimal(domain::bulat2(bersih + pembulatan)),
        terkunci: true,
        dikunci_oleh: petugas,
        dikunci_pada: Some(sekarang()),
    })
    .await
    .map_err(dari_galat_framework)?;

    Ok(tagihan)
}

/// Jumlah seluruh komponen tagihan; satu kueri agregat.
pub async fn jumlah_komponen(tagihan: &Tagihan) -> laravel::Result<f64> {
    let jumlah: laravel::numeric::Decimal = db::query!(
        "SELECT COALESCE(SUM(total), 0) FROM pembayaran_tagihan_komponens WHERE pembayaran_tagihan_id = {tagihan.id}"
    )
    .scalar::<laravel::numeric::Decimal>()
    .await?
    .unwrap_or_default();

    Ok(angka(&jumlah))
}

/// Rincian biaya per kategori untuk satu kunjungan, mengikuti komposisi billing Khanza
/// (`PerakitTagihan`): registrasi, tindakan, laboratorium, radiologi, obat, dan akomodasi.
async fn komponen_kunjungan(
    kunjungan: &crate::modules::pendaftaran::Pendaftaran,
) -> laravel::Result<Vec<(&'static str, f64)>> {
    let no_rawat = kunjungan.nomor_register.clone();

    let tindakan = total_tindakan(&no_rawat).await?;
    let laboratorium = total_laboratorium(kunjungan.id).await?;
    let radiologi = total_radiologi(kunjungan.id).await?;
    let obat = total_obat(&no_rawat).await?;
    let akomodasi = total_akomodasi(kunjungan.id).await?;

    Ok(vec![
        (
            "administrasi",
            kunjungan
                .biaya_registrasi
                .as_ref()
                .and_then(|v| v.to_f64())
                .unwrap_or(0.0),
        ),
        ("prosedur_non_bedah", tindakan),
        ("laboratorium", laboratorium),
        ("radiologi", radiologi),
        ("obat", obat),
        ("akomodasi", akomodasi),
    ])
}

/// Tindakan dokter dan bidan satu kunjungan, dijumlahkan dari harga per baris SOAP.
async fn total_tindakan(no_rawat: &str) -> laravel::Result<f64> {
    let dokter: f64 = crate::modules::pelayanan::SoapDokterTindakan::query()
        .filter(crate::modules::pelayanan::SoapDokterTindakan::no_rawat.eq(no_rawat))
        .get()
        .await?
        .iter()
        .map(|t| domain::urai_nominal(t.harga.as_deref().unwrap_or_default()))
        .sum();
    let bidan: f64 = crate::modules::pelayanan::SoapBidanTindakan::query()
        .filter(crate::modules::pelayanan::SoapBidanTindakan::no_rawat.eq(no_rawat))
        .get()
        .await?
        .iter()
        .map(|t| domain::urai_nominal(t.harga.as_deref().unwrap_or_default()))
        .sum();

    Ok(dokter + bidan)
}

/// Tarif laboratorium satu kunjungan lewat order milik kunjungan itu.
async fn total_laboratorium(pendaftaran_id: i64) -> laravel::Result<f64> {
    let orders: Vec<i64> = crate::modules::penunjang::LabOrder::query()
        .filter(crate::modules::penunjang::LabOrder::pendaftaran_id.eq(pendaftaran_id))
        .get()
        .await?
        .iter()
        .map(|o| o.id)
        .collect();
    if orders.is_empty() {
        return Ok(0.0);
    }

    Ok(crate::modules::penunjang::LabOrderItem::query()
        .filter(crate::modules::penunjang::LabOrderItem::lab_order_id.is_in(&orders))
        .get()
        .await?
        .iter()
        .map(|i| i.tarif.as_ref().and_then(|v| v.to_f64()).unwrap_or(0.0))
        .sum())
}

/// Tarif radiologi satu kunjungan lewat order milik kunjungan itu.
async fn total_radiologi(pendaftaran_id: i64) -> laravel::Result<f64> {
    let orders: Vec<i64> = crate::modules::penunjang::RadiologiOrder::query()
        .filter(crate::modules::penunjang::RadiologiOrder::pendaftaran_id.eq(pendaftaran_id))
        .get()
        .await?
        .iter()
        .map(|o| o.id)
        .collect();
    if orders.is_empty() {
        return Ok(0.0);
    }

    Ok(crate::modules::penunjang::RadiologiOrderItem::query()
        .filter(crate::modules::penunjang::RadiologiOrderItem::radiologi_order_id.is_in(&orders))
        .get()
        .await?
        .iter()
        .map(|i| i.tarif.as_ref().and_then(|v| v.to_f64()).unwrap_or(0.0))
        .sum())
}

/// Total nota apotek satu kunjungan.
async fn total_obat(no_rawat: &str) -> laravel::Result<f64> {
    Ok(crate::modules::apotek::Apotek::query()
        .filter(crate::modules::apotek::Apotek::no_rawat.eq(no_rawat))
        .get()
        .await?
        .iter()
        .map(|a| a.total.to_f64().unwrap_or(0.0))
        .sum())
}

/// Akomodasi rawat inap satu kunjungan dari billing gabungan milik modul ini.
async fn total_akomodasi(pendaftaran_id: i64) -> laravel::Result<f64> {
    Ok(BillingGabungan::query()
        .filter(BillingGabungan::pendaftaran_id.eq(pendaftaran_id))
        .get()
        .await?
        .iter()
        .map(|b| angka(&b.total_akomodasi))
        .sum())
}

/// Tulis atau perbarui satu komponen kategori tagihan.
async fn upsert_komponen(tagihan_id: i64, kategori: &str, total: f64) -> laravel::Result<()> {
    if let Some(mut lama) = TagihanKomponen::query()
        .filter(TagihanKomponen::pembayaran_tagihan_id.eq(tagihan_id))
        .filter(TagihanKomponen::kategori.eq(kategori))
        .first()
        .await?
    {
        laravel::model::update!(lama { total: desimal(total) }).await?;
        return Ok(());
    }

    create!(TagihanKomponen {
        pembayaran_tagihan_id: tagihan_id,
        kategori: kategori.to_owned(),
        total: desimal(total),
    })
    .await?;

    Ok(())
}

/// Tetapkan potongan tagihan (nilai positif) lalu hitung ulang total dan pembulatannya.
async fn tetapkan_potongan(tagihan: &Tagihan, potongan: f64) -> laravel::Result<()> {
    if tagihan.terkunci {
        return Err(galat("Tagihan sudah dikunci. Rincian tidak dapat diubah."));
    }
    let mut salinan = tagihan.clone();
    update!(salinan {
        potongan: desimal(domain::bulat2(potongan.max(0.0))),
    })
    .await
    .map_err(dari_galat_framework)?;
    hitung_ulang(tagihan).await
}

/// Jumlah diskon tagihan; satu kueri agregat.
pub async fn total_diskon(tagihan: &Tagihan) -> laravel::Result<f64> {
    let jumlah: laravel::numeric::Decimal =
        db::query!("SELECT COALESCE(SUM(total), 0) FROM pembayaran_diskons WHERE pembayaran_tagihan_id = {tagihan.id}")
            .scalar::<laravel::numeric::Decimal>()
            .await?
            .unwrap_or_default();

    Ok(angka(&jumlah))
}

/// Hitung ulang pembulatan dan total tagihan dari komponen dan diskon tersimpan.
pub async fn hitung_ulang(tagihan: &Tagihan) -> laravel::Result<()> {
    let komponen = jumlah_komponen(tagihan).await?;
    let potongan = total_diskon(tagihan).await?;
    let keadaan = KeadaanTagihan {
        jumlah_komponen: komponen,
        potongan,
        ppn: angka(&tagihan.ppn),
    };
    let bersih = domain::total_tagihan(keadaan);
    let pembulatan = domain::pembulatan(bersih, KELIPATAN_PEMBULATAN);
    let mut salinan = tagihan.clone();
    update!(salinan {
        potongan: desimal(domain::bulat2(potongan)),
        pembulatan: desimal(pembulatan),
        total: desimal(domain::bulat2(bersih + pembulatan)),
    })
    .await
}

/// Tanggal hari ini menurut zona aplikasi, bentuknya YYYY-MM-DD.
fn tanggal_hari() -> laravel::Result<String> {
    Ok(tanggal(sekarang())
        .map_err(|galat| laravel::Error::msg(galat.to_string()))?
        .to_string())
}

/// Kode jenis diskon seperti yang tersimpan.
fn kode_jenis(jenis: JenisDiskon) -> &'static str {
    match jenis {
        JenisDiskon::Umum => "umum",
        JenisDiskon::Administrasi => "administrasi",
        JenisDiskon::Dokter => "dokter",
        JenisDiskon::Sarana => "sarana",
        JenisDiskon::Paramedis => "paramedis",
    }
}

/// Galat aturan bisnis tagihan.
fn galat(pesan: &str) -> laravel::Error {
    ke_galat_framework(Galat::baru(JenisGalat::AturanBisnis, pesan))
}
