//! Anjungan mandiri (kiosk): daftar aksi, check-in, panggilan, batal, dan selesai, plus
//! pengaturan layarnya. Pesan dan kode panggilnya mengikuti layanan aksi aplikasi lama.

use jiff::civil::Date;
use laravel::model::create;
use serde_json::{Value, json};

use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::master::Poli;
use crate::modules::pasien::Pasien;

use super::models::{AnjunganAksi, AnjunganSettingan};

/// Prefix kode panggil menurut jenis aksi.
fn prefix_jenis(jenis: &str) -> &'static str {
    match jenis {
        "poli" => "POLI",
        "apotek" => "BOT",
        "lab" => "LAB",
        _ => "LOK",
    }
}

/// Halaman papan kendali anjungan: aksi hari ini dan pilihan poli.
pub async fn halaman() -> laravel::Result<Value> {
    let hari = crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang()).expect("zona Jakarta");
    let ids: Vec<i64> = laravel::db::query!("SELECT id FROM anjungan_aksis WHERE tanggal = {hari}")
        .select_as()
        .await?;
    let daftar = AnjunganAksi::query()
        .with(AnjunganAksi::poli)
        .filter(AnjunganAksi::id.is_in(&ids))
        .order_by(AnjunganAksi::id.desc())
        .get()
        .await?;
    let baris = daftar
        .iter()
        .map(|a| {
            let poli = a.poli.try_loaded().and_then(Option::as_ref);
            json!({
                "id": a.id,
                "kode_panggil": a.kode_panggil,
                "no_rm": a.no_rm,
                "nama_pasien": a.nama_pasien,
                "jenis": a.jenis,
                "status": a.status,
                "antrian": a.antrian,
                "tanggal": a.tanggal,
                "waktu_dipanggil": a.waktu_dipanggil.map(|t| t.to_string()),
                "poli": poli.map(|p| json!({ "id": p.id, "nama": p.nama, "kode": p.kode })),
            })
        })
        .collect::<Vec<Value>>();

    let daftar_poli: Vec<Value> = Poli::query()
        .order_by(Poli::nama)
        .order_by(Poli::id)
        .get()
        .await?
        .iter()
        .map(|p| json!({ "id": p.id, "nama": p.nama, "kode": p.kode }))
        .collect();

    Ok(json!({
        "daftar": baris,
        "polis": daftar_poli,
    }))
}

/// Aksi anjungan bernomor id.
pub async fn ambil(aksi_id: i64) -> laravel::Result<AnjunganAksi> {
    AnjunganAksi::find_or_fail(aksi_id).await
}

/// Daftarkan panggilan baru; kode panggilnya `{PREFIX}-{NN}` dari banyaknya aksi hari ini.
pub async fn daftar(
    jenis: String,
    no_rm: Option<String>,
    nama_pasien: Option<String>,
    poli_id: Option<i64>,
) -> laravel::Result<AnjunganAksi> {
    let hari = crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang()).expect("zona Jakarta");
    let kode = kode_baru(&jenis, hari).await?;

    create!(AnjunganAksi {
        kode_panggil: kode,
        no_rm,
        nama_pasien,
        poli_id,
        jenis: jenis.clone(),
        status: "menunggu".to_owned(),
        antrian: None,
        tanggal: hari,
        waktu_dipanggil: None,
    })
    .await
}

/// Check-in mandiri dengan nomor RM: pasien wajib terdaftar, nama diambil dari datanya.
pub async fn checkin(no_rm: String, jenis: String, poli_id: Option<i64>) -> Result<AnjunganAksi, Galat> {
    let Some(pasien) = Pasien::query()
        .filter(Pasien::no_rm.eq(no_rm.clone()))
        .first()
        .await
        .map_err(|galat| Galat::baru(JenisGalat::Sistem, galat.to_string()))?
    else {
        return Err(Galat::baru(JenisGalat::AturanBisnis, "Nomor RM tidak terdaftar."));
    };

    daftar(jenis, Some(pasien.no_rm), Some(pasien.nama), poli_id)
        .await
        .map_err(|galat| Galat::baru(JenisGalat::Sistem, galat.to_string()))
}

/// Panggil aksi: statusnya dipanggil dengan waktunya, nomor antrian mengikuti kode panggilnya.
pub async fn panggil(aksi_id: i64) -> laravel::Result<AnjunganAksi> {
    let mut aksi = AnjunganAksi::find_or_fail(aksi_id).await?;
    aksi.update()
        .status("dipanggil".to_owned())
        .waktu_dipanggil(Some(laravel::now().timestamp()))
        .await?;
    if aksi.antrian.is_none() {
        let kode = aksi.kode_panggil.clone();
        aksi.update().antrian(Some(kode)).await?;
    }

    Ok(aksi)
}

/// Batalkan aksi; hanya saat masih menunggu atau dipanggil.
pub async fn batalkan(aksi_id: i64) -> Result<AnjunganAksi, Galat> {
    let mut aksi = AnjunganAksi::find_or_fail(aksi_id)
        .await
        .map_err(crate::adaptor::galat::dari_galat_framework)?;
    match aksi.status.as_str() {
        "selesai" => return Err(Galat::baru(JenisGalat::AturanBisnis, "Sudah dilayani")),
        "menunggu" | "dipanggil" => {}
        _ => return Err(Galat::baru(JenisGalat::AturanBisnis, "Aksi sudah dibatalkan")),
    }

    aksi.update()
        .status("batal".to_owned())
        .await
        .map_err(crate::adaptor::galat::dari_galat_framework)?;

    Ok(aksi)
}

/// Tandai aksi selesai dilayani; hanya dari status menunggu atau dipanggil.
pub async fn selesaikan(aksi_id: i64) -> Result<AnjunganAksi, Galat> {
    let mut aksi = AnjunganAksi::find_or_fail(aksi_id)
        .await
        .map_err(crate::adaptor::galat::dari_galat_framework)?;
    if !matches!(aksi.status.as_str(), "menunggu" | "dipanggil") {
        return Err(Galat::baru(JenisGalat::AturanBisnis, "Aksi belum dipanggil."));
    }

    aksi.update()
        .status("selesai".to_owned())
        .await
        .map_err(crate::adaptor::galat::dari_galat_framework)?;

    Ok(aksi)
}

/// Panggil antrean menunggu tertua hari ini, opsional disaring jenis dan poli.
pub async fn panggil_berikutnya(jenis: Option<String>, poli_id: Option<i64>) -> Result<AnjunganAksi, Galat> {
    let hari = crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang()).expect("zona Jakarta");
    let ids: Vec<i64> = laravel::db::query!("SELECT id FROM anjungan_aksis WHERE tanggal = {hari}")
        .select_as()
        .await
        .map_err(crate::adaptor::galat::dari_galat_framework)?;
    let mut kueri = AnjunganAksi::query()
        .filter(AnjunganAksi::id.is_in(&ids))
        .filter(AnjunganAksi::status.eq("menunggu".to_owned()))
        .order_by(AnjunganAksi::id);
    if let Some(jenis) = jenis.as_deref() {
        kueri = kueri.filter(AnjunganAksi::jenis.eq(jenis.to_owned()));
    }
    if let Some(poli_id) = poli_id {
        kueri = kueri.filter(AnjunganAksi::poli_id.eq(poli_id));
    }

    let Some(berikutnya) = kueri
        .first()
        .await
        .map_err(crate::adaptor::galat::dari_galat_framework)?
    else {
        return Err(Galat::baru(JenisGalat::AturanBisnis, "Tidak ada antrean menunggu."));
    };

    panggil(berikutnya.id)
        .await
        .map_err(crate::adaptor::galat::dari_galat_framework)
}

/// Posisi antrean (1 = giliran berikutnya) di antara yang menunggu hari ini pada jenis dan poli
/// yang sama; nol bila sudah tidak menunggu.
pub async fn posisi(aksi: &AnjunganAksi) -> laravel::Result<i64> {
    if aksi.status != "menunggu" {
        return Ok(0);
    }

    let hari = crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang()).expect("zona Jakarta");
    let jenis = aksi.jenis.clone();
    let poli = aksi.poli_id;
    let id = aksi.id;
    let jumlah: Option<i64> = laravel::db::query!(
        "SELECT COUNT(*) FROM anjungan_aksis
         WHERE tanggal = {hari}
           AND status = 'menunggu'
           AND jenis = {jenis}
           AND poli_id <=> {poli}
           AND id <= {id}"
    )
    .scalar()
    .await?;

    Ok(jumlah.unwrap_or(0))
}

/// Simpan pengaturan layar kiosk berpasangan kunci-nilai, idempoten.
pub async fn simpan_settingan(kunci: String, nilai: Option<String>) -> laravel::Result<()> {
    let ada: Option<i64> = laravel::db::query!("SELECT id FROM anjungan_settingan_kv WHERE kunci = {kunci}")
        .scalar()
        .await?;

    match ada {
        Some(id) => {
            laravel::db::query!("UPDATE anjungan_settingan_kv SET nilai = {nilai} WHERE id = {id}")
                .update()
                .await?;
        }
        None => {
            create!(AnjunganSettingan {
                kunci: kunci.clone(),
                nilai,
            })
            .await?;
        }
    }

    Ok(())
}

/// Kode panggil unik untuk hari itu: `{PREFIX}-{NN}`, dengan fallback unik bila bentrok.
async fn kode_baru(jenis: &str, hari: Date) -> laravel::Result<String> {
    let prefix = prefix_jenis(jenis);
    let jumlah: Option<i64> =
        laravel::db::query!("SELECT COUNT(*) FROM anjungan_aksis WHERE jenis = {jenis} AND tanggal = {hari}")
            .scalar()
            .await?;
    let kandidat = format!("{prefix}-{:0>2}", jumlah.unwrap_or(0) + 1);

    let bentrok: Option<i64> = laravel::db::query!("SELECT id FROM anjungan_aksis WHERE kode_panggil = {kandidat}")
        .scalar()
        .await?;

    if bentrok.is_some() {
        // Bentrok dengan data lama: kode berpanjangan yang hampir pasti unik.
        let jejak = laravel::now().timestamp();
        return Ok(format!("{prefix}-{kandidat}-{jejak:0>40}"));
    }

    Ok(kandidat)
}
