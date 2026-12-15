//! Logika murni modul `rawat_inap`: cara keluar pasien dan pesan galat domainnya.
//! Tidak menyentuh framework maupun database.

use crate::kernel::galat::Galat;

/// Cara pasien rawat inap keluar dari rumah sakit. Nilai `meninggal` sengaja terpisah dari
/// `belum_sembuh` agar angka kematian (RL 4a dan BTO) tidak tercampur pasien pulang biasa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaraKeluar {
    Sembuh,
    Membaik,
    BelumSembuh,
    Rujuk,
    PulangAtasPermintaanSendiri,
    Meninggal,
}

impl CaraKeluar {
    /// Nilai yang tersimpan di database, sama dengan aplikasi lama.
    pub fn nilai(self) -> &'static str {
        match self {
            Self::Sembuh => "sembuh",
            Self::Membaik => "membaik",
            Self::BelumSembuh => "belum_sembuh",
            Self::Rujuk => "rujuk",
            Self::PulangAtasPermintaanSendiri => "pulang_atas_permintaan_sendiri",
            Self::Meninggal => "meninggal",
        }
    }

    /// Nama yang tampil di layar.
    pub fn label(self) -> &'static str {
        match self {
            Self::Sembuh => "Sembuh",
            Self::Membaik => "Membaik",
            Self::BelumSembuh => "Belum sembuh",
            Self::Rujuk => "Dirujuk",
            Self::PulangAtasPermintaanSendiri => "Pulang atas permintaan sendiri",
            Self::Meninggal => "Meninggal",
        }
    }

    /// Baca dari nilai database; tidak dikenal menjadi `None`.
    pub fn dari(nilai: &str) -> Option<Self> {
        Some(match nilai {
            "sembuh" => Self::Sembuh,
            "membaik" => Self::Membaik,
            "belum_sembuh" => Self::BelumSembuh,
            "rujuk" => Self::Rujuk,
            "pulang_atas_permintaan_sendiri" => Self::PulangAtasPermintaanSendiri,
            "meninggal" => Self::Meninggal,
            _ => return None,
        })
    }

    /// Daftar pilihan untuk select: `{value, label}`.
    pub fn daftar() -> Vec<serde_json::Value> {
        [
            Self::Sembuh,
            Self::Membaik,
            Self::BelumSembuh,
            Self::Rujuk,
            Self::PulangAtasPermintaanSendiri,
            Self::Meninggal,
        ]
        .iter()
        .map(|c| serde_json::json!({ "value": c.nilai(), "label": c.label() }))
        .collect()
    }
}

/// Pesan galat domain rawat inap, persis aplikasi lama.
pub const TEMPAT_TIDUR_TIDAK_KOSONG: &str = "Tempat tidur sudah tidak kosong. Cari tempat lain.";
pub const PERMINTAAN_SUDAH_TEPAT: &str = "Permintaan sudah dipenuhi dan tidak dapat diproses ulang.";
pub const ALASAN_WAJIB: &str = "Alasan wajib diisi.";
pub const PERMINTAAN_TIDAK_DIPENUHI: &str =
    "Permintaan tempat tidur tidak berstatus dipenuhi; tidak ada tempat tidur untuk dilepas.";
pub const SUDAH_DIPULANGKAN: &str = "Pasien sudah dipulangkan; admisi ini tidak dapat dipulangkan kembali.";
pub const BELUM_DIPULANGKAN: &str = "Admisi ini masih berjalan; tidak ada pemulangan untuk dibatalkan.";
pub const MUTASI_KAMAR_SAMA: &str = "Kamar asal sama dengan kamar tujuan; tidak ada mutasi.";
pub const MUTASI_TUJUAN_KOSONG: &str = "Kamar tujuan wajib diisi.";
pub const RENCANA_PASIEN_TIDAK_COCOK: &str = "Pasien tidak cocok dengan pendaftaran.";
pub const RENCANA_INDIKASI_KOSONG: &str = "Indikasi wajib diisi.";

pub fn galat_kamar_sama() -> Galat {
    Galat::baru(crate::kernel::galat::JenisGalat::AturanBisnis, MUTASI_KAMAR_SAMA)
}

pub fn galat_tujuan_kosong() -> Galat {
    Galat::baru(crate::kernel::galat::JenisGalat::AturanBisnis, MUTASI_TUJUAN_KOSONG)
}

/// Tiga titik rekonsiliasi obat: admisi, discharge, dan transfer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitikRekonsiliasi {
    Admisi,
    Discharge,
    Transfer,
}

impl TitikRekonsiliasi {
    pub fn nilai(self) -> &'static str {
        match self {
            Self::Admisi => "admisi",
            Self::Discharge => "discharge",
            Self::Transfer => "transfer",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Admisi => "Admisi",
            Self::Discharge => "Discharge",
            Self::Transfer => "Transfer",
        }
    }

    pub fn dari(nilai: &str) -> Option<Self> {
        Some(match nilai {
            "admisi" => Self::Admisi,
            "discharge" => Self::Discharge,
            "transfer" => Self::Transfer,
            _ => return None,
        })
    }

    pub fn daftar() -> Vec<serde_json::Value> {
        [Self::Admisi, Self::Discharge, Self::Transfer]
            .iter()
            .map(|t| serde_json::json!({ "value": t.nilai(), "label": t.label() }))
            .collect()
    }
}
