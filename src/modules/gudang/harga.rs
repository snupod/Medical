//! Aksi pengaturan harga jual klinik dan gudang utama (`Setting_Harga_Jual_Controller`
//! dan `Setting_Harga_Jual_Utama_Controller` aplikasi lama, tanpa bagian HTTP ke instalasi
//! luar yang dipindahkan ke `api_gudang.rs`).

use laravel::db::values;
use laravel::inertia::{self, Page, Props, props};
use laravel::model::create;
use serde_json::json;

use crate::adaptor::galat::ke_galat_framework;
use crate::kernel::galat::{Galat, JenisGalat};

use super::models::{DaftarHargaJual, DaftarHargaJualKlinik, SettingHargaJual, SettingHargaJualUtama};

/// Masukan pengaturan harga jual klinik; angka lama dikirim sebagai teks bersimbol.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanHargaKlinik {
    #[validate(required)]
    pub harga_jual_1: String,
    #[validate(required)]
    pub harga_jual_2: String,
    #[validate(required)]
    pub harga_jual_3: String,
    #[validate(required)]
    pub embalase_poin: String,
    pub setting_waktu: Option<String>,
    pub satuan_waktu: Option<String>,
}

/// Masukan pengaturan harga jual gudang utama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanHargaUtama {
    #[validate(required)]
    pub harga_jual_1: String,
    #[validate(required)]
    pub harga_jual_2: String,
    #[validate(required)]
    pub harga_jual_3: String,
    pub setting_waktu: Option<String>,
    pub satuan_waktu: Option<String>,
}

/// Masukan ubah riwayat harga jual (halaman daftar harga jual).
#[laravel::input]
#[validate(anyone)]
pub struct MasukanRiwayatHarga {
    #[validate(max_length(255))]
    pub kode_obat_alkes: Option<String>,
    #[validate(required, max_length(255))]
    pub nama_obat_alkes: String,
    #[validate(required)]
    pub harga_dasar: String,
    #[validate(required)]
    pub harga_jual_1: String,
    pub harga_jual_2: Option<String>,
    pub harga_jual_3: Option<String>,
    pub diskon: Option<String>,
    pub ppn: Option<String>,
    #[validate(required)]
    pub tanggal_obat_masuk: String,
}

/// Halaman daftar harga jual gudang utama.
pub async fn halaman_utama() -> laravel::Result<Page> {
    let daftar_harga_juals = DaftarHargaJual::query()
        .order_by(DaftarHargaJual::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "module/master/gudang/daftar-harga-jual/index",
        prop_satu("daftarHargaJuals", &daftar_harga_juals)?,
    ))
}

/// Halaman daftar harga jual klinik.
pub async fn halaman_klinik() -> laravel::Result<Page> {
    let kliniks = DaftarHargaJualKlinik::query()
        .order_by(DaftarHargaJualKlinik::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "module/master/gudang/daftar-harga-jual-klinik/index",
        prop_satu("daftarHargaJualKliniks", &kliniks)?,
    ))
}

/// JSON pengaturan harga jual klinik dan utama untuk dialog (rute lama
/// `/api/setting-harga-jual/get-settings`).
pub async fn pengaturan() -> laravel::Result<serde_json::Value> {
    let klinik = SettingHargaJual::query().first().await?;
    let utama = SettingHargaJualUtama::query().first().await?;

    Ok(json!({
        "success": true,
        "settingHargaJual": serde_json::to_value(klinik).expect("pengaturan terserialisasi"),
        "settingHargaJualUtama": serde_json::to_value(utama).expect("pengaturan terserialisasi"),
    }))
}

/// Simpan (tepatnya: perbarui satu-satunya) pengaturan harga jual klinik.
pub async fn simpan_harga_klinik(_pengguna_id: i64, masukan: MasukanHargaKlinik) -> laravel::Result<()> {
    let satu = SettingHargaJual::query().first().await?;

    if let Some(mut saat_ini) = satu {
        saat_ini
            .update_values(values! {
                harga_jual_1: bersih_angka(&masukan.harga_jual_1),
                harga_jual_2: bersih_angka(&masukan.harga_jual_2),
                harga_jual_3: bersih_angka(&masukan.harga_jual_3),
                embalase_poin: bersih_angka(&masukan.embalase_poin),
                setting_waktu: masukan.setting_waktu,
                satuan_waktu: masukan.satuan_waktu,
            })
            .await?;
    } else {
        create!(SettingHargaJual {
            harga_jual_1: bersih_angka(&masukan.harga_jual_1),
            harga_jual_2: bersih_angka(&masukan.harga_jual_2),
            harga_jual_3: bersih_angka(&masukan.harga_jual_3),
            embalase_poin: bersih_angka(&masukan.embalase_poin),
            setting_waktu: masukan.setting_waktu.clone(),
            satuan_waktu: masukan.satuan_waktu.clone(),
        })
        .await?;
    }

    Ok(())
}

/// Simpan pengaturan harga jual gudang utama; seluruh nilainya dibersihkan dari simbol.
pub async fn simpan_harga_utama(_pengguna_id: i64, masukan: MasukanHargaUtama) -> laravel::Result<()> {
    let satu = SettingHargaJualUtama::query().first().await?;

    if let Some(mut saat_ini) = satu {
        saat_ini
            .update_values(values! {
                harga_jual_1: bersih_angka(&masukan.harga_jual_1),
                harga_jual_2: bersih_angka(&masukan.harga_jual_2),
                harga_jual_3: bersih_angka(&masukan.harga_jual_3),
                setting_waktu: masukan.setting_waktu,
                satuan_waktu: masukan.satuan_waktu,
            })
            .await?;
    } else {
        create!(SettingHargaJualUtama {
            harga_jual_1: bersih_angka(&masukan.harga_jual_1),
            harga_jual_2: bersih_angka(&masukan.harga_jual_2),
            harga_jual_3: bersih_angka(&masukan.harga_jual_3),
            setting_waktu: masukan.setting_waktu.clone(),
            satuan_waktu: masukan.satuan_waktu.clone(),
        })
        .await?;
    }

    Ok(())
}

/// Ubah satu-satunya pengaturan harga jual utama lewat modal.
pub async fn ubah_harga_utama(masukan: MasukanHargaUtama) -> laravel::Result<()> {
    let Some(mut saat_ini) = SettingHargaJualUtama::query().first().await? else {
        return Err(ke_galat_framework(Galat::baru(
            JenisGalat::TidakAda,
            "Setting Harga Jual Utama tidak ditemukan.",
        )));
    };

    saat_ini
        .update_values(values! {
            harga_jual_1: bersih_angka(&masukan.harga_jual_1),
            harga_jual_2: bersih_angka(&masukan.harga_jual_2),
            harga_jual_3: bersih_angka(&masukan.harga_jual_3),
            setting_waktu: masukan.setting_waktu,
            satuan_waktu: masukan.satuan_waktu,
        })
        .await?;

    Ok(())
}

/// Hapus satu-satunya pengaturan harga jual utama.
pub async fn hapus_harga_utama() -> laravel::Result<()> {
    if let Some(saat_ini) = SettingHargaJualUtama::query().first().await? {
        saat_ini.delete().await?;
    }

    Ok(())
}

/// Sinkron harga jual klinik dari gudang utama aktif; embalase klinik dipertahankan.
pub async fn sinkron_dari_utama() -> laravel::Result<serde_json::Value> {
    let Some(utama) = SettingHargaJualUtama::query().first().await? else {
        return Ok(json!({
            "success": false,
            "message": "Setting Harga Jual Utama belum ada. Silakan atur terlebih dahulu di Gudang Utama.",
        }));
    };

    if let Some(mut klinik) = SettingHargaJual::query().first().await? {
        klinik
            .update_values(values! {
                harga_jual_1: utama.harga_jual_1.clone(),
                harga_jual_2: utama.harga_jual_2.clone(),
                harga_jual_3: utama.harga_jual_3.clone(),
                setting_waktu: utama.setting_waktu.clone(),
                satuan_waktu: utama.satuan_waktu.clone(),
            })
            .await?;
    } else {
        create!(SettingHargaJual {
            harga_jual_1: utama.harga_jual_1.clone(),
            harga_jual_2: utama.harga_jual_2.clone(),
            harga_jual_3: utama.harga_jual_3.clone(),
            embalase_poin: "0".to_owned(),
            setting_waktu: utama.setting_waktu.clone(),
            satuan_waktu: utama.satuan_waktu.clone(),
        })
        .await?;
    }

    let klinik = SettingHargaJual::query().first().await?;

    Ok(json!({
        "success": true,
        "message": "Data harga jual berhasil disinkronkan dari Gudang Utama",
        "settingHargaJual": serde_json::to_value(klinik).expect("pengaturan terserialisasi"),
        "settingHargaJualUtama": serde_json::to_value(utama).expect("pengaturan terserialisasi"),
    }))
}

/// Tambah satu baris riwayat harga jual (halaman daftar harga jual).
pub async fn tambah_harga_jual(masukan: MasukanRiwayatHarga) -> laravel::Result<()> {
    create!(DaftarHargaJual {
        kode_obat_alkes: masukan.kode_obat_alkes.unwrap_or_default(),
        nama_obat_alkes: masukan.nama_obat_alkes,
        harga_dasar: masukan.harga_dasar,
        harga_jual_1: Some(masukan.harga_jual_1),
        harga_jual_2: masukan.harga_jual_2.clone().unwrap_or_default(),
        harga_jual_3: masukan.harga_jual_3.clone().unwrap_or_default(),
        diskon: masukan.diskon.unwrap_or_default(),
        ppn: masukan.ppn.unwrap_or_default(),
        tanggal_obat_masuk: masukan.tanggal_obat_masuk,
        jenis: "utama".to_owned(),
    })
    .await?;

    Ok(())
}

/// Tambah satu baris riwayat harga jual klinik.
pub async fn tambah_harga_jual_klinik(masukan: MasukanRiwayatHarga) -> laravel::Result<()> {
    create!(DaftarHargaJualKlinik {
        kode_obat_alkes: masukan.kode_obat_alkes.unwrap_or_default(),
        nama_obat_alkes: masukan.nama_obat_alkes,
        harga_dasar: masukan.harga_dasar,
        harga_jual_1: Some(masukan.harga_jual_1),
        harga_jual_2: masukan.harga_jual_2.clone().unwrap_or_default(),
        harga_jual_3: masukan.harga_jual_3.clone().unwrap_or_default(),
        diskon: masukan.diskon.unwrap_or_default(),
        ppn: masukan.ppn.unwrap_or_default(),
        tanggal_obat_masuk: masukan.tanggal_obat_masuk,
        jenis: "klinik".to_owned(),
    })
    .await?;

    Ok(())
}

/// Ubah satu baris riwayat harga jual (halaman daftar harga jual).
pub async fn ubah_harga_jual(id: i64, masukan: MasukanRiwayatHarga) -> laravel::Result<()> {
    let mut baris = DaftarHargaJual::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    baris
        .update_values(values! {
            kode_obat_alkes: masukan.kode_obat_alkes.unwrap_or_default(),
            nama_obat_alkes: masukan.nama_obat_alkes,
            harga_dasar: masukan.harga_dasar,
            harga_jual_1: masukan.harga_jual_1,
            harga_jual_2: masukan.harga_jual_2.clone().unwrap_or_default(),
            harga_jual_3: masukan.harga_jual_3.clone().unwrap_or_default(),
            diskon: masukan.diskon.unwrap_or_default(),
            ppn: masukan.ppn.unwrap_or_default(),
            tanggal_obat_masuk: masukan.tanggal_obat_masuk,
        })
        .await?;

    Ok(())
}

/// Hapus satu baris riwayat harga jual.
pub async fn hapus_harga_jual(id: i64) -> laravel::Result<()> {
    DaftarHargaJual::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(())
}

/// Ubah satu baris riwayat harga jual klinik.
pub async fn ubah_harga_jual_klinik(id: i64, masukan: MasukanRiwayatHarga) -> laravel::Result<()> {
    let mut baris = DaftarHargaJualKlinik::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    baris
        .update_values(values! {
            nama_obat_alkes: masukan.nama_obat_alkes,
            harga_dasar: masukan.harga_dasar,
            harga_jual_1: masukan.harga_jual_1,
            harga_jual_2: masukan.harga_jual_2.clone().unwrap_or_default(),
            harga_jual_3: masukan.harga_jual_3.clone().unwrap_or_default(),
            diskon: masukan.diskon.unwrap_or_default(),
            ppn: masukan.ppn.unwrap_or_default(),
            tanggal_obat_masuk: masukan.tanggal_obat_masuk,
        })
        .await?;

    Ok(())
}

/// Hapus satu baris riwayat harga jual klinik.
pub async fn hapus_harga_jual_klinik(id: i64) -> laravel::Result<()> {
    DaftarHargaJualKlinik::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(())
}

/// Harga dasar maksimum satu barang pada jendela waktu pengaturan utama
/// (rute lama `/api/daftar-permintaan-barang/get-harga-dasar/{kode}`).
pub async fn harga_dasar_tertinggi(kode: &str) -> laravel::Result<serde_json::Value> {
    let sekarang = super::pengaturan_gudang::hari_ini();
    let mulai = jendela_mulai(sekarang).await;

    let harga: Option<String> = DaftarHargaJual::query()
        .filter(DaftarHargaJual::kode_obat_alkes.eq(kode))
        .filter(DaftarHargaJual::jenis.eq("utama"))
        .filter(DaftarHargaJual::tanggal_obat_masuk.ge(mulai.to_string()))
        .filter(DaftarHargaJual::tanggal_obat_masuk.le(sekarang.to_string()))
        .order_by(DaftarHargaJual::harga_dasar.desc())
        .first()
        .await?
        .map(|b| b.harga_dasar);

    Ok(json!({ "success": true, "harga_dasar": harga }))
}

/// Awal jendela waktu harga dasar: pengaturan utama menentukan panjangnya; tanpa
/// pengaturan, tiga bulan terakhir seperti lama.
async fn jendela_mulai(sekarang: jiff::civil::Date) -> jiff::civil::Date {
    let (jumlah, satuan) = SettingHargaJualUtama::query()
        .first()
        .await
        .ok()
        .flatten()
        .map(|s| {
            (
                s.setting_waktu.and_then(|t| t.parse::<i64>().ok()).unwrap_or(0),
                s.satuan_waktu.unwrap_or_default().to_lowercase(),
            )
        })
        .unwrap_or((0, String::new()));

    match (jumlah > 0, satuan.as_str()) {
        (true, "minggu") => sekarang - jiff::Span::new().weeks(jumlah),
        (true, "bulan") => sekarang - jiff::Span::new().months(jumlah),
        (true, "tahun") => sekarang - jiff::Span::new().years(jumlah),
        _ => sekarang - jiff::Span::new().months(3),
    }
}

/// Prop satu daftar model.
fn prop_satu<T: serde::Serialize>(nama: &str, baris: &[T]) -> laravel::Result<Props> {
    let mut props = props! {};
    props.insert(
        nama.to_owned(),
        serde_json::to_value(baris).map_err(|e| laravel::Error::msg(e.to_string()))?,
    );

    Ok(props)
}

/// Buang semua selain angka dan titik, seperti `preg_replace('/[^\d]/', ...)` lama.
fn bersih_angka(teks: &str) -> String {
    teks.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect()
}
