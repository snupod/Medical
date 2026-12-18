//! Lisensi tenaga medis (STR, SIP, SP, SIK): daftar, peringatan yang berakhir sebulan, dan
//! pencatatan. Dokter tanpa STR aktif tidak sah melayani (ditegakkan modul pelayanan nanti).

use jiff::civil::Date;
use laravel::db;
use laravel::model::create;
use laravel::pagination::Paginator;
use laravel::validation::invalid;
use serde::Serialize;

use super::models::Dokter as DokterPemilik;

use super::domain::str_aktif;
use super::models::Lisensi;

/// Baris lisensi pada prop halaman.
#[derive(Serialize)]
pub struct BarisLisensi {
    pub id: i64,
    pub jenis: String,
    pub nomor: String,
    pub penerbit: Option<String>,
    pub mulai: Option<String>,
    pub berakhir: Option<String>,
    pub catatan: Option<String>,
    /// Nama dokter pemegangnya.
    pub dokter: Option<String>,
    /// Kode dokter pemegangnya (dipakai pencarian).
    pub dokter_kode: Option<String>,
}

/// Satu lisensi pada daftar peringatan (`berakhirDalam`).
#[derive(Serialize)]
pub struct Peringatan {
    pub id: i64,
    pub jenis: String,
    pub nomor: String,
    pub dokter: Option<String>,
    pub berakhir: Option<String>,
    /// Aktif menurut tanggal hari ini.
    pub aktif: bool,
}

/// Isi halaman lisensi: daftar terpaginasi, peringatan, dan pilihan dokter.
#[derive(Serialize)]
#[allow(non_snake_case)]
pub struct Halaman {
    pub lisensis: Paginator<BarisLisensi>,
    pub berakhirDalam: Vec<Peringatan>,
    pub dokters: Vec<DokterPemilikLisensi>,
}

/// Dokter pada dropdown lisensi (100 pertama seperti lama).
#[derive(Serialize)]
pub struct DokterPemilikLisensi {
    pub id: i64,
    pub nama: String,
    pub kode: Option<String>,
}

/// Saringan halaman lisensi: `?dokter_id=`.
#[laravel::query]
pub struct Saringan {
    #[validate(min_value(1))]
    pub dokter_id: Option<i64>,
}

/// Halaman lisensi: daftar urut masa berakhir, peringatan yang berakhir dalam sebulan ke depan,
/// dan pilihan dokter. Lima kueri berapa pun isinya.
pub async fn halaman(saringan: &Saringan, hari_ini: Date) -> laravel::Result<Halaman> {
    let mut daftar = Lisensi::query().order_by(Lisensi::berakhir).order_by(Lisensi::id);
    if let Some(dokter_id) = saringan.dokter_id {
        daftar = daftar.filter(Lisensi::dokter_id.eq(dokter_id));
    }
    let lisensis = daftar.paginate(25).await?;
    let id_kumpulan: Vec<i64> = lisensis.items().iter().map(|l| l.dokter_id).collect();
    let dokter = dokter_id(&id_kumpulan).await?;
    let isi = lisensis.map(|l| {
        let pemilik = dokter.get(&l.dokter_id);
        BarisLisensi {
            id: l.id,
            jenis: l.jenis,
            nomor: l.nomor,
            penerbit: l.penerbit,
            mulai: l.mulai.map(|d| d.to_string()),
            berakhir: l.berakhir.map(|d| d.to_string()),
            catatan: l.catatan,
            dokter: pemilik.map(|d| d.nama.clone()),
            dokter_kode: pemilik.and_then(|d| d.kode.clone()),
        }
    });

    #[allow(non_snake_case)]
    let berakhirDalam = peringatan(hari_ini).await?;
    let dokters: Vec<DokterPemilikLisensi> = DokterPemilik::query()
        .order_by(DokterPemilik::nama)
        .limit(100)
        .get()
        .await?
        .into_iter()
        .map(|d| DokterPemilikLisensi {
            id: d.id,
            nama: d.nama,
            kode: d.kode,
        })
        .collect();

    Ok(Halaman {
        lisensis: isi,
        berakhirDalam,
        dokters,
    })
}

/// Seluruh lisensi yang berakhir dari hari ini sampai sebulan ke depan, urut masa berakhir.
/// Dua kueri (lisensi dan nama dokternya).
async fn peringatan(hari_ini: Date) -> laravel::Result<Vec<Peringatan>> {
    let batas = hari_ini + jiff::Span::new().months(1).days(1);
    let lisensi: Vec<Lisensi> = Lisensi::query()
        .filter(Lisensi::berakhir.is_not_null())
        .filter(Lisensi::berakhir.ge(hari_ini))
        .filter(Lisensi::berakhir.le(batas))
        .order_by(Lisensi::berakhir)
        .get()
        .await?;
    let id_kumpulan: Vec<i64> = lisensi.iter().map(|l| l.dokter_id).collect();
    let dokter = dokter_id(&id_kumpulan).await?;

    Ok(lisensi
        .into_iter()
        .map(|l| {
            let pemilik = dokter.get(&l.dokter_id);
            Peringatan {
                id: l.id,
                jenis: l.jenis,
                nomor: l.nomor,
                dokter: pemilik.map(|d| d.nama.clone()),
                berakhir: l.berakhir.map(|d| d.to_string()),
                aktif: str_aktif(l.mulai, l.berakhir, hari_ini),
            }
        })
        .collect())
}

/// Masukan pencatatan lisensi.
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required, exists(DokterPemilik::id))]
    pub dokter_id: i64,
    #[validate(required, one_of(["str", "sip", "sp", "sik"]))]
    pub jenis: String,
    #[validate(required, max_length(100))]
    pub nomor: String,
    #[validate(max_length(100))]
    pub penerbit: Option<String>,
    pub mulai: Option<jiff::civil::Date>,
    pub berakhir: Option<jiff::civil::Date>,
    #[validate(max_length(500))]
    pub catatan: Option<String>,
}

/// Catat lisensi baru; pasangan dokter-jenis-nomor yang sama ditolak pada fieldnya (lama: 500).
pub async fn simpan(input: Masukan) -> laravel::Result<()> {
    let hasil = create!(Lisensi {
        dokter_id: input.dokter_id,
        jenis: input.jenis,
        nomor: input.nomor.clone(),
        penerbit: input.penerbit,
        mulai: input.mulai,
        berakhir: input.berakhir,
        catatan: input.catatan,
    })
    .await;

    match hasil {
        Ok(_) => Ok(()),
        Err(galat) if db::is_unique_violation(&galat) => {
            invalid!(nomor => "Lisensi dengan nomor ini sudah tercatat untuk dokter ini.")
        }
        Err(galat) => Err(galat),
    }
}

/// Peta id dokter → {id, nama, kode}; satu kueri per halaman.
async fn dokter_id(ids: &[i64]) -> laravel::Result<std::collections::BTreeMap<i64, DokterPemilikLisensi>> {
    if ids.is_empty() {
        return Ok(std::collections::BTreeMap::new());
    }
    Ok(DokterPemilik::query()
        .filter(DokterPemilik::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|d| {
            (
                d.id,
                DokterPemilikLisensi {
                    id: d.id,
                    nama: d.nama,
                    kode: d.kode,
                },
            )
        })
        .collect())
}
