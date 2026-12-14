//! Aksi pengaturan: memuat lewat model, menegakkan izin, dan menyimpan perubahan.

use laravel::db::values;
use laravel::http::UploadedFile;
use laravel::model::create;
use laravel::validation::invalid;

use crate::modules::akses::periksa_izin;

use super::domain::Toggle;
use super::{ExternalDatabase, SetBpjs, SetSehat, WebSetting};

/// Keadaan tiga tombol alih layanan luar.
#[derive(serde::Serialize, PartialEq, Eq, Debug)]
pub struct KeadaanToggle {
    pub is_bpjs_active: bool,
    pub is_satusehat_active: bool,
    pub is_gudangutama_active: bool,
}

/// Keadaan tombol bila pengaturan belum pernah diisi (R-12: pembaca tahan baris kosong).
fn bawaan_toggle() -> KeadaanToggle {
    KeadaanToggle {
        is_bpjs_active: true,
        is_satusehat_active: true,
        is_gudangutama_active: true,
    }
}

/// Simpan identitas aplikasi pada satu baris `web_settings`, membuatnya bila belum ada.
/// Berkas gambar profil ditangani proses tersendiri (`pengaturan_gambar_profil`).
pub async fn simpan_identitas(pengguna_id: i64, input: &Identitas) -> laravel::Result<WebSetting> {
    periksa_izin(pengguna_id, "settings.update").await?;

    if let Some(mut pengaturan) = WebSetting::query().order_by(WebSetting::id).first().await? {
        pengaturan
            .update_values(values! {
                "nama": Some(input.nama.clone()),
                "alamat": Some(input.alamat.clone()),
                "kode_klinik": Some(input.kode_klinik.clone()),
                "kode_group_klinik": input.kode_group_klinik.clone(),
                "no_telp": input.no_telp.clone(),
                "video_youtube": input.video_youtube.clone(),
            })
            .await?;

        pengaturan.nama = Some(input.nama.clone());
        pengaturan.alamat = Some(input.alamat.clone());
        pengaturan.kode_klinik = Some(input.kode_klinik.clone());
        pengaturan.kode_group_klinik = input.kode_group_klinik.clone();
        pengaturan.no_telp = input.no_telp.clone();
        pengaturan.video_youtube = input.video_youtube.clone();

        return Ok(pengaturan);
    }

    create!(WebSetting {
        nama: Some(input.nama.clone()),
        alamat: Some(input.alamat.clone()),
        kode_klinik: Some(input.kode_klinik.clone()),
        kode_group_klinik: input.kode_group_klinik.clone(),
        no_telp: input.no_telp.clone(),
        video_youtube: input.video_youtube.clone(),
    })
    .await
}

/// Buat atau putar token monitor publik pada satu baris `web_settings`; token lama langsung
/// tidak berlaku. Sistem yang menghasilkan — tidak statik dan bisa diganti dari Pengaturan.
pub async fn buat_token_monitor(pengguna_id: i64) -> laravel::Result<String> {
    periksa_izin(pengguna_id, "settings.update").await?;

    let token = format!(
        "monitor-{}",
        laravel::str::uuid().to_string().replace('-', "")
    );

    if let Some(mut pengaturan) = WebSetting::query().order_by(WebSetting::id).first().await? {
        pengaturan
            .update_values(values! { "token_monitor": Some(token.clone()) })
            .await?;
        return Ok(token);
    }

    create!(WebSetting {
        token_monitor: Some(token.clone()),
    })
    .await?;

    Ok(token)
}

/// Keadaan tiga tombol alih; bawaan `true` sebelum pengaturan pernah diisi (R-12).
pub async fn keadaan_toggle(pengguna_id: i64) -> laravel::Result<KeadaanToggle> {
    periksa_izin(pengguna_id, "settings.view").await?;

    let Some(pengaturan) = WebSetting::query().order_by(WebSetting::id).first().await? else {
        return Ok(bawaan_toggle());
    };

    Ok(KeadaanToggle {
        is_bpjs_active: pengaturan.is_bpjs_active,
        is_satusehat_active: pengaturan.is_satusehat_active,
        is_gudangutama_active: pengaturan.is_gudangutama_active,
    })
}

/// Alihkan tombol layanan luar, lengkap dengan aturan ikutannya: menyalakan gudang utama
/// memutus pemilihan database eksternal lain.
pub async fn alihkan_toggle(
    pengguna_id: i64,
    kode: &str,
    nilai: bool,
    bahasa: crate::kernel::bahasa::Bahasa,
) -> laravel::Result<KeadaanToggle> {
    periksa_izin(pengguna_id, "settings.update").await?;

    let Some(toggle) = Toggle::dari_kode(kode) else {
        let pesan = match bahasa {
            crate::kernel::bahasa::Bahasa::Id => format!("Tombol `{kode}` tidak dikenal."),
            crate::kernel::bahasa::Bahasa::En => format!("Unknown toggle `{kode}`."),
        };
        invalid!(toggle_type => pesan);
    };

    // `update!` dan builder hanya menulis kolom yang berubah dari nilai model di memori, jadi
    // jangan mengubah field model sebelum memanggilnya (catatan #007 dan #009).
    let (mut pengaturan, baru) = match WebSetting::query().order_by(WebSetting::id).first().await? {
        Some(pengaturan) => (pengaturan, false),
        None => (create!(WebSetting {}).await?, true),
    };

    let tersimpan = match toggle {
        Toggle::Bpjs => pengaturan.is_bpjs_active,
        Toggle::Satusehat => pengaturan.is_satusehat_active,
        Toggle::GudangUtama => pengaturan.is_gudangutama_active,
    };
    // Baris yang baru dibuat dianggap mati sebelumnya, padanan `null == 0` implementasi lama.
    let putus = toggle.memutus_database_eksternal(if baru { false } else { tersimpan }, nilai);

    match toggle {
        Toggle::Bpjs => pengaturan.update_values(values! { is_bpjs_active: nilai }).await?,
        Toggle::Satusehat => pengaturan.update_values(values! { is_satusehat_active: nilai }).await?,
        Toggle::GudangUtama => {
            pengaturan
                .update_values(values! { is_gudangutama_active: nilai })
                .await?
        }
    };

    if putus {
        laravel::db::table("external_databases")
            .filter(laravel::db::col("active").eq(1))
            .update(values! { active: false })
            .await?;
    }

    Ok(KeadaanToggle {
        is_bpjs_active: pengaturan.is_bpjs_active,
        is_satusehat_active: pengaturan.is_satusehat_active,
        is_gudangutama_active: pengaturan.is_gudangutama_active,
    })
}

/// Masukan identitas aplikasi, sesuai validasi `update` aplikasi lama.
#[laravel::input]
#[validate(anyone)]
pub struct Identitas {
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(required)]
    pub alamat: String,
    #[validate(required)]
    pub kode_klinik: String,
    pub kode_group_klinik: Option<String>,
    #[validate(max_length(20))]
    pub no_telp: Option<String>,
    #[validate(max_length(500))]
    pub video_youtube: Option<String>,
    /// Logo aplikasi yang opsional; disimpan proses `pengaturan_gambar_profil`.
    #[validate(image, max_kilobytes(2048))]
    pub profile_image: Option<UploadedFile>,
}

/// Kredensial layanan luar untuk halaman pengaturan: pengaturan, BPJS, Satu Sehat, dan
/// database eksternal (dijaga `settings.view`).
pub async fn baca_kredensial(
    pengguna_id: i64,
) -> laravel::Result<(
    Option<WebSetting>,
    Option<SetBpjs>,
    Option<SetSehat>,
    Vec<ExternalDatabase>,
)> {
    periksa_izin(pengguna_id, "settings.view").await?;

    let pengaturan = WebSetting::query().order_by(WebSetting::id).first().await?;
    let bpjs = SetBpjs::query().order_by(SetBpjs::id).first().await?;
    let sehat = SetSehat::query().order_by(SetSehat::id).first().await?;
    let luar = ExternalDatabase::query().order_by(ExternalDatabase::id).get().await?;

    Ok((pengaturan, bpjs, sehat, luar))
}

/// Simpan kredensial BPJS pada satu baris `set_bpjs`, membuatnya bila belum ada. Nama field
/// yang dikirim frontend lama tetap kapital; kolomnya huruf kecil (lihat `PERUBAHAN`).
pub async fn simpan_bpjs(pengguna_id: i64, input: &Bpjs) -> laravel::Result<SetBpjs> {
    periksa_izin(pengguna_id, "settings.update").await?;

    let isi = values! {
        kpfk: input.kpfk.clone(),
        consid: input.consid.clone(),
        username: input.username.clone(),
        password: input.password.clone(),
        secret_key: input.secret_key.clone(),
        user_key: input.user_key.clone(),
        user_mjkn: input.user_mjkn.clone(),
        password_mjkn: input.password_mjkn.clone(),
        kedeputian_wilayah: input.kedeputian_wilayah.clone(),
        kantor_cabang: input.kantor_cabang.clone(),
    };

    if let Some(mut lama) = SetBpjs::query().order_by(SetBpjs::id).first().await? {
        lama.update_values(isi).await?;
        return Ok(lama);
    }

    create!(SetBpjs {
        kpfk: input.kpfk.clone(),
        consid: input.consid.clone(),
        username: input.username.clone(),
        password: input.password.clone(),
        secret_key: input.secret_key.clone(),
        user_key: input.user_key.clone(),
        user_mjkn: input.user_mjkn.clone(),
        password_mjkn: input.password_mjkn.clone(),
        kedeputian_wilayah: input.kedeputian_wilayah.clone(),
        kantor_cabang: input.kantor_cabang.clone(),
    })
    .await
}

/// Simpan kredensial Satu Sehat pada satu baris `set_sehats`.
pub async fn simpan_sehat(pengguna_id: i64, input: &Sehat) -> laravel::Result<SetSehat> {
    periksa_izin(pengguna_id, "settings.update").await?;

    let isi = values! {
        org_id: input.org_id.clone(),
        client_id: input.client_id.clone(),
        client_secret: input.client_secret.clone(),
    };

    if let Some(mut lama) = SetSehat::query().order_by(SetSehat::id).first().await? {
        lama.update_values(isi).await?;
        return Ok(lama);
    }

    create!(SetSehat {
        org_id: input.org_id.clone(),
        client_id: input.client_id.clone(),
        client_secret: input.client_secret.clone(),
    })
    .await
}

/// Pilih database eksternal yang aktif menurut nama database-nya: yang lain dimatikan.
pub async fn pilih_gudang_utama(pengguna_id: i64, database: &str) -> laravel::Result<()> {
    periksa_izin(pengguna_id, "settings.update").await?;

    laravel::db::table("external_databases")
        .update(values! { active: false })
        .await?;
    laravel::db::table("external_databases")
        .filter(laravel::db::col("database").eq(database))
        .update(values! { active: true })
        .await?;

    Ok(())
}

/// Matikan seluruh database eksternal.
pub async fn atur_ulang_gudang_utama(pengguna_id: i64) -> laravel::Result<()> {
    periksa_izin(pengguna_id, "settings.update").await?;

    laravel::db::table("external_databases")
        .update(values! { active: false })
        .await?;

    Ok(())
}

/// Simpan gambar profil baru ke disk `setting` dan catat namanya di `web_settings`;
/// gambar lama dihapus.
pub async fn simpan_gambar_profil(
    pengguna_id: i64,
    berkas: &UploadedFile,
    bahasa: crate::kernel::bahasa::Bahasa,
) -> laravel::Result<String> {
    use laravel::storage;

    periksa_izin(pengguna_id, "settings.update").await?;

    let Some(ekstensi) = berkas.extension() else {
        invalid!(profile_image => bahasa.pilih("Tipe berkas tidak dikenal.", "Unrecognized file type."));
    };

    let nama = format!("profil-{}.{ekstensi}", laravel::str::Ulid::new());
    let disk = storage::disk("setting")?;
    disk.put(&nama, berkas.bytes().await?).await?;

    let mut pengaturan = match WebSetting::query().order_by(WebSetting::id).first().await? {
        Some(pengaturan) => pengaturan,
        None => create!(WebSetting {}).await?,
    };
    let lama = pengaturan.profile_image.clone();

    pengaturan
        .update_values(values! { "profile_image": Some(nama.clone()) })
        .await?;
    if let Some(lama) = lama {
        disk.delete(&lama).await?;
    }

    Ok(nama)
}

/// Masukan kredensial BPJS: nama field kapital mengikuti frontend lama.
#[laravel::input]
#[validate(anyone)]
pub struct Bpjs {
    #[serde(rename = "KPFK")]
    #[validate(required)]
    pub kpfk: String,
    #[serde(rename = "CONSID")]
    #[validate(required)]
    pub consid: String,
    #[serde(rename = "USERNAME")]
    #[validate(required)]
    pub username: String,
    #[serde(rename = "PASSWORD")]
    #[validate(required)]
    pub password: String,
    #[serde(rename = "SECRET_KEY")]
    #[validate(required)]
    pub secret_key: String,
    #[serde(rename = "USER_KEY")]
    #[validate(required)]
    pub user_key: String,
    #[serde(rename = "user_mjkn")]
    pub user_mjkn: Option<String>,
    #[serde(rename = "password_mjkn")]
    pub password_mjkn: Option<String>,
    #[serde(rename = "kedeputian_wilayah")]
    pub kedeputian_wilayah: Option<String>,
    #[serde(rename = "kantor_cabang")]
    pub kantor_cabang: Option<String>,
}

/// Masukan kredensial Satu Sehat.
#[laravel::input]
#[validate(anyone)]
pub struct Sehat {
    #[validate(required)]
    pub org_id: String,
    #[validate(required)]
    pub client_id: String,
    #[validate(required)]
    pub client_secret: String,
}

/// Masukan pilihan gudang utama.
#[laravel::input]
#[validate(anyone)]
pub struct GudangUtama {
    #[validate(required)]
    pub gudang_utama_id: String,
}
