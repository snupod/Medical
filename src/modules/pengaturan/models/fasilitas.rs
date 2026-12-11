use std::str::FromStr;

use laravel::model::{BelongsToMany, join_row, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::Modul;

/// Tingkat fasilitas yang ditangani satu instalasi. Satu instalasi hanya menjalankan satu jenis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum JenisFasilitas {
    /// Layanan dasar, tanpa rawat inap dan bedah.
    Pratam,
    /// Layanan rujukan, masih tanpa rawat inap dan bedah.
    Utama,
    /// Termasuk rawat inap, bedah, obstetri, dan INA-CBG.
    RumahSakit,
    /// Kuratif dasar plus program kesehatan masyarakat.
    Puskesmas,
    /// Kunjungan ringan satu dokter atau bidan, tanpa program wilayah.
    Mandiri,
}

impl JenisFasilitas {
    /// Seluruh jenis, berurutan seperti didefinisikan.
    pub const SEMUA: &'static [Self] = &[
        Self::Pratam,
        Self::Utama,
        Self::RumahSakit,
        Self::Puskesmas,
        Self::Mandiri,
    ];

    /// Nama jenis yang ditampilkan.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pratam => "Klinik Pratam",
            Self::Utama => "Klinik Utama",
            Self::RumahSakit => "Rumah Sakit",
            Self::Puskesmas => "Puskesmas",
            Self::Mandiri => "Praktik Mandiri",
        }
    }

    /// Kode instalasi jenis ini: nilai `KODE_FASILITAS` dan kolom `kode` pada fasilitas.
    pub const fn kode(self) -> &'static str {
        match self {
            Self::Pratam => "PRATAM",
            Self::Utama => "UTAMA",
            Self::RumahSakit => "RS",
            Self::Puskesmas => "PUSKESMAS",
            Self::Mandiri => "MANDIRI",
        }
    }

    /// Modul rawat inap hanya boleh aktif di rumah sakit.
    pub const fn mendukung_inap(self) -> bool {
        matches!(self, Self::RumahSakit)
    }
}

/// Membaca jenis dari kode instalasinya, tanpa memedulikan huruf besar-kecil.
impl FromStr for JenisFasilitas {
    type Err = String;

    fn from_str(kode: &str) -> Result<Self, Self::Err> {
        Self::SEMUA
            .iter()
            .copied()
            .find(|jenis| jenis.kode().eq_ignore_ascii_case(kode.trim()))
            .ok_or_else(|| format!("kode fasilitas tak dikenal: `{kode}`"))
    }
}

/// Satu baris pemasangan modul pada fasilitas (tabel `setting_fasilitas_modul`).
#[join_row(table = "setting_fasilitas_modul")]
pub struct PemasanganModul {
    pub aktif: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[model]
pub struct SettingFasilitas {
    pub id: i64,
    pub kode: String,
    pub nama: String,
    pub jenis: JenisFasilitas,
    pub alamat: Option<String>,
    pub telepon: Option<String>,
    pub email: Option<String>,
    pub website: Option<String>,
    pub nib: Option<String>,
    pub kode_kemenkes: Option<String>,
    /// Kapan fasilitas ini ditetapkan aktif; kosong berarti tidak aktif.
    pub aktif: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    /// Modul yang diaktifkan pada fasilitas ini.
    #[belongs_to_many(
        foreign_join_key = "setting_fasilitas_id",
        related_join_key = "modul_id",
        filter = PemasanganModul::aktif.eq(true),
    )]
    pub modul_aktif: BelongsToMany<Modul, PemasanganModul>,
}
