//! Aksi pembayaran kasir: daftar transaksi, halaman pembayaran, dan pencatatan faktur
//! dengan kunci atomik (perilaku `Kasir_Controller` + `KunciAtomik` aplikasi lama).

use jiff::civil::Date;
use laravel::db;
use laravel::model::create;
use laravel::pagination::Paginator;
use serde::Serialize;
use serde_json::Value;

use crate::adaptor::galat::{dari_galat_framework, ke_galat_framework};
use crate::adaptor::waktu::sekarang;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::kontrak::{KunciAtomik, dengan_kunci};
use crate::kernel::waktu::tanggal;

use super::domain::{self, PembayaranKanal};

/// Konversi nominal hitung (f64) ke desimal kolom.
fn desimal(angka: f64) -> laravel::numeric::Decimal {
    laravel::numeric::Decimal::try_from(angka).unwrap_or_default()
}
use super::models::{Kasir, KasirDetail};

/// Baris transaksi kasir pada prop halaman.
#[derive(Serialize)]
pub struct BarisKasir {
    pub id: i64,
    pub kode_faktur: String,
    pub no_rawat: Option<String>,
    pub no_rm: String,
    pub nama: String,
    pub poli: String,
    pub penjamin: String,
    pub tanggal: String,
    pub total: f64,
    pub kembalian: f64,
}

/// Masukan pembayaran faktur kasir, sama seperti form halaman pembayaran lama. Rincian
/// dikirim sebagai JSON pada `data`; subtotal, kembalian, dan kekurangan dihitung server.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanBayar {
    #[validate(required, max_length(40))]
    pub kode_faktur: String,
    pub no_rawat: Option<String>,
    #[validate(required, max_length(20))]
    pub no_rm: String,
    pub pasien_id: Option<i64>,
    #[validate(required, max_length(150))]
    pub nama: String,
    pub sex: Option<String>,
    pub usia: Option<String>,
    pub alamat: Option<String>,
    #[validate(required, max_length(100))]
    pub poli: String,
    pub poli_id: Option<i64>,
    pub dokter: Option<String>,
    pub dokter_id: Option<i64>,
    #[validate(required, max_length(100))]
    pub jenis_perawatan: String,
    #[validate(required, max_length(100))]
    pub penjamin: String,
    pub penjamin_id: Option<i64>,
    #[validate(required, max_length(5000))]
    pub data: String,
    #[validate(min_value(0))]
    pub potongan_harga: Option<f64>,
    #[validate(min_value(0))]
    pub administrasi: Option<f64>,
    #[validate(min_value(0))]
    pub materai: Option<f64>,
    #[validate(required, min_value(0))]
    pub total: f64,
    #[validate(required)]
    pub payment_method_1: String,
    #[validate(required, min_value(0))]
    pub payment_nominal_1: f64,
    pub payment_type_1: Option<String>,
    pub payment_ref_1: Option<String>,
    pub payment_method_2: Option<String>,
    pub payment_nominal_2: Option<f64>,
    pub payment_type_2: Option<String>,
    pub payment_ref_2: Option<String>,
    pub payment_method_3: Option<String>,
    pub payment_nominal_3: Option<f64>,
    pub payment_type_3: Option<String>,
    pub payment_ref_3: Option<String>,
}

/// Daftar transaksi kasir terbaru dengan saring tanggal dan nomor rekam medis.
pub async fn daftar(saringan: &Saringan) -> laravel::Result<Paginator<BarisKasir>> {
    let mut kueri = Kasir::query().order_by(Kasir::id.desc());
    if let Some(no_rm) = saringan.search_rm.as_deref().filter(|s| !s.is_empty()) {
        kueri = kueri.filter(Kasir::no_rm.contains(no_rm));
    }
    if let Some(mulai) = saringan.start_date {
        kueri = kueri.filter(Kasir::tanggal.ge(mulai));
    }
    if let Some(akhir) = saringan.end_date {
        kueri = kueri.filter(Kasir::tanggal.le(akhir));
    }
    let halaman = kueri.paginate(saringan.per_page.unwrap_or(10)).await?;

    Ok(halaman.map(|t| BarisKasir {
        id: t.id,
        kode_faktur: t.kode_faktur,
        no_rawat: t.no_rawat,
        no_rm: t.no_rm,
        nama: t.nama,
        poli: t.poli,
        penjamin: t.penjamin,
        tanggal: t.tanggal.to_string(),
        total: t.total.to_f64().unwrap_or(0.0),
        kembalian: t.kembalian.to_f64().unwrap_or(0.0),
    }))
}

/// Saringan halaman kasir, sama dengan `filters` aplikasi lama.
#[laravel::query]
pub struct Saringan {
    pub search_rm: Option<String>,
    pub start_date: Option<Date>,
    pub end_date: Option<Date>,
    #[validate(min_value(1), max_value(100))]
    pub per_page: Option<u64>,
}

/// Rincian satu faktur untuk halaman pembayaran dan pratinjau.
pub async fn rincian_faktur(kode_faktur: &str) -> laravel::Result<(Option<Kasir>, Vec<KasirDetail>)> {
    let faktur = Kasir::query()
        .filter(Kasir::kode_faktur.eq(kode_faktur))
        .first()
        .await?;
    let rincian = KasirDetail::query()
        .filter(KasirDetail::kode_faktur.eq(kode_faktur))
        .order_by(KasirDetail::id)
        .get()
        .await?;

    Ok((faktur, rincian))
}

/// Data cetak bill kasir satu faktur terbayar, seperti `generatePdf` lama: header faktur
/// tersimpan dan rincian lunasnya (nama diskon menjadi nama baris bila obat/tindakan kosong).
/// Kode faktur tak dikenal menjawab 404.
pub async fn data_cetak(kode_faktur: &str) -> laravel::Result<Value> {
    let (faktur, rincian) = rincian_faktur(kode_faktur).await?;
    let faktur = faktur.ok_or_else(|| laravel::abort(404))?;

    Ok(serde_json::json!({
        "kasir": {
            "kode_faktur": faktur.kode_faktur,
            "no_rawat": faktur.no_rawat,
            "no_rm": faktur.no_rm,
            "nama": faktur.nama,
            "sex": faktur.sex,
            "usia": faktur.usia,
            "alamat": faktur.alamat,
            "poli": faktur.poli,
            "dokter": faktur.dokter,
            "penjamin": faktur.penjamin,
            "jenis_perawatan": faktur.jenis_perawatan,
            "tanggal": faktur.tanggal.to_string(),
            "sub_total": faktur.sub_total.to_f64().unwrap_or(0.0),
            "potongan_harga": faktur.potongan_harga.to_f64().unwrap_or(0.0),
            "administrasi": faktur.administrasi.to_f64().unwrap_or(0.0),
            "materai": faktur.materai.to_f64().unwrap_or(0.0),
            "total": faktur.total.to_f64().unwrap_or(0.0),
            "kembalian": faktur.kembalian.to_f64().unwrap_or(0.0),
        },
        "details": rincian.iter().map(|r| serde_json::json!({
            "nama_obat_tindakan": r.nama_obat_tindakan.clone().or_else(|| r.nama_diskon.clone()).unwrap_or_else(|| "-".to_owned()),
            "harga_obat_tindakan": r.harga_obat_tindakan.as_ref().or(r.harga_diskon.as_ref()).and_then(|v| v.to_f64()).unwrap_or(0.0),
            "qty_pelaksana": r.pelaksana.clone().unwrap_or_else(|| r.qty.to_f64().unwrap_or(0.0).to_string()),
            "total": r.total.to_f64().unwrap_or(0.0),
        })).collect::<Vec<_>>(),
    }))
}

/// Pratinjau rincian faktur untuk API `previewData`: bentuknya sama dengan balasan lama.
pub async fn pratinjau(kode_faktur: &str) -> laravel::Result<Vec<Value>> {
    let (_, rincian) = rincian_faktur(kode_faktur).await?;

    Ok(rincian
        .iter()
        .filter(|r| r.nama_diskon.is_none())
        .map(|r| {
            serde_json::json!({
                "jenis_tindakan": r.nama_obat_tindakan.clone().unwrap_or_else(|| "-".to_owned()),
                "harga": r.harga_obat_tindakan.as_ref().and_then(|v| v.to_f64()).unwrap_or(0.0),
                "jenis_pelaksana": r.pelaksana.clone().unwrap_or_else(|| "-".to_owned()),
            })
        })
        .collect())
}

/// Catat pembayaran satu faktur.
///
/// Total dihitung ulang server dari rincian yang dikirim (tindakan, obat, diskon) plus
/// administrasi dan materai, bukan dari `total` klien; perbedaannya menolak pembayaran
/// (409) seperti gerbang aplikasi lama. Kembalian dan kekurangan dihitung server; pembayaran
/// yang kurang ditolak. Sebelum disimpan, faktur memegang kunci atomiknya. Setelah faktur
/// tersimpan, kait [`kait_terbayar`] menandai faktur apotek dan rincian tindakan kunjungan
/// terbayar pada modul pemiliknya; gagalnya hanya dicatat, pembayaran tetap sah seperti lama.
pub async fn bayar(input: MasukanBayar) -> laravel::Result<Kasir> {
    let hitung = hitung_bayar(&input)?;

    let kunci = laravel::resolve::<dyn KunciAtomik>().await?;
    let nama_kunci = format!("kasir-add:{}", input.kode_faktur);
    let tanggal_hari_ini = tanggal_hari()?;
    let data = input;

    dengan_kunci(
        &*kunci,
        &nama_kunci,
        std::time::Duration::from_secs(10),
        std::time::Duration::from_secs(5),
        async move {
            // Cek duplikat di dalam kunci tetapi di luar transaksi agar status
            // konfliknya tidak hilang tertelan pembungkus transaksi.
            cek_belum_dibayar(&data.kode_faktur).await.map_err(|galat| {
                if galat.status().as_u16() == 409 {
                    Galat::baru(JenisGalat::Konflik, galat.to_string())
                } else {
                    dari_galat_framework(galat)
                }
            })?;
            simpan_bayar(data, hitung, tanggal_hari_ini)
                .await
                .map_err(dari_galat_framework)
        },
    )
    .await
    .map_err(ke_galat_framework)
}

/// Hasil hitungan pembayaran yang terverifikasi dari masukan klien.
struct HitunganBayar {
    rincian: Vec<BarisRincian>,
    tagihan: f64,
    sub_total: f64,
    potongan: f64,
    administrasi: f64,
    materai: f64,
    kembalian: f64,
}

/// Urai rincian, hitung ulang total server, dan tolak total tidak cocok atau kurang bayar.
fn hitung_bayar(input: &MasukanBayar) -> laravel::Result<HitunganBayar> {
    let rincian = urai_rincian(&input.data)?;
    let sub_total = domain::bulat2(jumlah_rincian(&rincian));
    let potongan = domain::bulat2(input.potongan_harga.unwrap_or(0.0).max(0.0));
    let administrasi = domain::bulat2(input.administrasi.unwrap_or(0.0).max(0.0));
    let materai = domain::bulat2(input.materai.unwrap_or(0.0).max(0.0));
    let tagihan = domain::bulat2(sub_total - potongan + administrasi + materai);
    if (tagihan - input.total).abs() > 0.01 {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::Konflik,
            "Total tagihan tidak cocok dengan rincian kunjungan. Muat ulang halaman pembayaran lalu coba lagi.",
        )));
    }

    let dibayar = PembayaranKanal {
        nominal_1: input.payment_nominal_1,
        nominal_2: input.payment_nominal_2.unwrap_or(0.0),
        nominal_3: input.payment_nominal_3.unwrap_or(0.0),
    };
    let (kembalian, kurang) = domain::kembalian_dan_kurang(tagihan, dibayar);
    if kurang > 0.0 {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::AturanBisnis,
            format!(
                "Pembayaran masih kurang Rp {}. Pembayaran ditolak.",
                domain::format_nominal(kurang)
            ),
        )));
    }

    Ok(HitunganBayar {
        rincian,
        tagihan,
        sub_total,
        potongan,
        administrasi,
        materai,
        kembalian,
    })
}

/// Satu baris rincian yang dikirim form pembayaran.
struct BarisRincian {
    nama: String,
    harga: f64,
    qty: f64,
    /// Diskon dihitung sebagai pengurang, bukan penambah subtotal.
    diskon: bool,
    total: f64,
}

/// Urai `data` JSON dari form pembayaran: `tindakan`, `apotek`, dan `diskon`.
fn urai_rincian(data: &str) -> laravel::Result<Vec<BarisRincian>> {
    let hasil = serde_json::from_str::<Value>(data).unwrap_or(Value::Null);
    let Some(bagian) = hasil.as_object() else {
        return Ok(Vec::new());
    };

    let mut hasil = Vec::new();
    if let Some(Value::Array(tindakan)) = bagian.get("tindakan") {
        for t in tindakan {
            hasil.push(BarisRincian {
                nama: teks(t, "jenis_tindakan"),
                harga: angka(t, "harga"),
                qty: 1.0,
                diskon: false,
                total: angka(t, "total"),
            });
        }
    }
    if let Some(Value::Array(apotek)) = bagian.get("apotek") {
        for a in apotek {
            hasil.push(BarisRincian {
                nama: teks(a, "nama_obat_alkes"),
                harga: angka(a, "harga"),
                qty: angka(a, "qty").max(1.0),
                diskon: false,
                total: angka(a, "total"),
            });
        }
    }
    if let Some(Value::Array(diskon)) = bagian.get("diskon") {
        for d in diskon {
            hasil.push(BarisRincian {
                nama: teks(d, "nama"),
                harga: angka(d, "harga").abs(),
                qty: 1.0,
                diskon: true,
                total: angka(d, "nilai").abs(),
            });
        }
    }

    Ok(hasil)
}

/// Ambil teks dari objek JSON, kosong bila tidak ada.
fn teks(nilai: &Value, kunci: &str) -> String {
    nilai.get(kunci).and_then(|v| v.as_str()).unwrap_or_default().to_owned()
}

/// Ambil angka dari objek JSON; teks angka juga diterima, nol bila tidak ada.
fn angka(nilai: &Value, kunci: &str) -> f64 {
    match nilai.get(kunci) {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => domain::urai_nominal(s),
        _ => 0.0,
    }
}

/// Jumlah subtotal dari rincian: penambah dikurangi diskon, seperti cara halaman lama
/// menjumlahkannya.
fn jumlah_rincian(rincian: &[BarisRincian]) -> f64 {
    let mut jumlah = 0.0;
    for r in rincian {
        if r.diskon {
            jumlah -= r.total;
        } else {
            jumlah += r.harga * r.qty.max(1.0);
        }
    }
    jumlah
}

/// Simpan faktur dan rinciannya dalam satu transaksi.
async fn simpan_bayar(input: MasukanBayar, hitung: HitunganBayar, tanggal_hari_ini: Date) -> laravel::Result<Kasir> {
    db::transaction(async move |_| {
        cek_belum_dibayar(&input.kode_faktur).await?;
        let kasir = buat_kasir(&input, &hitung, tanggal_hari_ini).await?;
        simpan_rincian(&input, &hitung.rincian, tanggal_hari_ini).await?;
        jalankan_kait_terbayar(&input).await;

        Ok(kasir)
    })
    .await
}

/// Tolak faktur dengan kode yang sudah tersimpan.
async fn cek_belum_dibayar(kode_faktur: &str) -> laravel::Result<()> {
    let sudah = Kasir::query()
        .filter(Kasir::kode_faktur.eq(kode_faktur))
        .exists()
        .await?;
    if sudah {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::Konflik,
            "Faktur ini sudah dibayar.",
        )));
    }
    Ok(())
}

/// Buat baris faktur kasir dari masukan dan hitungan terverifikasi.
async fn buat_kasir(input: &MasukanBayar, hitung: &HitunganBayar, tanggal_hari_ini: Date) -> laravel::Result<Kasir> {
    create!(Kasir {
        kode_faktur: input.kode_faktur.clone(),
        no_rawat: input.no_rawat.clone(),
        pasien_id: input.pasien_id,
        no_rm: input.no_rm.clone(),
        nama: input.nama.clone(),
        sex: input.sex.clone(),
        usia: input.usia.clone(),
        alamat: input.alamat.clone(),
        poli_id: input.poli_id,
        poli: input.poli.clone(),
        dokter_id: input.dokter_id,
        dokter: input.dokter.clone(),
        jenis_perawatan: input.jenis_perawatan.clone(),
        penjamin_id: input.penjamin_id,
        penjamin: input.penjamin.clone(),
        tanggal: tanggal_hari_ini,
        sub_total: desimal(hitung.sub_total),
        potongan_harga: desimal(hitung.potongan),
        administrasi: desimal(hitung.administrasi),
        materai: desimal(hitung.materai),
        total: desimal(hitung.tagihan),
        kembalian: desimal(hitung.kembalian),
    })
    .await
}

/// Simpan tiap baris rincian: diskon sebagai baris diskon, lainnya sebagai obat/tindakan.
async fn simpan_rincian(input: &MasukanBayar, rincian: &[BarisRincian], tanggal_rincian: Date) -> laravel::Result<()> {
    for r in rincian {
        if r.diskon {
            create!(KasirDetail {
                kode_faktur: input.kode_faktur.clone(),
                no_rawat: input.no_rawat.clone(),
                no_rm: input.no_rm.clone(),
                nama_diskon: Some(r.nama.clone()),
                harga_diskon: Some(desimal(r.harga)),
                qty: laravel::numeric::Decimal::from(1),
                subtotal: desimal(r.total),
                total: desimal(r.total),
                tanggal: tanggal_rincian,
            })
            .await?;
        } else {
            create!(KasirDetail {
                kode_faktur: input.kode_faktur.clone(),
                no_rawat: input.no_rawat.clone(),
                no_rm: input.no_rm.clone(),
                nama_obat_tindakan: Some(r.nama.clone()),
                harga_obat_tindakan: Some(desimal(r.harga)),
                pelaksana: None,
                qty: desimal(r.qty),
                subtotal: desimal(r.harga * r.qty.max(1.0)),
                total: desimal(r.total),
                tanggal: tanggal_rincian,
            })
            .await?;
        }
    }
    Ok(())
}

/// Kait pasca-pembayaran aplikasi lama: status faktur apotek dan rincian tindakan
/// kunjungan berubah setelah faktur kasir tersimpan, di luar transaksinya seperti
/// `save()` berurutan lama. Gagalnya tidak menggugurkan pembayaran yang sudah sah.
async fn jalankan_kait_terbayar(input: &MasukanBayar) {
    if let Err(galat) = super::kait_terbayar::terapkan(&input.kode_faktur, input.no_rawat.as_deref()).await {
        tracing::warn!("kait terbayar untuk faktur {} dilewati: {galat}", input.kode_faktur);
    }
}

/// Tanggal hari ini menurut zona aplikasi.
fn tanggal_hari() -> laravel::Result<Date> {
    tanggal(sekarang()).map_err(|galat| laravel::Error::msg(galat.to_string()))
}
