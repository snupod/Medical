//! Aksi berkas klaim JKN bulanan: himpun, tandai dikirim, tandai diterima
//! (perilaku `LayananBerkasKlaim` aplikasi lama).

use laravel::model::{create, update};
use laravel::pagination::Paginator;
use serde::Serialize;

use crate::adaptor::waktu::sekarang;
use crate::kernel::galat::{Galat, JenisGalat};

use super::models::BerkasKlaim;

/// Status berkas yang dipakai aplikasi lama.
pub const STATUS_TERBUKA: &str = "terbuka";
pub const STATUS_DIKIRIM: &str = "dikirim";
pub const STATUS_DITERIMA: &str = "diterima";

/// Baris berkas klaim pada prop halaman.
#[derive(Serialize)]
pub struct BarisBerkas {
    pub id: i64,
    pub tahun: u16,
    pub bulan: u8,
    pub jenis_pelayanan: u8,
    pub status: String,
    pub jumlah_sep: u32,
    pub dikirim_pada: Option<String>,
}

/// Masukan penghimpunan berkas.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanHimpun {
    #[validate(required, min_value(2000), max_value(2100))]
    pub tahun: u16,
    #[validate(required, min_value(1), max_value(12))]
    pub bulan: u8,
    #[validate(required, min_value(1), max_value(2))]
    pub jenis_pelayanan: u8,
}

/// Halaman daftar berkas klaim terbaru.
pub async fn halaman() -> laravel::Result<Paginator<BarisBerkas>> {
    let daftar = BerkasKlaim::query()
        .order_by(BerkasKlaim::id.desc())
        .paginate(25)
        .await?;

    Ok(daftar.map(|b| BarisBerkas {
        id: b.id,
        tahun: b.tahun,
        bulan: b.bulan,
        jenis_pelayanan: b.jenis_pelayanan,
        status: b.status.clone(),
        jumlah_sep: b.jumlah_sep,
        dikirim_pada: b.dikirim_pada.map(|t| t.to_string()),
    }))
}

/// Himpun berkas untuk periode; idempoten per tahun + bulan + jenis. Hanya klaim berstatus
/// 3 (Klaim) yang dihimpun, seperti pencairan SIMGOS.
pub async fn himpun(input: MasukanHimpun) -> Result<BerkasKlaim, Galat> {
    let jumlah = jumlah_klaim_siap(input.tahun, input.bulan, input.jenis_pelayanan).await?;

    if let Some(mut lama) = BerkasKlaim::query()
        .filter(BerkasKlaim::tahun.eq(input.tahun))
        .filter(BerkasKlaim::bulan.eq(input.bulan))
        .filter(BerkasKlaim::jenis_pelayanan.eq(input.jenis_pelayanan))
        .first()
        .await
        .map_err(galat_sistem)?
    {
        lama.update()
            .jumlah_sep(jumlah)
            .status(STATUS_TERBUKA.to_owned())
            .await
            .map_err(galat_sistem)?;
        return Ok(lama);
    }

    create!(BerkasKlaim {
        tahun: input.tahun,
        bulan: input.bulan,
        jenis_pelayanan: input.jenis_pelayanan,
        status: STATUS_TERBUKA.to_owned(),
        jumlah_sep: jumlah,
        dikirim_oleh: None,
        dikirim_pada: None,
    })
    .await
    .map_err(galat_sistem)
}

/// Tandai berkas sudah dikirim ke BPJS; berkas kosong atau yang pernah dikirim ditolak.
pub async fn tandai_dikirim(oleh: Option<i64>, mut berkas: BerkasKlaim) -> Result<BerkasKlaim, Galat> {
    if berkas.jumlah_sep == 0 {
        return Err(galat_aturan("Berkas tanpa klaim tidak boleh dikirim."));
    }
    if berkas.status == STATUS_DIKIRIM || berkas.status == STATUS_DITERIMA {
        return Err(galat_aturan("Berkas sudah pernah dikirim."));
    }

    update!(berkas {
        status: STATUS_DIKIRIM.to_owned(),
        dikirim_oleh: oleh,
        dikirim_pada: Some(sekarang()),
    })
    .await
    .map_err(galat_sistem)?;

    Ok(berkas)
}

/// Tandai berkas diterima dari sisi BPJS; hanya berkas dikirim yang dapat diterima.
pub async fn tandai_diterima(mut berkas: BerkasKlaim) -> Result<BerkasKlaim, Galat> {
    if berkas.status != STATUS_DIKIRIM {
        return Err(galat_aturan("Hanya berkas berstatus dikirim yang dapat diterima."));
    }

    update!(berkas {
        status: STATUS_DITERIMA.to_owned(),
    })
    .await
    .map_err(galat_sistem)?;

    Ok(berkas)
}

/// Berkas dari id-nya.
pub async fn baca(berkas_id: i64) -> Result<BerkasKlaim, Galat> {
    BerkasKlaim::query()
        .filter(BerkasKlaim::id.eq(berkas_id))
        .first()
        .await
        .map_err(galat_sistem)?
        .ok_or_else(|| galat_aturan("Berkas klaim tidak ditemukan."))
}

/// Jumlah klaim siap pada periode: tanggal SEP berawalan periode, jenis sama, status 3.
async fn jumlah_klaim_siap(tahun: u16, bulan: u8, jenis: u8) -> Result<u32, Galat> {
    let pola = format!("{tahun}-{bulan:02}%");
    let jumlah: i64 = laravel::db::query!(
        "SELECT CAST(COUNT(*) AS SIGNED) FROM bpjs_klaims WHERE tgl_sep LIKE {pola} AND jenis_pelayanan = {jenis} AND status = 3"
    )
    .scalar::<i64>()
    .await
    .map_err(galat_sistem)?
    .unwrap_or(0);

    Ok(jumlah as u32)
}

/// Tanggal hari ini menurut zona aplikasi.
fn galat_aturan(pesan: &str) -> Galat {
    Galat::baru(JenisGalat::AturanBisnis, pesan.to_owned())
}

fn galat_sistem(galat: laravel::Error) -> Galat {
    Galat::baru(JenisGalat::Sistem, galat.to_string())
}
