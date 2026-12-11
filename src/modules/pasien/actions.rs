//! Aksi pasien: halaman daftar dan pendaftaran pasien baru. Memuat lewat model, menegakkan aturan
//! domain, dan menyimpan; izin diperiksa di rute.

use std::collections::BTreeMap;
use std::time::Duration;

use jiff::civil::Date;
use laravel::db;
use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::pagination::Paginator;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::adaptor::galat::{dari_galat_framework, ke_galat_framework};
use crate::adaptor::waktu::sekarang;
use crate::kernel::kontrak::{KunciAtomik, dengan_kunci};
use crate::kernel::pelaku::Pelaku;
use crate::kernel::waktu::awal_bulan;
use crate::modules::master::{
    self, Agama, Asuransi, Bahasa, Bangsa, Goldar, Kelamin, Pekerjaan, Pendidikan, Pernikahan, Suku,
};

use super::domain::{self, DataWajib, Verifikasi};
use super::events::PasienDidaftarkan;
use super::models::Pasien;

/// Saringan halaman daftar: `?search=`, `?verifikasi=`, dan `?per_page=`. `per_page` di luar 1–100
/// diabaikan; aplikasi lama menerima berapa pun.
#[laravel::query]
#[derive(Serialize)]
pub struct Saringan {
    pub search: Option<String>,
    pub verifikasi: Option<String>,
    #[validate(min_value(1), max_value(100))]
    pub per_page: Option<u64>,
}

/// Banyaknya baris per halaman bila `per_page` tidak dikirim.
pub const BARIS_PER_HALAMAN: u64 = 25;

/// Statistik pada halaman daftar; nama JSON-nya mengikuti prop yang dibaca halaman lama.
#[derive(Serialize)]
pub struct Statistik {
    #[serde(rename = "pasienallold")]
    pub terverifikasi: i64,
    #[serde(rename = "pasienallnewnow")]
    pub baru_bulan_ini: i64,
    #[serde(rename = "pasienall")]
    pub total: i64,
    #[serde(rename = "pasiennoverif")]
    pub belum_diverifikasi: i64,
}

/// Statistik pasien: total, terverifikasi, belum terverifikasi, dan yang terdaftar bulan ini menurut
/// zona aplikasi. Aplikasi lama menjalankan empat kueri lalu menyimpannya di cache lima menit
/// sehingga bisa tertinggal (R-19), dan menghitung "bulan ini" tanpa tahun; kini satu kueri dan
/// selalu mutakhir.
pub async fn statistik() -> laravel::Result<Statistik> {
    let awal = awal_bulan(sekarang()).map_err(|galat| laravel::Error::msg(galat.to_string()))?;
    let (total, belum, terverifikasi, baru): (i64, i64, i64, i64) = db::query!(
        "SELECT CAST(COUNT(*) AS SIGNED) AS total,
                CAST(COALESCE(SUM(verifikasi = 1), 0) AS SIGNED) AS belum,
                CAST(COALESCE(SUM(verifikasi = 2), 0) AS SIGNED) AS terverifikasi,
                CAST(COALESCE(SUM(created_at >= {awal}), 0) AS SIGNED) AS bulan_ini
         FROM pasiens"
    )
    .select_as()
    .await?
    .into_iter()
    .next()
    .expect("agregat selalu mengembalikan satu baris");

    Ok(Statistik {
        terverifikasi,
        baru_bulan_ini: baru,
        total,
        belum_diverifikasi: belum,
    })
}

/// Golongan darah pasien pada prop daftar (`goldar_relation`).
#[derive(Clone, Serialize)]
pub struct GoldarRingkas {
    pub id: i64,
    pub nama: String,
    pub rhesus: String,
}

/// Satu baris pasien pada prop `pasiensData`. Kunci dan jenis nilainya sama dengan keluaran model
/// aplikasi lama, walaupun nama kolomnya kini berbeda (lihat `PERUBAHAN`).
#[derive(Serialize)]
pub struct BarisPasien {
    pub id: i64,
    pub no_rm: String,
    pub nik: Option<String>,
    pub nama: String,
    pub no_bpjs: Option<String>,
    pub tempat_lahir: Option<String>,
    pub tanggal_lahir: Option<String>,
    pub alamat: Option<String>,
    pub telepon: Option<String>,
    pub verifikasi: Option<i64>,
    pub created_at: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
    pub kode_pos: Option<String>,
    pub provinsi_kode: Option<String>,
    pub kabupaten_kode: Option<String>,
    pub kecamatan_kode: Option<String>,
    pub desa_kode: Option<String>,
    /// Id kelamin; lama kolom `seks` berteks.
    pub seks: Option<String>,
    pub goldar: Option<i64>,
    pub goldar_relation: Option<GoldarRingkas>,
    /// Id data induk yang aplikasi lama simpan sebagai teks.
    pub pernikahan: Option<String>,
    pub kewarganegaraan: String,
    pub agama: Option<String>,
    pub pendidikan: Option<String>,
    pub pekerjaan: Option<String>,
    /// Id data induk yang aplikasi lama simpan sebagai bilangan.
    pub suku: Option<i64>,
    pub bangsa: Option<i64>,
    pub bahasa: Option<i64>,
    pub kode_ihs: Option<String>,
    pub jenis_peserta_bpjs: Option<String>,
    pub kelas_bpjs: Option<String>,
    pub provide: Option<String>,
    pub kodeprovide: Option<String>,
    pub hubungan_keluarga: Option<String>,
    pub tgl_exp_bpjs: Option<String>,
    /// Id asuransi penjamin; lama kolom `penjamin_2_nama` dan `penjamin_3_nama` berteks.
    pub penjamin_2_nama: Option<String>,
    pub penjamin_2_no: Option<String>,
    pub penjamin_3_nama: Option<String>,
    pub penjamin_3_no: Option<String>,
    pub foto: Option<String>,
    /// Lama `null` atau `"1"`; kini benar/salah. Pemeriksaan lama (`== 0 || === null`) tetap benar.
    pub gen_const: bool,
}

impl BarisPasien {
    fn dari(p: Pasien, nama_goldar: &BTreeMap<i64, GoldarRingkas>) -> Self {
        let teks_id = |id: Option<i64>| id.map(|id| id.to_string());

        Self {
            goldar_relation: p.goldar_id.and_then(|id| nama_goldar.get(&id).cloned()),
            created_at: p.created_at.map(|waktu| waktu.to_string()),
            tanggal_lahir: p.tanggal_lahir.map(|tanggal| tanggal.to_string()),
            pernikahan: teks_id(p.pernikahan_id),
            agama: teks_id(p.agama_id),
            pendidikan: teks_id(p.pendidikan_id),
            pekerjaan: teks_id(p.pekerjaan_id),
            penjamin_2_nama: teks_id(p.penjamin_2_asuransi_id),
            penjamin_3_nama: teks_id(p.penjamin_3_asuransi_id),
            seks: teks_id(p.kelamin_id),
            id: p.id,
            no_rm: p.no_rm,
            nik: p.nik,
            nama: p.nama,
            no_bpjs: p.no_bpjs,
            tempat_lahir: p.tempat_lahir,
            alamat: p.alamat,
            telepon: p.telepon,
            verifikasi: p.verifikasi,
            rt: p.rt,
            rw: p.rw,
            kode_pos: p.kode_pos,
            provinsi_kode: p.provinsi_kode,
            kabupaten_kode: p.kabupaten_kode,
            kecamatan_kode: p.kecamatan_kode,
            desa_kode: p.desa_kode,
            goldar: p.goldar_id,
            kewarganegaraan: p.kewarganegaraan,
            suku: p.suku_id,
            bangsa: p.bangsa_id,
            bahasa: p.bahasa_id,
            kode_ihs: p.kode_ihs,
            jenis_peserta_bpjs: p.jenis_peserta_bpjs,
            kelas_bpjs: p.kelas_bpjs,
            provide: p.provide,
            kodeprovide: p.kodeprovide,
            hubungan_keluarga: p.hubungan_keluarga,
            tgl_exp_bpjs: p.tgl_exp_bpjs,
            penjamin_2_no: p.penjamin_2_no,
            penjamin_3_no: p.penjamin_3_no,
            foto: p.foto,
            gen_const: p.gen_const,
        }
    }
}

/// Satu halaman daftar pasien menurut `saringan`: terbaru dahulu, nomor id sebagai pemecah seri,
/// setiap baris dilengkapi golongan darahnya. Tiga kueri: halaman, hitungan, lalu golongan darah.
pub async fn halaman(saringan: &Saringan) -> laravel::Result<Paginator<BarisPasien>> {
    let kata = saringan.search.as_deref().unwrap_or_default().trim();
    let status = saringan
        .verifikasi
        .as_deref()
        .and_then(|nilai| nilai.parse::<i64>().ok());
    let mut daftar = Pasien::query()
        .order_by(Pasien::created_at.desc())
        .order_by(Pasien::id.desc());

    if !kata.is_empty() {
        let pola = format!("%{kata}%");
        daftar = daftar.filter(db::any([
            Pasien::nama.like(pola.clone()),
            Pasien::no_rm.like(pola.clone()),
            Pasien::nik.like(pola.clone()),
            Pasien::no_bpjs.like(pola),
        ]));
    }
    if let Some(status) = status {
        daftar = daftar.filter(Pasien::verifikasi.eq(status));
    }

    let halaman = daftar.paginate(saringan.per_page.unwrap_or(BARIS_PER_HALAMAN)).await?;
    let ids: Vec<i64> = halaman.items().iter().filter_map(|p| p.goldar_id).collect();
    let nama_goldar = if ids.is_empty() {
        BTreeMap::new()
    } else {
        Goldar::query()
            .filter(Goldar::id.is_in(&ids))
            .get()
            .await?
            .into_iter()
            .map(|g| {
                (
                    g.id,
                    GoldarRingkas {
                        id: g.id,
                        nama: g.nama,
                        rhesus: g.rhesus,
                    },
                )
            })
            .collect()
    };

    Ok(halaman.map(|p| BarisPasien::dari(p, &nama_goldar)))
}

/// Data induk untuk pilihan pada form pasien, satu objek per prop halaman lama. Dibaca langsung
/// setiap permintaan (R-19: aplikasi lama menyimpannya di cache satu jam), satu kueri per tabel,
/// masing-masing diurut nama.
pub async fn pilihan() -> laravel::Result<Value> {
    macro_rules! daftar {
        ($model:ident, $kunci:literal) => {
            $model::query()
                .order_by($model::nama)
                .get()
                .await?
                .into_iter()
                .map(|b| json!({ "id": b.id, $kunci: b.nama }))
                .collect::<Vec<Value>>()
        };
    }

    // Halaman lama membaca nama pekerjaan dari kunci `name`, bukan `nama`.
    let pekerjaan = daftar!(Pekerjaan, "name");
    let provinsi = master::wilayah::provinsi().await?;
    let goldar = Goldar::query()
        .order_by(Goldar::nama)
        .get()
        .await?
        .into_iter()
        .map(|g| json!({ "id": g.id, "nama": g.nama, "rhesus": g.rhesus }))
        .collect::<Vec<Value>>();

    Ok(json!({
        "provinsi": provinsi,
        "kelamin": daftar!(Kelamin, "nama"),
        "goldar": goldar,
        "pernikahan": daftar!(Pernikahan, "nama"),
        "agama": daftar!(Agama, "nama"),
        "pendidikan": daftar!(Pendidikan, "nama"),
        "pekerjaan": pekerjaan,
        "suku": daftar!(Suku, "nama"),
        "bangsa": daftar!(Bangsa, "nama"),
        "bahasa": daftar!(Bahasa, "nama"),
        "asuransi": daftar!(Asuransi, "nama"),
    }))
}

/// Masukan pendaftaran pasien baru dari halaman pasien, sesuai validasi `store` aplikasi lama.
/// Pilihan data induk diperiksa keberadaannya supaya kunci asing tidak gagal di database.
#[laravel::input]
#[validate(anyone)]
pub struct Baru {
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(max_length(20))]
    pub nik: Option<String>,
    #[validate(max_length(20))]
    pub no_bpjs: Option<String>,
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
    #[validate(image, max_kilobytes(2048))]
    pub foto: Option<UploadedFile>,
}

/// Nama kunci pembuat nomor rekam medis: hanya satu proses pada satu waktu yang boleh menghitung
/// `terbesar + 1` lalu menyimpan (R-20).
const KUNCI_NOMOR_RM: &str = "pasien.nomor_rm";

/// Isi pendaftaran setelah berkas fotonya disimpan; dimasukkan utuh ke bagian kunci.
struct Pendaftaran {
    nama: String,
    nik: Option<String>,
    no_bpjs: Option<String>,
    tanggal_lahir: Date,
    kelamin_id: i64,
    telepon: Option<String>,
    alamat: Option<String>,
    goldar_id: Option<i64>,
    pernikahan_id: Option<i64>,
    foto: Option<String>,
    oleh: String,
}

/// Daftarkan pasien baru, atau perbarui pasien yang sudah ada bila NIK atau nomor BPJS-nya sama.
/// Foto disimpan lebih dulu di luar kunci; nomor rekam medis dibuat di dalam kunci.
pub async fn daftar_baru(pelaku: &Pelaku, input: Baru) -> laravel::Result<Pasien> {
    let foto = match &input.foto {
        Some(berkas) => Some(simpan_foto(berkas).await?),
        None => None,
    };

    let data = Pendaftaran {
        nama: input.nama,
        nik: input.nik,
        no_bpjs: input.no_bpjs,
        tanggal_lahir: input.tgl_lahir,
        kelamin_id: input.kelamin,
        telepon: input.telepon,
        alamat: input.alamat,
        goldar_id: input.goldar,
        pernikahan_id: input.pernikahan,
        foto,
        oleh: pelaku.nama.clone(),
    };
    let kunci = laravel::resolve::<dyn KunciAtomik>().await?;

    let pasien = dengan_kunci(
        &*kunci,
        KUNCI_NOMOR_RM,
        Duration::from_secs(10),
        Duration::from_secs(5),
        async move { simpan_pendaftaran(data).await.map_err(dari_galat_framework) },
    )
    .await
    .map_err(ke_galat_framework)?;

    // Pasien sudah tersimpan; pendengar yang gagal dilaporkan, bukan menggagalkan pendaftaran.
    let didaftarkan = PasienDidaftarkan { pasien_id: pasien.id };
    if let Err(galat) = didaftarkan.dispatch().await {
        laravel::report(galat);
    }

    Ok(pasien)
}

/// Simpan foto pasien di disk `pasien` dengan nama unik; kembalikan namanya.
pub(super) async fn simpan_foto(berkas: &UploadedFile) -> laravel::Result<String> {
    use laravel::storage;

    let Some(ekstensi) = berkas.extension() else {
        invalid!(foto => "Tipe berkas tidak dikenal.");
    };
    let nama = format!("pasien-{}.{ekstensi}", laravel::str::Ulid::new());
    storage::disk("pasien")?.put(&nama, berkas.bytes().await?).await?;

    Ok(nama)
}

/// Pasien yang sudah ada menurut NIK, atau bila tidak ada, menurut nomor BPJS.
async fn cari_pasien(nik: Option<&str>, no_bpjs: Option<&str>) -> laravel::Result<Option<Pasien>> {
    if let Some(nik) = nik.filter(|nik| !nik.is_empty())
        && let Some(pasien) = Pasien::query().filter(Pasien::nik.eq(nik)).first().await?
    {
        return Ok(Some(pasien));
    }

    match no_bpjs.filter(|no| !no.is_empty()) {
        Some(no) => Pasien::query().filter(Pasien::no_bpjs.eq(no)).first().await,
        None => Ok(None),
    }
}

/// Simpan pendaftaran di dalam kunci nomor rekam medis: perbarui pasien yang sudah ada, atau buat
/// pasien baru dengan nomor berikutnya.
async fn simpan_pendaftaran(data: Pendaftaran) -> laravel::Result<Pasien> {
    match cari_pasien(data.nik.as_deref(), data.no_bpjs.as_deref()).await? {
        Some(pasien) => perbarui_pasien(pasien, data).await,
        None => buat_pasien(data).await,
    }
}

/// Buat pasien baru dengan nomor rekam medis `terbesar + 1`; datanya belum lengkap.
async fn buat_pasien(data: Pendaftaran) -> laravel::Result<Pasien> {
    let terbesar: Option<Option<String>> = db::query!("SELECT MAX(no_rm) FROM pasiens").scalar().await?;

    create!(Pasien {
        user_input: Some(data.oleh),
        uuid: laravel::str::uuid().to_string(),
        no_rm: domain::nomor_rm_berikutnya(terbesar.flatten().as_deref()),
        nik: data.nik,
        nama: data.nama,
        tempat_lahir: None,
        tanggal_lahir: Some(data.tanggal_lahir),
        jenis_kelamin: None,
        kode_ihs: None,
        no_bpjs: data.no_bpjs,
        tgl_exp_bpjs: None,
        kelas_bpjs: None,
        jenis_peserta_bpjs: None,
        provide: None,
        kodeprovide: None,
        hubungan_keluarga: None,
        alamat: data.alamat,
        rt: None,
        rw: None,
        kode_pos: None,
        provinsi_kode: None,
        kabupaten_kode: None,
        kecamatan_kode: None,
        desa_kode: None,
        telepon: data.telepon,
        kewarganegaraan: "wni".to_owned(),
        verifikasi: Some(Verifikasi::BelumLengkap.nilai()),
        penjamin_2_no: None,
        penjamin_3_no: None,
        foto: data.foto,
        pst_prol: None,
        pst_prb: None,
        kelamin_id: Some(data.kelamin_id),
        goldar_id: data.goldar_id,
        agama_id: None,
        pernikahan_id: data.pernikahan_id,
        pendidikan_id: None,
        pekerjaan_id: None,
        suku_id: None,
        bahasa_id: None,
        bangsa_id: None,
        penjamin_2_asuransi_id: None,
        penjamin_3_asuransi_id: None,
    })
    .await
}

/// Perbarui pasien yang sudah ada (R-21): hanya data yang dikirim form yang mengubah, dan data yang
/// tidak dikelola form ini (BPJS, foto lama, penjamin) dipertahankan. Aplikasi lama mengosongkannya
/// dan selalu mengembalikan status ke belum lengkap.
async fn perbarui_pasien(mut pasien: Pasien, data: Pendaftaran) -> laravel::Result<Pasien> {
    // Nilai yang dikirim kosong mempertahankan nilai lama.
    let atau = |baru: Option<String>, lama: &Option<String>| baru.or_else(|| lama.clone());
    let telepon = atau(data.telepon.clone(), &pasien.telepon);
    let alamat = atau(data.alamat.clone(), &pasien.alamat);
    let goldar_id = data.goldar_id.or(pasien.goldar_id);
    let pernikahan_id = data.pernikahan_id.or(pasien.pernikahan_id);
    let foto = data.foto.clone().or_else(|| pasien.foto.clone());

    let mut wajib = DataWajib::from(&pasien);
    wajib.tanggal_lahir = Some(data.tanggal_lahir);
    wajib.alamat = alamat.clone();
    wajib.kelamin_id = Some(data.kelamin_id);
    wajib.goldar_id = goldar_id;
    wajib.pernikahan_id = pernikahan_id;
    wajib.telepon = telepon.clone();
    let status = Verifikasi::menurut(domain::data_lengkap(&wajib));

    pasien
        .update()
        .user_input(Some(data.oleh))
        .nama(data.nama)
        .nik(data.nik)
        .no_bpjs(data.no_bpjs)
        .tanggal_lahir(Some(data.tanggal_lahir))
        .kelamin_id(Some(data.kelamin_id))
        .telepon(telepon)
        .alamat(alamat)
        .goldar_id(goldar_id)
        .pernikahan_id(pernikahan_id)
        .foto(foto)
        .verifikasi(Some(status.nilai()))
        .await?;

    Ok(pasien)
}
