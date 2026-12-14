//! Jadwal praktik dokter: beberapa rentang jam per hari, disimpan sekali per permintaan
//! (lama: baris demi baris tanpa transaksi, sehingga galat membiarkan baris sebelumnya
//! tersimpan). Rentang aktif pada hari yang sama tidak boleh tumpang tindih.

use jiff::civil::Time;
use laravel::db;
use laravel::db::values;

use super::models::Dokter;

/// Satu baris jadwal pada form; nama hari bebas seperti lama, jam yang tak terbaca menjadi kosong
/// (lama: `strtotime` gagal → `null`).
#[laravel::input]
#[validate(anyone)]
pub struct Baris {
    #[validate(required, max_length(20))]
    pub hari: String,
    #[validate(max_length(8))]
    pub jam_mulai: Option<String>,
    #[validate(max_length(8))]
    pub jam_selesai: Option<String>,
    #[validate(min_value(0), max_value(999_999))]
    pub kuota: Option<u32>,
    pub aktif: Option<bool>,
}

/// Masukan simpan jadwal: dokter dan seluruh rentang jadwalnya (beberapa rentang per hari).
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required, exists(Dokter::id))]
    pub dokter_id: i64,
    #[validate(max_items(70))]
    pub items: Vec<Baris>,
}

/// Jadwal siap disimpan: jam yang sudah diterjemahkan.
struct BarisSiap {
    hari: String,
    jam_mulai: Option<Time>,
    jam_selesai: Option<Time>,
    kuota: u32,
    aktif: bool,
}

/// Simpan seluruh jadwal dokter dalam satu transaksi: baris lama diganti seluruhnya.
/// Jam selesai yang tidak lebih maju dari jam mulai, dan rentang aktif yang tumpang tindih
/// pada hari yang sama, ditolak dengan pesan untuk pengguna (batal semuanya).
pub async fn simpan(input: Masukan) -> laravel::Result<std::result::Result<(), String>> {
    let mut siap = Vec::new();
    for item in input.items {
        let jam_mulai = jam(item.jam_mulai.as_deref());
        let jam_selesai = jam(item.jam_selesai.as_deref());
        if let (Some(mulai), Some(selesai)) = (jam_mulai, jam_selesai)
            && selesai <= mulai
        {
            return Ok(Err("Jam selesai harus lebih besar dari jam mulai.".to_owned()));
        }
        siap.push(BarisSiap {
            hari: item.hari,
            jam_mulai,
            jam_selesai,
            kuota: item.kuota.unwrap_or(0),
            aktif: item.aktif.unwrap_or(false),
        });
    }

    if let Some(pesan) = bentrok(&siap) {
        return Ok(Err(pesan));
    }

    let dokter_id = input.dokter_id;
    db::transaction(async move |_| {
        db::table("dokter_jadwals")
            .filter(db::col("dokter_id").eq(dokter_id))
            .delete()
            .await?;
        for baris in &siap {
            db::table("dokter_jadwals")
                .insert(values! {
                    "dokter_id": dokter_id,
                    "hari": baris.hari.clone(),
                    "jam_mulai": baris.jam_mulai,
                    "jam_selesai": baris.jam_selesai,
                    "kuota": baris.kuota as i64,
                    "aktif": baris.aktif,
                })
                .await?;
        }
        Ok(())
    })
    .await?;

    Ok(Ok(()))
}

/// Pesan bentrok bila ada dua rentang aktif pada hari yang sama yang tumpang tindih.
fn bentrok(siap: &[BarisSiap]) -> Option<String> {
    let mut per_hari: std::collections::BTreeMap<&str, Vec<(Time, Time)>> = Default::default();
    for baris in siap.iter().filter(|b| b.aktif) {
        if let (Some(mulai), Some(selesai)) = (baris.jam_mulai, baris.jam_selesai) {
            per_hari.entry(&baris.hari).or_default().push((mulai, selesai));
        }
    }

    for (hari, mut rentang) in per_hari {
        rentang.sort();
        for pasangan in rentang.windows(2) {
            if pasangan[1].0 < pasangan[0].1 {
                let (mulai, selesai) = pasangan[1];
                let teks = |t: Time| t.to_string()[..5].to_owned();
                return Some(format!(
                    "Jadwal bentrok pada hari {hari}: {mulai}–{selesai} tumpang tindih dengan jadwal lain.",
                    mulai = teks(mulai),
                    selesai = teks(selesai),
                ));
            }
        }
    }

    None
}

/// Masukan penghapusan jadwal pada satu hari.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanHapus {
    #[validate(required, exists(Dokter::id))]
    pub dokter_id: i64,
    #[validate(required, max_length(20))]
    pub hari: String,
}

/// Hapus jadwal dokter pada satu hari.
pub async fn hapus(dokter_id: i64, hari: &str) -> laravel::Result<()> {
    db::table("dokter_jadwals")
        .filter(db::col("dokter_id").eq(dokter_id))
        .filter(db::col("hari").eq(hari))
        .delete()
        .await?;

    Ok(())
}

/// Waktu dari teks `H:i` atau `H:i:s`; teks yang tidak terbaca atau kosong menjadi kosong.
fn jam(nilai: Option<&str>) -> Option<Time> {
    super::domain::jam_teks(nilai)
}
