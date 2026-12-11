//! Aksi jurnal umum: daftar berpaginasi dan penyimpanan dengan aturan seimbang
//! (perilaku `LayananJurnal` aplikasi lama).

use jiff::civil::Date;
use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::pagination::Paginator;
use laravel::validation::invalid;
use serde::Serialize;

use crate::kernel::galat::{Galat, JenisGalat};

use super::models::{Coa, JurnalUmum, JurnalUmumDetail};

/// Baris jurnal pada prop halaman (`daftar.data[]`).
#[derive(Serialize)]
pub struct BarisJurnal {
    pub id: i64,
    pub nomor: String,
    pub tanggal: String,
    pub keterangan: Option<String>,
    pub total_debit: f64,
    pub total_kredit: f64,
    pub diposting: bool,
    pub details: Vec<BarisDetail>,
}

/// Baris rincian jurnal bersama COA-nya.
#[derive(Serialize)]
pub struct BarisDetail {
    pub coa_id: i64,
    pub kode_coa: Option<String>,
    pub nama_coa: Option<String>,
    pub debit: f64,
    pub kredit: f64,
}

/// Masukan form jurnal; bentuknya sama dengan yang dikirim halaman lama.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required, max_length(40))]
    pub nomor: String,
    #[validate(required)]
    pub tanggal: Date,
    #[validate(max_length(200))]
    pub keterangan: Option<String>,
    #[validate(required, max_items(200))]
    pub details: Vec<ItemJurnal>,
}

/// Satu baris rincian jurnal.
#[laravel::input]
#[validate(anyone)]
pub struct ItemJurnal {
    #[validate(required, exists(Coa::id))]
    pub coa_id: i64,
    #[validate(min_value(0))]
    pub debit: Option<f64>,
    #[validate(min_value(0))]
    pub kredit: Option<f64>,
}

/// Halaman daftar jurnal: jurnal terbaru dengan rincian dan COA-nya. Tiga kueri berapa pun
/// isinya.
pub async fn halaman() -> laravel::Result<(Paginator<BarisJurnal>, Vec<Coa>)> {
    let daftar = JurnalUmum::query().order_by(JurnalUmum::id.desc()).paginate(25).await?;
    let (_id_coa, rincian, nama_coa) = relasi(daftar.items()).await?;
    let isi = daftar.map(|j| BarisJurnal {
        id: j.id,
        nomor: j.nomor,
        tanggal: j.tanggal.to_string(),
        keterangan: j.keterangan,
        total_debit: j.total_debit.to_f64().unwrap_or(0.0),
        total_kredit: j.total_kredit.to_f64().unwrap_or(0.0),
        diposting: j.diposting,
        details: rincian
            .iter()
            .filter(|r| r.1 == j.id)
            .map(|r| BarisDetail {
                coa_id: r.0.coa_id,
                kode_coa: nama_coa.get(&r.0.coa_id).map(|c| c.0.clone()),
                nama_coa: nama_coa.get(&r.0.coa_id).map(|c| c.1.clone()),
                debit: r.0.debit.to_f64().unwrap_or(0.0),
                kredit: r.0.kredit.to_f64().unwrap_or(0.0),
            })
            .collect(),
    });

    Ok((isi, pilihan_coa().await?))
}

/// Rincian jurnal halaman dan nama COA-nya: dua kueri.
async fn relasi(
    baris: &[JurnalUmum],
) -> laravel::Result<(
    Vec<i64>,
    Vec<(JurnalUmumDetail, i64)>,
    std::collections::BTreeMap<i64, (String, String)>,
)> {
    let id_kumpulan: Vec<i64> = baris.iter().map(|j| j.id).collect();
    if id_kumpulan.is_empty() {
        return Ok((Vec::new(), Vec::new(), Default::default()));
    }
    let rincian: Vec<JurnalUmumDetail> = JurnalUmumDetail::query()
        .filter(JurnalUmumDetail::jurnal_id.is_in(&id_kumpulan))
        .order_by(JurnalUmumDetail::id)
        .get()
        .await?;
    let pasangan: Vec<i64> = rincian.iter().map(|r| r.jurnal_id).collect();
    let mut hasil = Vec::new();
    for r in &rincian {
        hasil.push((r.clone(), r.jurnal_id));
    }
    Ok((pasangan, hasil, nama_coa().await?))
}

/// Peta id COA → {kode, nama}; satu kueri.
async fn nama_coa() -> laravel::Result<std::collections::BTreeMap<i64, (String, String)>> {
    Ok(Coa::query()
        .order_by(Coa::kode)
        .get()
        .await?
        .into_iter()
        .map(|c| (c.id, (c.kode, c.nama)))
        .collect())
}

/// Pilihan COA untuk form; satu kueri.
pub async fn pilihan_coa() -> laravel::Result<Vec<Coa>> {
    Coa::query().order_by(Coa::kode).get().await
}

/// Simpan jurnal baru memakai aturan `LayananJurnal`: tiap baris berisi debit atau kredit, nomor
/// harus unik, total debit sama dengan total kredit (dua desimal).
pub async fn simpan(input: Masukan) -> laravel::Result<()> {
    let sudah = JurnalUmum::query()
        .filter(JurnalUmum::nomor.eq(&input.nomor))
        .exists()
        .await?;
    if sudah {
        invalid!(nomor => "Nomor jurnal sudah dipakai.");
    }
    let (total_debit, total_kredit) = periksa_details(&input.details)?;

    db::transaction(async move |_| {
        let jurnal = create!(JurnalUmum {
            nomor: input.nomor.clone(),
            tanggal: input.tanggal,
            keterangan: input.keterangan.clone(),
            total_debit: desimal(total_debit.round_2()),
            total_kredit: desimal(total_kredit.round_2()),
            seimbang: true,
            diposting: false,
        })
        .await?;
        simpan_details(jurnal.id, &input.details).await?;
        Ok(())
    })
    .await?;

    Ok(())
}

/// Periksa aturan baris jurnal: tiap baris berisi debit atau kredit saja, tanpa nominal
/// negatif, dan total debit sama dengan total kredit (toleransi dua desimal).
fn periksa_details(details: &[ItemJurnal]) -> laravel::Result<(f64, f64)> {
    if details.is_empty() {
        return Err(Galat::baru(
            JenisGalat::TidakValid,
            "Setiap baris jurnal harus berisi debit atau kredit.",
        )
        .ke_galat());
    }
    let mut total_debit = 0.0;
    let mut total_kredit = 0.0;
    for item in details {
        let debit = item.debit.unwrap_or(0.0);
        let kredit = item.kredit.unwrap_or(0.0);
        if (debit <= f64::EPSILON && kredit <= f64::EPSILON) || (debit > f64::EPSILON && kredit > f64::EPSILON) {
            return Err(Galat::baru(
                JenisGalat::TidakValid,
                "Setiap baris jurnal harus berisi debit atau kredit.",
            )
            .ke_galat());
        }
        if debit < 0.0 || kredit < 0.0 {
            return Err(Galat::baru(JenisGalat::TidakValid, "Nominal debit/kredit tidak boleh negatif.").ke_galat());
        }
        total_debit += debit;
        total_kredit += kredit;
    }
    if (total_debit - total_kredit).abs() >= 0.005 {
        return Err(Galat::baru(JenisGalat::TidakValid, "Jurnal tidak seimbang.").ke_galat());
    }

    Ok((total_debit, total_kredit))
}

/// Simpan baris jurnal milik satu jurnal induk.
async fn simpan_details(jurnal_id: i64, details: &[ItemJurnal]) -> laravel::Result<()> {
    for item in details {
        create!(JurnalUmumDetail {
            jurnal_id,
            coa_id: item.coa_id,
            debit: desimal(item.debit.unwrap_or(0.0)),
            kredit: desimal(item.kredit.unwrap_or(0.0)),
        })
        .await?;
    }

    Ok(())
}

/// Konversi nominal hitung (f64) ke desimal kolom; tak hingga/NaN menjadi nol.
fn desimal(nilai: f64) -> Decimal {
    Decimal::try_from(nilai).unwrap_or_default()
}

/// Pembulatan dua desimal.
trait DuaDesimal {
    fn round_2(self) -> f64;
}

impl DuaDesimal for f64 {
    fn round_2(self) -> f64 {
        (self * 100.0).round() / 100.0
    }
}

/// Konversi galat aturan menjadi galat validasi (lama: `back()->withErrors`).
trait KeGalat {
    fn ke_galat(self) -> laravel::Error;
}

impl KeGalat for Galat {
    fn ke_galat(self) -> laravel::Error {
        laravel::Error::msg(self.pesan)
    }
}
