use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::JenisFasilitas;

/// Fitur aplikasi yang bisa diaktifkan per fasilitas. Nilainya adalah kunci kolom `kode`, sama
/// dengan kode aplikasi lama; urutan kasusnya dipakai sebagai kolom `urutan`.
macro_rules! modul_klinik {
    ($($kasus:ident => $kode:literal => $label:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
        #[serde(rename_all = "snake_case")]
        pub enum ModulKlinik { $($kasus),* }

        impl ModulKlinik {
            /// Seluruh modul, berurutan seperti didefinisikan.
            pub const SEMUA: &'static [Self] = &[$(Self::$kasus),*];

            /// Kode tiap modul, sejajar dengan [`Self::SEMUA`].
            pub const KODE: &'static [&'static str] = &[$($kode),*];

            /// Nama tampilan tiap modul, sejajar dengan [`Self::SEMUA`].
            pub const LABEL: &'static [&'static str] = &[$($label),*];
        }
    };
}

modul_klinik!(
    Pendaftaran => "pendaftaran" => "Pendaftaran",
    Pelayanan => "pelayanan" => "Pelayanan",
    Laboratorium => "laboratorium" => "Laboratorium",
    Radiologi => "radiologi" => "Radiologi",
    Apotek => "apotek" => "Apotek",
    StokApotek => "stok_apotek" => "Stok Apotek",
    Kasir => "kasir" => "Kasir",
    Gudang => "gudang" => "Gudang",
    Inventaris => "inventaris" => "Inventaris",
    Sdm => "sdm" => "SDM",
    MasterDataMedis => "master_data_medis" => "Master Data Medis",
    Laporan => "laporan" => "Laporan",
    BridgingBpjs => "bridging_bpjs" => "Bridging BPJS",
    BridgingSatusehat => "bridging_satusehat" => "Bridging Satu Sehat",
    InaCbg => "ina_cbg" => "INA-CBG",
    BerkasKlaim => "berkas_klaim" => "Berkas Klaim",
    IntegrasiLis => "integrasi_lis" => "Integrasi LIS",
    RawatInap => "rawat_inap" => "Rawat Inap",
    Bedah => "bedah" => "Bedah",
    Anastesi => "anastesi" => "Anastesi",
    Obstetri => "obstetri" => "Obstetri",
    Kipi => "kipi" => "KIPI",
    AsuhanKeperawatan => "asuhan_keperawatan" => "Asuhan Keperawatan",
    PersetujuanTindakan => "persetujuan_tindakan" => "Persetujuan Tindakan",
    BridgingInternal => "bridging_internal" => "Bridging Antar Instalasi",
    Sep => "sep" => "SEP BPJS",
    Visite => "visite" => "Visite Dokter",
    DepoFarmasi => "depo_farmasi" => "Depo Farmasi",
    LayananKhusus => "layanan_khusus" => "Layanan Khusus (ICU/HD)",
    Cssd => "cssd" => "CSSD",
    BankDarah => "bank_darah" => "Bank Darah",
    Jenazah => "jenazah" => "Kamar Jenazah",
    Ambulance => "ambulance" => "Ambulance",
    Laundry => "laundry" => "Laundry",
    Sirs => "sirs" => "Pelaporan SIRS",
    Billing => "billing" => "Billing Rawat Inap",
    Kia => "kia" => "Kesehatan Ibu dan Anak",
    Kb => "kb" => "Keluarga Berencana",
    Imunisasi => "imunisasi" => "Imunisasi",
    Gizi => "gizi" => "Gizi Masyarakat",
    Kesling => "kesling" => "Kesehatan Lingkungan",
    Surveilans => "surveilans" => "Surveilans Penyakit",
    Spm => "spm" => "Standar Pelayanan Minimal",
    PisPk => "pis_pk" => "PIS-PK Keluarga Sehat",
    Radioterapi => "radioterapi" => "Radioterapi & Nuklir",
    Residensi => "residensi" => "Pendidikan Residen",
    Forensik => "forensik" => "Forensik & Visum",
    Transplantasi => "transplantasi" => "Transplantasi",
    Penelitian => "penelitian" => "Penelitian Klinis",
);

impl ModulKlinik {
    /// Modul yang aktif pada semua jenis fasilitas.
    pub const DEFAULT_AKTIF: &'static [Self] = &[
        Self::Pendaftaran,
        Self::Pelayanan,
        Self::Laboratorium,
        Self::Radiologi,
        Self::Apotek,
        Self::Kasir,
        Self::Sdm,
        Self::MasterDataMedis,
        Self::Laporan,
        Self::BridgingSatusehat,
        Self::BridgingInternal,
    ];

    /// Program kesehatan masyarakat yang ikut aktif di rumah sakit dan puskesmas.
    const PROGRAM_KESEHATAN: &'static [Self] = &[
        Self::Kia,
        Self::Kb,
        Self::Imunisasi,
        Self::Gizi,
        Self::Kesling,
        Self::Surveilans,
        Self::Spm,
        Self::PisPk,
    ];

    /// Modul tambahan untuk rumah sakit di atas modul dasar.
    const TAMBAHAN_RUMAH_SAKIT: &'static [Self] = &[
        Self::StokApotek,
        Self::Gudang,
        Self::Inventaris,
        Self::BridgingBpjs,
        Self::InaCbg,
        Self::BerkasKlaim,
        Self::IntegrasiLis,
        Self::RawatInap,
        Self::Bedah,
        Self::Anastesi,
        Self::Obstetri,
        Self::Kipi,
        Self::AsuhanKeperawatan,
        Self::PersetujuanTindakan,
        Self::Sep,
        Self::Visite,
        Self::DepoFarmasi,
        Self::LayananKhusus,
        Self::Cssd,
        Self::BankDarah,
        Self::Jenazah,
        Self::Ambulance,
        Self::Laundry,
        Self::Sirs,
        Self::Billing,
        Self::Radioterapi,
        Self::Residensi,
        Self::Forensik,
        Self::Transplantasi,
        Self::Penelitian,
    ];

    /// Modul tambahan untuk puskesmas di atas modul dasar.
    const TAMBAHAN_PUSKESMAS: &'static [Self] = &[Self::StokApotek, Self::BridgingBpjs];

    /// Nama modul yang ditampilkan.
    pub const fn label(self) -> &'static str {
        Self::LABEL[self as usize]
    }

    /// Kode modul, kuncinya di tabel `modul`; sama dengan kode aplikasi lama.
    pub const fn kode(self) -> &'static str {
        Self::KODE[self as usize]
    }

    /// Modul tambahan yang aktif menurut jenis fasilitas.
    pub const fn tambahan_untuk(jenis: JenisFasilitas) -> &'static [Self] {
        match jenis {
            JenisFasilitas::Pratam => &[Self::StokApotek],
            JenisFasilitas::Utama => &[Self::StokApotek, Self::BridgingBpjs],
            JenisFasilitas::Puskesmas => Self::TAMBAHAN_PUSKESMAS,
            JenisFasilitas::Mandiri => &[],
            JenisFasilitas::RumahSakit => Self::TAMBAHAN_RUMAH_SAKIT,
        }
    }

    /// Modul yang aktif menurut jenis fasilitas: modul dasar, modul tambahan, dan untuk rumah
    /// sakit serta puskesmas juga program kesehatan masyarakat.
    pub fn aktif_untuk(jenis: JenisFasilitas) -> impl Iterator<Item = Self> {
        let program = if jenis.mendukung_inap() || jenis == JenisFasilitas::Puskesmas {
            Self::PROGRAM_KESEHATAN
        } else {
            &[]
        };

        Self::DEFAULT_AKTIF
            .iter()
            .chain(Self::tambahan_untuk(jenis))
            .chain(program)
            .copied()
    }

    /// Kode modul yang aktif menurut jenis fasilitas, diurutkan seperti kolom `urutan`.
    pub fn aktif_terurut(jenis: JenisFasilitas) -> Vec<&'static str> {
        let mut daftar: Vec<Self> = Self::aktif_untuk(jenis).collect();
        daftar.sort_unstable_by_key(|modul| *modul as u8);
        daftar.into_iter().map(Self::kode).collect()
    }
}

/// Modul pada tabel `modul`.
#[model(table = "modul")]
pub struct Modul {
    pub id: i64,
    pub kode: ModulKlinik,
    pub nama: String,
    pub deskripsi: Option<String>,
    #[default]
    pub wajib: bool,
    #[default]
    pub urutan: u8,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
