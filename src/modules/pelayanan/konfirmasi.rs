//! Konfirmasi berkas pasca permintaan (perilaku `storeKonfirmasi` dan `getFiles`): satu baris
//! konfirmasi per kunjungan dan berkas-berkasnya pada disk `public` folder `konfirmasi_soap`,
//! disajikan lewat `/storage/`.

use laravel::http::UploadedFile;
use laravel::model::create;
use serde::Serialize;

use crate::kernel::pelaku::Pelaku;

use super::models::{SoapKonfirmasi, SoapKonfirmasiFile};

/// Masukan konfirmasi berkas; setiap berkas disertai keterangannya.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanSimpan {
    #[validate(required)]
    pub nomor_rm: String,
    #[validate(required)]
    pub nama: String,
    pub seks: Option<String>,
    pub penjamin: Option<String>,
    pub tanggal_lahir: Option<String>,
    pub umur: Option<String>,
    pub keterangan: Option<String>,
    #[validate(max_items(10))]
    pub files: Option<Vec<ItemBerkas>>,
}

/// Satu berkas konfirmasi dari halaman.
#[laravel::input]
pub struct ItemBerkas {
    pub file: Option<UploadedFile>,
    pub description: Option<String>,
}

/// Satu berkas yang tersaji ke halaman.
#[derive(Serialize)]
pub struct BerkasTersaji {
    pub id: i64,
    pub original_name: String,
    pub url: String,
    pub mime_type: Option<String>,
    pub size_kb: Option<i64>,
    pub description: Option<String>,
}

/// Simpan konfirmasi `no_rawat` beserta berkasnya (upsert konfirmasi, berkas ditambahkan).
pub async fn simpan(no_rawat: &str, input: MasukanSimpan, oleh: &Pelaku) -> laravel::Result<SoapKonfirmasi> {
    let konfirmasi = SoapKonfirmasi::update_or_create(
        SoapKonfirmasi::no_rawat.eq(no_rawat),
        create!(SoapKonfirmasi {
            user_input: Some(oleh.nama.clone()),
            nomor_rm: input.nomor_rm.clone(),
            nama: input.nama.clone(),
            no_rawat: no_rawat.to_owned(),
            seks: input.seks.clone(),
            penjamin: input.penjamin.clone(),
            tanggal_lahir: input.tanggal_lahir.clone(),
            umur: input.umur.clone(),
            keterangan: input.keterangan.clone(),
            ..
        }),
    )
    .await?;

    for item in input.files.iter().flatten() {
        let Some(berkas) = item.file.as_ref() else { continue };
        let jalur = simpan_berkas(berkas).await?;
        create!(SoapKonfirmasiFile {
            konfirmasi_id: konfirmasi.id,
            original_name: berkas.client_name().to_owned(),
            stored_path: jalur,
            mime_type: berkas.client_content_type().map(str::to_owned),
            size_kb: Some((berkas.size() / 1024) as i64),
            description: item.description.clone(),
        })
        .await?;
    }

    Ok(konfirmasi)
}

/// Daftar berkas konfirmasi `no_rawat`; kosong bila belum ada.
pub async fn berkas(no_rawat: &str) -> laravel::Result<Vec<BerkasTersaji>> {
    let Some(konfirmasi) = SoapKonfirmasi::query()
        .filter(SoapKonfirmasi::no_rawat.eq(no_rawat))
        .first()
        .await?
    else {
        return Ok(Vec::new());
    };
    let daftar = SoapKonfirmasiFile::query()
        .filter(SoapKonfirmasiFile::konfirmasi_id.eq(konfirmasi.id))
        .get()
        .await?;
    let disk = laravel::storage::disk("public")?;

    let mut hasil = Vec::new();
    for berkas in daftar {
        hasil.push(BerkasTersaji {
            id: berkas.id,
            original_name: berkas.original_name.clone(),
            url: disk.url(&berkas.stored_path).await?,
            mime_type: berkas.mime_type.clone(),
            size_kb: berkas.size_kb,
            description: berkas.description.clone(),
        });
    }
    Ok(hasil)
}

/// Simpan satu berkas pada disk `public` di bawah `konfirmasi_soap/` dan kembalikan jalurnya
/// (tanpa awalan `public/`, seperti lama). Ekstensinya dari nama asli berkasnya.
async fn simpan_berkas(berkas: &UploadedFile) -> laravel::Result<String> {
    let nama_asli = berkas.client_name();
    let ekstensi = nama_asli
        .rsplit('.')
        .next()
        .filter(|e| *e != nama_asli)
        .unwrap_or("bin")
        .to_lowercase();
    let nama = format!("konfirmasi_soap/konfirmasi_{}.{}", laravel::str::uuid(), ekstensi);

    laravel::storage::disk("public")?
        .put(&nama, berkas.bytes().await?)
        .await?;

    Ok(nama)
}
