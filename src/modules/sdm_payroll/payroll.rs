//! Payroll: halaman (daftar gaji, periode, jabatan, pegawai, absensi hari ini, cuti), pegajian
//! gaji idempoten, kehadiran, cuti, rekonsiliasi PPh 21, dan penutupan periode.

use jiff::civil::{Date, Time};
use laravel::db;
use laravel::model::create;
use laravel::pagination::Paginator;
use laravel::validation::invalid;
use serde::Serialize;

use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::akses::User;

use super::domain::{self, HasilProgresif, HasilTahunan, HasilTer};
use super::models::{Absensi, Cuti, JabatanSdm, PegajianGaji, Periode};

/// Baris gaji pada prop halaman (`daftar.data[]`).
#[derive(Serialize)]
pub struct BarisGaji {
    pub id: i64,
    pub nomor: String,
    pub user: Option<BarisPengguna>,
    pub periode: Option<BarisPeriode>,
    pub jabatan: Option<BarisJabatan>,
    pub jumlah: f64,
    pub tunjangan: f64,
    pub potongan: f64,
    pub pph21: f64,
    pub jumlah_bersih: f64,
}

/// Pegawai pada prop halaman (`pegawais[]`, `user`, `cutis[].user`).
#[derive(Clone, Serialize)]
pub struct BarisPengguna {
    pub id: i64,
    pub name: String,
}

/// Periode pada prop halaman (`periodes[]`, `periode`).
#[derive(Clone, Serialize)]
pub struct BarisPeriode {
    pub id: i64,
    pub periode: String,
}

/// Jabatan pada prop halaman (`jabatans[]`, `jabatan`).
#[derive(Clone, Serialize)]
pub struct BarisJabatan {
    pub id: i64,
    pub nama: String,
}

/// Absensi pengguna hari ini pada prop halaman (`absensiHariIni`).
#[derive(Serialize)]
pub struct AbsensiHariIni {
    pub id: i64,
    pub jam_masuk: Option<String>,
    pub jam_keluar: Option<String>,
    pub status: String,
}

/// Isi halaman payroll.
#[derive(Serialize)]
#[allow(non_snake_case)]
pub struct Halaman {
    pub daftar: Paginator<BarisGaji>,
    pub periodes: Vec<BarisPeriode>,
    pub jabatans: Vec<BarisJabatan>,
    pub pegawais: Vec<BarisPengguna>,
    pub absensiHariIni: Option<AbsensiHariIni>,
    pub cutis: Vec<BarisCuti>,
}

/// Pengajuan cuti pada prop halaman (`cutis[]`).
#[derive(Serialize)]
pub struct BarisCuti {
    pub id: i64,
    pub user: Option<BarisPengguna>,
    pub mulai: String,
    pub selesai: String,
    pub jenis: String,
    pub status: String,
}

/// Halaman payroll: enam kueri berapa pun isinya.
pub async fn halaman(pengguna_id_saat_ini: i64, hari_ini: Date) -> laravel::Result<Halaman> {
    let daftar = PegajianGaji::query()
        .order_by(PegajianGaji::id.desc())
        .paginate(25)
        .await?;
    let (pengguna, periode, jabatan) = relasi_gaji(daftar.items()).await?;
    let isi = daftar.map(|g| {
        let jumlah_bersih = g.jumlah_bersih();
        BarisGaji {
            id: g.id,
            nomor: g.nomor,
            user: pengguna.get(&g.user_id).cloned(),
            periode: periode.get(&g.periode_id).cloned(),
            jabatan: g.jabatan_id.and_then(|id| jabatan.get(&id)).cloned(),
            jumlah: g.jumlah,
            tunjangan: g.tunjangan,
            potongan: g.potongan,
            pph21: g.pph21,
            jumlah_bersih,
        }
    });

    let (periodes, jabatans, pegawais) = pilihan_payroll().await?;
    #[allow(non_snake_case)]
    let absensiHariIni = absensi_hari_ini(pengguna_id_saat_ini, hari_ini).await?;
    let cutis = cutis().await?;

    Ok(Halaman {
        daftar: isi,
        periodes,
        jabatans,
        pegawais,
        absensiHariIni,
        cutis,
    })
}

/// Dropdown halaman payroll: periode (urut menurun), jabatan, dan seluruh pengguna.
/// Tiga kueri, berapa pun isinya.
async fn pilihan_payroll() -> laravel::Result<(Vec<BarisPeriode>, Vec<BarisJabatan>, Vec<BarisPengguna>)> {
    let periodes: Vec<BarisPeriode> = Periode::query()
        .order_by(Periode::periode.desc())
        .get()
        .await?
        .into_iter()
        .map(|p| BarisPeriode {
            id: p.id,
            periode: p.periode.to_string(),
        })
        .collect();
    let jabatans: Vec<BarisJabatan> = JabatanSdm::query()
        .order_by(JabatanSdm::nama)
        .get()
        .await?
        .into_iter()
        .map(|j| BarisJabatan { id: j.id, nama: j.nama })
        .collect();
    let pegawais: Vec<BarisPengguna> = User::query()
        .order_by(User::name)
        .get()
        .await?
        .into_iter()
        .map(|u| BarisPengguna { id: u.id, name: u.name })
        .collect();

    Ok((periodes, jabatans, pegawais))
}

/// Peta relasi baris gaji: pengguna, periode, jabatan (tiga kueri).
async fn relasi_gaji(
    baris: &[PegajianGaji],
) -> laravel::Result<(
    std::collections::BTreeMap<i64, BarisPengguna>,
    std::collections::BTreeMap<i64, BarisPeriode>,
    std::collections::BTreeMap<i64, BarisJabatan>,
)> {
    let mut id_pengguna = Vec::new();
    let mut id_periode = Vec::new();
    let mut id_jabatan = Vec::new();
    for g in baris {
        id_pengguna.push(g.user_id);
        id_periode.push(g.periode_id);
        id_jabatan.extend(g.jabatan_id);
    }

    Ok((
        peta_pengguna(&id_pengguna).await?,
        peta_periode(&id_periode).await?,
        peta_jabatan(&id_jabatan).await?,
    ))
}

/// Peta id pengguna → {id, name}; kosong bila tidak ada yang dirujuk (satu kueri).
async fn peta_pengguna(ids: &[i64]) -> laravel::Result<std::collections::BTreeMap<i64, BarisPengguna>> {
    if ids.is_empty() {
        return Ok(std::collections::BTreeMap::new());
    }
    Ok(User::query()
        .filter(User::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|u| (u.id, BarisPengguna { id: u.id, name: u.name }))
        .collect())
}

/// Peta id periode → {id, periode} (satu kueri).
async fn peta_periode(ids: &[i64]) -> laravel::Result<std::collections::BTreeMap<i64, BarisPeriode>> {
    if ids.is_empty() {
        return Ok(std::collections::BTreeMap::new());
    }
    Ok(Periode::query()
        .filter(Periode::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|p| {
            (
                p.id,
                BarisPeriode {
                    id: p.id,
                    periode: p.periode.to_string(),
                },
            )
        })
        .collect())
}

/// Peta id jabatan → {id, nama} (satu kueri).
async fn peta_jabatan(ids: &[i64]) -> laravel::Result<std::collections::BTreeMap<i64, BarisJabatan>> {
    if ids.is_empty() {
        return Ok(std::collections::BTreeMap::new());
    }
    Ok(JabatanSdm::query()
        .filter(JabatanSdm::id.is_in(ids))
        .get()
        .await?
        .into_iter()
        .map(|j| (j.id, BarisJabatan { id: j.id, nama: j.nama }))
        .collect())
}

/// Absensi pengguna hari ini; kosong bila belum absen.
async fn absensi_hari_ini(user_id: i64, hari_ini: Date) -> laravel::Result<Option<AbsensiHariIni>> {
    Ok(Absensi::query()
        .filter(Absensi::user_id.eq(user_id))
        .filter(Absensi::tanggal.eq(hari_ini))
        .first()
        .await?
        .map(|a| AbsensiHariIni {
            id: a.id,
            jam_masuk: a.jam_masuk.map(|t| t.to_string()),
            jam_keluar: a.jam_keluar.map(|t| t.to_string()),
            status: a.status,
        }))
}

/// 25 pengajuan cuti terbaru dengan nama pengajunya.
async fn cutis() -> laravel::Result<Vec<BarisCuti>> {
    let cuti: Vec<Cuti> = Cuti::query().order_by(Cuti::id.desc()).limit(25).get().await?;
    let id_kumpulan: Vec<i64> = cuti.iter().map(|c| c.user_id).collect();
    let pengguna = if id_kumpulan.is_empty() {
        std::collections::BTreeMap::new()
    } else {
        User::query()
            .filter(User::id.is_in(&id_kumpulan))
            .get()
            .await?
            .into_iter()
            .map(|u| (u.id, BarisPengguna { id: u.id, name: u.name }))
            .collect()
    };

    Ok(cuti
        .into_iter()
        .map(|c| BarisCuti {
            id: c.id,
            user: pengguna.get(&c.user_id).cloned(),
            mulai: c.mulai.to_string(),
            selesai: c.selesai.to_string(),
            jenis: c.jenis,
            status: c.status,
        })
        .collect())
}

/// Masukan pegajian gaji; pola yang sama dengan form lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPegajian {
    #[validate(required, exists(Periode::id))]
    pub periode_id: i64,
    #[validate(required, exists(User::id))]
    pub user_id: i64,
    #[validate(required, min_value(0))]
    pub jumlah: f64,
    #[validate(min_value(0))]
    pub tunjangan: Option<f64>,
    #[validate(min_value(0))]
    pub potongan: Option<f64>,
    #[validate(exists(JabatanSdm::id))]
    pub jabatan_id: Option<i64>,
    pub status_ptkp: Option<String>,
    pub npwp: Option<bool>,
    #[validate(min_value(0))]
    pub iuran_pensiun: Option<f64>,
    pub metode_pph: Option<String>,
}

/// Catat gaji satu pegawai untuk satu periode (idempoten lewat `nomor`); periode yang sudah
/// ditutup tidak boleh diubah lagi (lama: penandanya ada tetapi tidak ditegakkan).
pub async fn pegajian(input: MasukanPegajian) -> laravel::Result<()> {
    let Some(periode) = Periode::find(input.periode_id).await? else {
        invalid!(periode_id => "Periode tidak ditemukan.");
    };
    if periode.harga_lock {
        invalid!(periode_id => "Periode sudah ditutup dan tidak bisa diubah lagi.");
    }

    let metode = input.metode_pph.clone().unwrap_or_else(|| "ter".to_owned());
    if metode != "ter" && metode != "progresif" {
        invalid!(metode_pph => format!("Metode PPh {metode} tidak dikenal."));
    }
    let status = input.status_ptkp.clone().unwrap_or_else(|| "TK/0".to_owned());
    let npwp = input.npwp.unwrap_or(true);
    let bruto = input.jumlah + input.tunjangan.unwrap_or(0.0);
    let pph = pph21(&metode, &status, bruto, input.iuran_pensiun.unwrap_or(0.0), npwp).await?;

    let nomor = format!("PGJ-{}-{}", input.periode_id, input.user_id);
    let sudah = PegajianGaji::query()
        .filter(PegajianGaji::nomor.eq(&nomor))
        .first()
        .await?;
    terapkan_pegajian(
        sudah,
        &input,
        &nomor,
        &status,
        npwp,
        bruto,
        pph,
        metode,
        input.potongan.unwrap_or(0.0),
        input.tunjangan.unwrap_or(0.0),
        input.iuran_pensiun.unwrap_or(0.0),
    )
    .await?;

    Ok(())
}

/// Perbarui baris pegajian yang sudah ada, atau buat yang baru; bentuknya sama untuk keduanya.
#[allow(clippy::too_many_arguments)]
async fn terapkan_pegajian(
    sudah: Option<PegajianGaji>,
    input: &MasukanPegajian,
    nomor: &str,
    status: &str,
    npwp: bool,
    bruto: f64,
    pph: f64,
    metode: String,
    potongan: f64,
    tunjangan: f64,
    iuran: f64,
) -> laravel::Result<()> {
    match sudah {
        Some(mut gaji) => {
            gaji.update()
                .user_id(input.user_id)
                .periode_id(input.periode_id)
                .jabatan_id(input.jabatan_id)
                .jumlah(input.jumlah)
                .potongan(potongan)
                .tunjangan(tunjangan)
                .status_ptkp(status)
                .npwp(npwp)
                .iuran_pensiun(iuran)
                .bruto(bruto)
                .pph21(pph)
                .metode_pph(metode)
                .await?;
        }
        None => {
            create!(PegajianGaji {
                nomor: nomor.to_owned(),
                user_id: input.user_id,
                periode_id: input.periode_id,
                jabatan_id: input.jabatan_id,
                jumlah: input.jumlah,
                potongan,
                tunjangan,
                status_ptkp: status.to_owned(),
                npwp,
                iuran_pensiun: iuran,
                bruto,
                pph21: pph,
                metode_pph: metode,
                catatan: None::<String>,
            })
            .await?;
        }
    }

    Ok(())
}

/// PPh 21 sebulan menurut metode: TER langsung, atau progresif atas PKP disetahunkan dibagi dua
/// belas. Status PTKP yang tidak dikenal ditolak pada fieldnya.
async fn pph21(metode: &str, status: &str, bruto: f64, iuran: f64, npwp: bool) -> laravel::Result<f64> {
    let hasil = if metode == "progresif" {
        let HasilProgresif { pph21_sebulan, .. } = domain::hitung_bulanan(bruto, status, iuran, npwp)?;
        pph21_sebulan
    } else {
        let HasilTer { pph21, .. } = domain::hitung_ter_bulanan(bruto, status, npwp)?;
        pph21
    };
    Ok(hasil)
}

/// Absen masuk atau keluar untuk pengguna yang sedang login; galatnya menjawab 500 seperti lama
/// (lama: `RuntimeException` yang tidak ditangkap).
pub async fn absensi(
    user_id: i64,
    jenis: &str,
    waktu: Option<&str>,
    hari_ini: Date,
    jam_sekarang: Time,
) -> laravel::Result<()> {
    let jam = domain::jam_absensi(waktu, jam_sekarang)?;
    match jenis {
        "masuk" => {
            let sudah = Absensi::query()
                .filter(Absensi::user_id.eq(user_id))
                .filter(Absensi::tanggal.eq(hari_ini))
                .first()
                .await?;
            match sudah {
                Some(mut a) => a.update().jam_masuk(Some(jam)).status("hadir").await?,
                None => {
                    create!(Absensi {
                        user_id,
                        tanggal: hari_ini,
                        jam_masuk: Some(jam),
                        jam_keluar: None,
                        status: "hadir".to_owned(),
                        catatan: None::<String>,
                    })
                    .await?;
                }
            }
            Ok(())
        }
        "keluar" => {
            let Some(mut a) = Absensi::query()
                .filter(Absensi::user_id.eq(user_id))
                .filter(Absensi::tanggal.eq(hari_ini))
                .first()
                .await?
            else {
                return Err(Galat::baru(JenisGalat::AturanBisnis, "belum absen masuk").ke_galat_sistem());
            };
            let Some(jam_masuk) = a.jam_masuk else {
                return Err(Galat::baru(JenisGalat::AturanBisnis, "belum absen masuk").ke_galat_sistem());
            };
            if domain::keluar_terlalu_dini(jam_masuk, jam) {
                return Err(Galat::baru(JenisGalat::AturanBisnis, "absensi ditutup").ke_galat_sistem());
            }
            a.update().jam_keluar(Some(jam)).await?;
            Ok(())
        }
        _ => invalid!(jenis => "Jenis absensi tidak dikenal."),
    }
}

/// Masukan absensi: jenis masuk/keluar dan jam opsional (`H:i` atau `H:i:s`).
#[laravel::input]
#[validate(anyone)]
pub struct MasukanAbsensi {
    #[validate(required, one_of(["masuk", "keluar"]))]
    pub jenis: String,
    pub waktu: Option<String>,
}

/// Masukan rekonsiliasi PPh 21.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanRekonsiliasi {
    #[validate(required, exists(User::id))]
    pub user_id: i64,
    #[validate(required, min_value(2000), max_value(2100))]
    pub tahun: i64,
}

/// Masukan pengajuan cuti.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanCuti {
    #[validate(required, exists(User::id))]
    pub user_id: i64,
    #[validate(required)]
    pub mulai: jiff::civil::Date,
    #[validate(required, after(mulai))]
    pub selesai: jiff::civil::Date,
    #[validate(required, max_length(60))]
    pub jenis: String,
    pub catatan: Option<String>,
}

/// Ajukan cuti; baris baru selalu berstatus menunggu.
pub async fn cuti_tambah(input: MasukanCuti) -> laravel::Result<()> {
    create!(Cuti {
        user_id: input.user_id,
        mulai: input.mulai,
        selesai: input.selesai,
        jenis: input.jenis,
        status: "menunggu".to_owned(),
    })
    .await?;
    Ok(())
}

/// Masukan verifikasi cuti.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanVerifikasiCuti {
    #[validate(required, one_of(["disetujui", "ditolak"]))]
    pub status: String,
}

/// Setujui atau tolak pengajuan cuti yang masih menunggu; yang sudah diverifikasi ditolak dengan
/// pesan (lama `Cuti sudah diverifikasi.`).
pub async fn cuti_verifikasi(
    cuti_id: i64,
    input: MasukanVerifikasiCuti,
) -> laravel::Result<std::result::Result<(), String>> {
    let Some(cuti) = Cuti::find(cuti_id).await? else {
        return Ok(Err("Pengajuan cuti tidak ditemukan.".to_owned()));
    };
    if cuti.status != "menunggu" {
        return Ok(Err("Cuti sudah diverifikasi.".to_owned()));
    }

    let mut cuti = cuti;
    cuti.update().status(input.status).await?;
    Ok(Ok(()))
}

/// Rekonsiliasi PPh 21 setahun satu pegawai: hasilnya disampaikan sebagai teks pesan.
pub async fn rekonsiliasi(
    user_id: i64,
    tahun: i64,
    hari_ini: Date,
) -> laravel::Result<std::result::Result<String, String>> {
    let _ = hari_ini;
    let awal: Date = format!("{tahun}-01-01")
        .parse()
        .map_err(|_| laravel::Error::msg("tahun tidak sah"))?;
    let akhir: Date = format!("{}-01-01", tahun + 1)
        .parse()
        .map_err(|_| laravel::Error::msg("tahun tidak sah"))?;

    let baris: Vec<PegajianGaji> = db::query!(
        "SELECT pg.* FROM pegajian_gajis pg
         JOIN payroll_periodes pp ON pp.id = pg.periode_id
         WHERE pg.user_id = {user_id}
           AND pp.periode >= {awal}
           AND pp.periode < {akhir}
         ORDER BY pg.id"
    )
    .select_as()
    .await?;

    if baris.is_empty() {
        return Ok(Err(format!("Belum ada pegajian {tahun} untuk pegawai ini.")));
    }

    let terakhir = baris.last().expect("baris terakhir");
    let HasilTahunan { pph21_setahun, .. } = domain::hitung_setahun(
        baris.iter().map(|g| g.bruto).sum(),
        &terakhir.status_ptkp,
        baris.iter().map(|g| g.iuran_pensiun).sum(),
        terakhir.npwp,
    )?;
    let sudah = baris.iter().map(|g| g.pph21).sum::<f64>();
    let selisih = pph21_setahun - sudah;
    let bulan = baris.len();

    Ok(Ok(format!(
        "Rekonsiliasi {tahun} ({bulan} bulan): PPh setahun Rp{}, sudah dipotong Rp{}, selisih Rp{}.",
        rupiah(pph21_setahun),
        rupiah(sudah),
        rupiah(selisih)
    )))
}

/// Tutup periode payroll agar data gajinya terkunci.
pub async fn tutup(periode_id: i64) -> laravel::Result<()> {
    let Some(mut periode) = Periode::find(periode_id).await? else {
        invalid!(periode_id => "Periode tidak ditemukan.");
    };
    periode.update().harga_lock(true).await?;
    Ok(())
}

/// Format rupiah tanpa desimal, seperti `number_format(.., 0, ',', '.')`.
fn rupiah(nilai: f64) -> String {
    let bulat = nilai.round() as i64;
    let teks = bulat.abs().to_string();
    let mut bergrup = String::new();
    for (i, digit) in teks.chars().enumerate() {
        if i > 0 && (teks.len() - i).is_multiple_of(3) {
            bergrup.push('.');
        }
        bergrup.push(digit);
    }
    if bulat < 0 { format!("-{bergrup}") } else { bergrup }
}

/// Konversi galat aturan bisnis menjadi galat sistem (jawaban 500 seperti aplikasi lama).
trait KeGalatSistem {
    fn ke_galat_sistem(self) -> laravel::Error;
}

impl KeGalatSistem for Galat {
    fn ke_galat_sistem(self) -> laravel::Error {
        laravel::Error::msg(self.pesan)
    }
}
