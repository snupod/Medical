//! Pendaftaran online: halaman ambil antrean mandiri tanpa akun, pendaftaran pasien baru dari
//! halaman itu, dan nomor antriannya. Nomor antrian memakai aturan pemberi nomor yang sama
//! dengan pendaftaran loket supaya keduanya identik.

use jiff::civil::Date;
use laravel::db;
use laravel::model::create;
use serde_json::{Value, json};

use crate::adaptor::galat::{dari_galat_framework, ke_galat_framework};
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::kontrak::{KunciAtomik, dengan_kunci};
use crate::modules::master::{Goldar, Kelamin, Penjamin, Pernikahan, Poli};
use crate::modules::pasien::Pasien;
use crate::modules::sdm_payroll::Dokter;

use super::actions::{jam_hadir, nomor_antrian};
use super::domain;
use super::models::{AntrianPasien, Loket, Pendaftaran};

/// Kunci pembuatan nomor rekam medis dari halaman online.
const KUNCI_NOMOR_RM: &str = "pendaftaran.online.nomor_rm";

/// Halaman pendaftaran online: pilihan kelamin, golongan darah, pernikahan, poli, dan dokter.
/// Poli serta dokter ikut disertakan karena halaman publik tidak dapat memakai endpoint
/// dropdown yang terautentikasi.
pub async fn halaman() -> laravel::Result<Value> {
    Ok(json!({
        "kelamin": Kelamin::query().order_by(Kelamin::id).get().await?,
        "goldar": Goldar::query().order_by(Goldar::id).get().await?,
        "pernikahan": Pernikahan::query().order_by(Pernikahan::id).get().await?,
        "polis": Poli::query()
            .order_by(Poli::nama)
            .limit(100)
            .get()
            .await?
            .iter()
            .map(|p| json!({ "id": p.id, "nama": p.nama, "kode": p.kode }))
            .collect::<Vec<_>>(),
        "dokters": Dokter::query()
            .order_by(Dokter::nama)
            .limit(200)
            .get()
            .await?
            .iter()
            .map(|d| json!({ "id": d.id, "nama": d.nama, "poli": d.poli }))
            .collect::<Vec<_>>(),
    }))
}

/// Masukan ambil antrean dari halaman online.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanAntrian {
    /// `umum` atau `bpjs`.
    #[validate(required)]
    pub penjamin: String,
    #[validate(required, max_length(255))]
    pub search: String,
    #[validate(required)]
    pub poli_id: i64,
    #[validate(exists(Dokter::id))]
    pub dokter_id: Option<i64>,
    #[validate(required)]
    pub tanggal: Date,
    #[validate(required, max_length(8))]
    pub jam: String,
    #[validate(max_length(50))]
    pub jenis_kunjungan: Option<String>,
    #[validate(max_length(50))]
    pub perawatan: Option<String>,
}

/// Hasil ambil antrean yang dikirim sebagai data asal sama.
pub struct HasilAntrian {
    pub nomor_antrian: String,
    pub no_rm: String,
    /// Tanggal daftar dalam teks Indonesia, seperti lama.
    pub tanggal_daftar: String,
    pub poli_nama: Option<String>,
    pub dokter_nama: Option<String>,
    pub penjamin: String,
}

/// Data cetak nomor antrean dari parameter halaman online, seperti `cetakAntrian` lama:
/// nomor antrean, nomor rekam medis, dan tanggal daftar wajib; poli dan dokter opsional.
pub async fn data_cetak_antrian(
    no_rm: Option<String>,
    nomor_antrian: Option<String>,
    tanggal_daftar: Option<String>,
    poli: Option<String>,
    dokter: Option<String>,
) -> laravel::Result<Value> {
    let wajib = |nilai: &Option<String>, nama: &str| -> laravel::Result<String> {
        nilai
            .as_deref()
            .map(str::trim)
            .filter(|teks| !teks.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| laravel::abort_with(422, format!("{nama} wajib diisi untuk mencetak nomor antrean.")))
    };
    let no_rm = wajib(&no_rm, "no_rm")?;
    let nomor_antrian = wajib(&nomor_antrian, "nomor_antrian")?;
    let tanggal_daftar = wajib(&tanggal_daftar, "tanggal_daftar")?;
    let tanggal_daftar = tanggal_daftar
        .parse::<Date>()
        .map(tanggal_indonesia)
        .unwrap_or(tanggal_daftar);
    let nama_klinik = crate::modules::pengaturan::WebSetting::query()
        .order_by(crate::modules::pengaturan::WebSetting::id)
        .first()
        .await?
        .and_then(|p| p.nama);

    Ok(json!({
        "nomor_antrian": nomor_antrian,
        "no_rm": no_rm,
        "tanggal_daftar": tanggal_daftar,
        "poli": poli.filter(|teks| !teks.trim().is_empty()).unwrap_or_else(|| "-".to_owned()),
        "dokter": dokter.filter(|teks| !teks.trim().is_empty()).unwrap_or_else(|| "-".to_owned()),
        "nama_klinik": nama_klinik,
    }))
}

/// Ambil antrean mandiri: cari pasien menurut nama, NIK, atau nomor BPJS, buat nomor antriannya
/// dan kunjungan berstatus online bila polinya ditemukan.
pub async fn ambil_antrian(input: MasukanAntrian) -> laravel::Result<Result<HasilAntrian, Galat>> {
    let Some(pasien) = cari_pasien(&input.search).await? else {
        return Ok(Err(Galat::baru(
            JenisGalat::AturanBisnis,
            "Pasien tidak ditemukan, mohon pastikan nama/NIK/BPJS benar.",
        )));
    };

    let antrian = buat_antrian(pasien.id, input.poli_id, input.tanggal).await?;

    // Pendaftaran dibuat bila polinya ada; kegagalannya tidak menggagalkan antrean.
    let poli = Poli::find(input.poli_id).await?;
    let poli_nama = poli.as_ref().map(|p| p.nama.clone());
    if let Some(poli) = poli {
        catat_pendaftaran_online(&pasien, poli, &input, &antrian).await?;
    }

    let dokter_nama = match input.dokter_id {
        Some(id) => Dokter::find(id).await?.map(|d| d.nama),
        None => None,
    };

    Ok(Ok(HasilAntrian {
        nomor_antrian: format!("{}-{}", antrian.prefix, antrian.nomor),
        no_rm: pasien.no_rm,
        tanggal_daftar: tanggal_indonesia(input.tanggal),
        poli_nama,
        dokter_nama,
        penjamin: input.penjamin.clone(),
    }))
}

/// Baris antrean online: prefix loket polinya dan nomor berikutnya untuk tanggal itu.
async fn buat_antrian(pasien_id: i64, poli_id: i64, tanggal: Date) -> laravel::Result<AntrianPasien> {
    let prefix = prefix_antrian(poli_id).await?;
    let nomor = nomor_antrian(poli_id, &tanggal.to_string()).await?;
    let nomor_bilangan = nomor
        .rsplit('-')
        .next()
        .and_then(|n| n.parse::<i64>().ok())
        .unwrap_or(1);

    create!(AntrianPasien {
        pasien_id: Some(pasien_id),
        prefix: prefix.clone(),
        nomor: nomor_bilangan,
        tanggal: Some(tanggal),
    })
    .await
}

/// Kunjungan online berstatus 2 untuk pasien yang polinya ditemukan.
async fn catat_pendaftaran_online(
    pasien: &Pasien,
    poli: Poli,
    input: &MasukanAntrian,
    antrian: &AntrianPasien,
) -> laravel::Result<()> {
    let kelamin = nama_kelamin(pasien).await?;
    let nomor_register = nomor_register_online(&input.tanggal, &input.jam, &kelamin);
    let penjamin_id = id_penjamin(&input.penjamin).await?;
    create!(Pendaftaran {
        tanggal_kujungan: format!("{} {}:00", input.tanggal, jam_hadir(&input.jam)),
        nomor_rm: pasien.no_rm.clone(),
        pasien_id: Some(pasien.id),
        nomor_register,
        poli_id: Some(poli.id),
        dokter_id: input.dokter_id,
        Penjamin: penjamin_id,
        antrian: Some(antrian.prefix.clone() + "-" + &antrian.nomor.to_string()),
        no_urut: None,
        alasan_batal: None,
        status: Some("2".to_owned()),
        biaya_registrasi: None,
        jenis_kunjungan: input.jenis_kunjungan.clone(),
        perawatan: domain::perawatan_dari_nilai(input.perawatan.as_deref()),
        tanggal_pulang: None,
        final_hasil_oleh: None,
        final_hasil_tanggal: None,
    })
    .await?;

    super::realtime::kabarkan(&input.tanggal.to_string(), "tercatat");

    Ok(())
}

/// Pasien yang cocok pertama menurut nama, NIK, atau nomor BPJS.
async fn cari_pasien(search: &str) -> laravel::Result<Option<Pasien>> {
    let pola = format!("%{search}%");

    Pasien::query()
        .order_by(Pasien::nama)
        .order_by(Pasien::id)
        .filter(db::any([
            Pasien::nama.like(pola),
            Pasien::nik.eq(search),
            Pasien::no_bpjs.eq(search),
        ]))
        .first()
        .await
}

/// Prefix antrean dari nama loket polinya, bawaan `A` tanpa loket seperti halaman online lama.
async fn prefix_antrian(poli_id: i64) -> laravel::Result<String> {
    let loket: Option<Loket> = Loket::query()
        .filter(Loket::poli_id.eq(poli_id))
        .order_by(Loket::id)
        .first()
        .await?;

    Ok(match loket {
        Some(loket) => loket.nama.trim().to_uppercase(),
        None => "A".to_owned(),
    })
}

/// Kode kelamin pasien untuk nomor register online.
async fn nama_kelamin(pasien: &Pasien) -> laravel::Result<String> {
    let Some(id) = pasien.kelamin_id else {
        return Ok("00".to_owned());
    };

    Ok(match Kelamin::find(id).await? {
        Some(kelamin) => domain::kode_kelamin(Some(&kelamin.nama)),
        None => "00".to_owned(),
    })
}

/// Id penjamin menurut pilihan `umum` atau `bpjs`.
async fn id_penjamin(pilihan: &str) -> laravel::Result<Option<i64>> {
    let bagian = match pilihan.trim().to_lowercase().as_str() {
        "umum" => "umum",
        "bpjs" => "bpjs",
        _ => return Ok(None),
    };

    let penjamin: Option<Penjamin> = Penjamin::query()
        .order_by(Penjamin::id)
        .filter(Penjamin::nama.like(format!("%{bagian}%")))
        .first()
        .await?;

    Ok(penjamin.map(|p| p.id))
}

/// Nomor register jalur online: tiga digit acak, kode kelamin beserta jam, lalu tanggal.
fn nomor_register_online(tanggal: &Date, jam: &str, kelamin: &str) -> String {
    let acak = (laravel::now().timestamp().subsec_nanosecond() / 1_000_000) % 900 + 100;
    let tanggal_str = tanggal.strftime("%d%m%Y").to_string();

    format!("{acak:03}-{kelamin}{}-{tanggal_str}", jam_hadir(jam))
}

/// Tanggal dalam teks Indonesia (`09 Desember 2025`), seperti format halaman lama.
fn tanggal_indonesia(tanggal: Date) -> String {
    const BULAN: [&str; 12] = [
        "Januari",
        "Februari",
        "Maret",
        "April",
        "Mei",
        "Juni",
        "Juli",
        "Agustus",
        "September",
        "Oktober",
        "November",
        "Desember",
    ];
    let bulan = BULAN[(tanggal.month() as usize).saturating_sub(1)];

    format!("{:02} {bulan} {}", tanggal.day(), tanggal.year())
}

/// Masukan pendaftaran pasien baru dari halaman online; polinya opsional seperti form lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanBaru {
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(required, max_length(20))]
    pub nik: String,
    #[validate(required)]
    pub tgl_lahir: Date,
    #[validate(required, exists(Kelamin::id))]
    pub kelamin: i64,
    #[validate(max_length(20))]
    pub telepon: Option<String>,
    #[validate(max_length(255))]
    pub alamat: Option<String>,
    #[validate(exists(Goldar::id))]
    pub goldar: Option<i64>,
    #[validate(exists(Pernikahan::id))]
    pub pernikahan: Option<i64>,
    pub poli_id: Option<i64>,
}

/// Daftarkan pasien dari halaman online: perbarui yang NIK-nya sama, atau buat baru dengan nomor
/// rekam medis berikutnya di dalam kunci; kembalikan pasien beserta nomor antriannya.
pub async fn daftar_baru(input: MasukanBaru) -> laravel::Result<(Pasien, String)> {
    let kunci = laravel::resolve::<dyn KunciAtomik>().await?;
    let poli_id = input.poli_id.unwrap_or(0);
    let pasien = pasien_terkunci(&*kunci, input).await?;
    let nomor = catat_antrian_baru(pasien.id, poli_id).await?;

    Ok((pasien, nomor))
}

/// Cari pasien menurut NIK lalu perbarui atau buat baru, di dalam kunci nomor rekam medis.
async fn pasien_terkunci(kunci: &dyn KunciAtomik, input: MasukanBaru) -> laravel::Result<Pasien> {
    let data = input;

    dengan_kunci(
        kunci,
        KUNCI_NOMOR_RM,
        std::time::Duration::from_secs(10),
        std::time::Duration::from_secs(5),
        async move {
            match Pasien::query()
                .filter(Pasien::nik.eq(data.nik.clone()))
                .first()
                .await
                .map_err(dari_galat_framework)?
            {
                Some(ada) => perbarui_pasien(ada, &data).await,
                None => buat_pasien_baru(&data).await,
            }
        },
    )
    .await
    .map_err(ke_galat_framework)
}

/// Perbarui pasien yang NIK-nya sudah ada dari masukan online.
async fn perbarui_pasien(mut ada: Pasien, data: &MasukanBaru) -> Result<Pasien, Galat> {
    ada.update()
        .nama(data.nama.clone())
        .telepon(data.telepon.clone())
        .alamat(data.alamat.clone())
        .goldar_id(data.goldar)
        .pernikahan_id(data.pernikahan)
        .await
        .map_err(dari_galat_framework)?;

    Ok(ada)
}

/// Buat pasien baru dengan nomor rekam medis berikutnya.
async fn buat_pasien_baru(data: &MasukanBaru) -> Result<Pasien, Galat> {
    let no_rm = no_rm_berikutnya().await?;

    create!(Pasien {
        user_input: None,
        uuid: laravel::str::uuid().to_string(),
        no_rm,
        nik: Some(data.nik.clone()),
        nama: data.nama.clone(),
        tempat_lahir: None,
        tanggal_lahir: Some(data.tgl_lahir),
        jenis_kelamin: None,
        kode_ihs: None,
        no_bpjs: None,
        tgl_exp_bpjs: None,
        kelas_bpjs: None,
        jenis_peserta_bpjs: None,
        provide: None,
        kodeprovide: None,
        hubungan_keluarga: None,
        alamat: data.alamat.clone(),
        rt: None,
        rw: None,
        kode_pos: None,
        provinsi_kode: None,
        kabupaten_kode: None,
        kecamatan_kode: None,
        desa_kode: None,
        telepon: data.telepon.clone(),
        kewarganegaraan: "wni".to_owned(),
        verifikasi: Some(1),
        penjamin_2_no: None,
        penjamin_3_no: None,
        foto: None,
        pst_prol: None,
        pst_prb: None,
        kelamin_id: Some(data.kelamin),
        goldar_id: data.goldar,
        agama_id: None,
        pernikahan_id: data.pernikahan,
        pendidikan_id: None,
        pekerjaan_id: None,
        suku_id: None,
        bahasa_id: None,
        bangsa_id: None,
        penjamin_2_asuransi_id: None,
        penjamin_3_asuransi_id: None,
    })
    .await
    .map_err(dari_galat_framework)
}

/// Nomor rekam medis berikutnya dari yang terbesar sekarang, enam digit.
async fn no_rm_berikutnya() -> Result<String, Galat> {
    let terbesar: Option<String> = Pasien::query()
        .order_by(Pasien::no_rm.desc())
        .first()
        .await
        .map_err(dari_galat_framework)?
        .map(|p| p.no_rm);
    let berikutnya = terbesar.and_then(|no| no.parse::<i64>().ok()).unwrap_or(0) + 1;

    Ok(format!("{berikutnya:06}"))
}

/// Antrean pasien baru online untuk hari ini; kembalikan nomor antriannya.
async fn catat_antrian_baru(pasien_id: i64, poli_id: i64) -> laravel::Result<String> {
    let hari = crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang())
        .expect("zona Jakarta")
        .to_string();
    let nomor = nomor_antrian(poli_id, &hari).await?;
    let prefix = prefix_antrian(poli_id).await?;
    let nomor_bilangan = nomor
        .rsplit('-')
        .next()
        .and_then(|n| n.parse::<i64>().ok())
        .unwrap_or(1);

    create!(AntrianPasien {
        pasien_id: Some(pasien_id),
        prefix: prefix.clone(),
        nomor: nomor_bilangan,
        tanggal: Some(crate::kernel::waktu::tanggal(crate::adaptor::waktu::sekarang()).expect("zona Jakarta")),
    })
    .await?;

    Ok(nomor)
}
