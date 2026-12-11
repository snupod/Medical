//! Jadwal praktik dokter: satu baris per hari, disimpan sekali per permintaan (lama: baris demi
//! baris tanpa transaksi, sehingga galat membiarkan baris sebelumnya tersimpan).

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

/// Masukan simpan jadwal: dokter dan baris per hari (form lama selalu mengirim tujuh baris).
#[laravel::input]
#[validate(anyone)]
pub struct Masukan {
    #[validate(required, exists(Dokter::id))]
    pub dokter_id: i64,
    #[validate(max_items(7))]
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

/// Simpan seluruh baris jadwal dokter dalam satu transaksi; satu baris per (`dokter_id`, `hari`).
/// Jam selesai yang tidak lebih maju dari jam mulai ditolak dengan pesan untuk pengguna (batal
/// semuanya), seperti pesan lama.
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

    let dokter_id = input.dokter_id;
    db::transaction(async move |_| {
        for baris in &siap {
            simpan_baris(dokter_id, baris).await?;
        }
        Ok(())
    })
    .await?;

    Ok(Ok(()))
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

/// Simpan atau perbarui satu baris jadwal.
async fn simpan_baris(dokter_id: i64, baris: &BarisSiap) -> laravel::Result<()> {
    let sudah = db::table("dokter_jadwals")
        .filter(db::col("dokter_id").eq(dokter_id))
        .filter(db::col("hari").eq(&baris.hari))
        .exists()
        .await?;

    if sudah {
        db::table("dokter_jadwals")
            .filter(db::col("dokter_id").eq(dokter_id))
            .filter(db::col("hari").eq(&baris.hari))
            .update(jam_kuota_aktif(baris))
            .await?;
    } else {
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
}

fn jam_kuota_aktif(baris: &BarisSiap) -> laravel::db::Values {
    values! {
        "jam_mulai": baris.jam_mulai,
        "jam_selesai": baris.jam_selesai,
        "kuota": baris.kuota as i64,
        "aktif": baris.aktif,
    }
}

/// Waktu dari teks `H:i` atau `H:i:s`; teks yang tidak terbaca atau kosong menjadi kosong.
fn jam(nilai: Option<&str>) -> Option<Time> {
    super::domain::jam_teks(nilai)
}
