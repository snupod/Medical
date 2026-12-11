use std::collections::BTreeSet;

use app::modules::pengaturan::{JenisFasilitas, ModulKlinik};

/// Kode modul aplikasi lama (`App\Enums\ModulKlinik`), berurutan seperti `ModulKlinik::cases()`.
const KODE_LAMA: [&str; 49] = [
    "pendaftaran",
    "pelayanan",
    "laboratorium",
    "radiologi",
    "apotek",
    "stok_apotek",
    "kasir",
    "gudang",
    "inventaris",
    "sdm",
    "master_data_medis",
    "laporan",
    "bridging_bpjs",
    "bridging_satusehat",
    "ina_cbg",
    "berkas_klaim",
    "integrasi_lis",
    "rawat_inap",
    "bedah",
    "anastesi",
    "obstetri",
    "kipi",
    "asuhan_keperawatan",
    "persetujuan_tindakan",
    "bridging_internal",
    "sep",
    "visite",
    "depo_farmasi",
    "layanan_khusus",
    "cssd",
    "bank_darah",
    "jenazah",
    "ambulance",
    "laundry",
    "sirs",
    "billing",
    "kia",
    "kb",
    "imunisasi",
    "gizi",
    "kesling",
    "surveilans",
    "spm",
    "pis_pk",
    "radioterapi",
    "residensi",
    "forensik",
    "transplantasi",
    "penelitian",
];

/// Modul yang aktif pada semua jenis fasilitas (`ModulKlinik::defaultAktif()`).
const DASAR: [&str; 11] = [
    "pendaftaran",
    "pelayanan",
    "laboratorium",
    "radiologi",
    "apotek",
    "kasir",
    "sdm",
    "master_data_medis",
    "laporan",
    "bridging_satusehat",
    "bridging_internal",
];

/// Modul tambahan untuk puskesmas (`ModulKlinik::tambahanUntuk()`).
const TAMBAHAN_PUSKESMAS: &[&str] = &[
    "stok_apotek",
    "bridging_bpjs",
    "kia",
    "kb",
    "imunisasi",
    "gizi",
    "kesling",
    "surveilans",
    "spm",
    "pis_pk",
];

/// Modul tambahan untuk rumah sakit (`ModulKlinik::tambahanUntuk()`).
const TAMBAHAN_RUMAH_SAKIT: &[&str] = &[
    "stok_apotek",
    "gudang",
    "inventaris",
    "bridging_bpjs",
    "ina_cbg",
    "berkas_klaim",
    "integrasi_lis",
    "rawat_inap",
    "bedah",
    "anastesi",
    "obstetri",
    "kipi",
    "asuhan_keperawatan",
    "persetujuan_tindakan",
    "sep",
    "visite",
    "depo_farmasi",
    "layanan_khusus",
    "cssd",
    "bank_darah",
    "jenazah",
    "ambulance",
    "laundry",
    "sirs",
    "billing",
    "kia",
    "kb",
    "imunisasi",
    "gizi",
    "kesling",
    "surveilans",
    "spm",
    "pis_pk",
    "radioterapi",
    "residensi",
    "forensik",
    "transplantasi",
    "penelitian",
];

/// Modul tambahan per jenis fasilitas (`ModulKlinik::tambahanUntuk()`).
fn tambahan(jenis: JenisFasilitas) -> &'static [&'static str] {
    match jenis {
        JenisFasilitas::Pratam => &["stok_apotek"],
        JenisFasilitas::Utama => &["stok_apotek", "bridging_bpjs"],
        JenisFasilitas::Puskesmas => TAMBAHAN_PUSKESMAS,
        JenisFasilitas::Mandiri => &[],
        JenisFasilitas::RumahSakit => TAMBAHAN_RUMAH_SAKIT,
    }
}

#[test]
fn sukses_pengaturan_kode_dan_urutan_modul_sama_dengan_aplikasi_lama() {
    let kode: Vec<String> = ModulKlinik::SEMUA.iter().map(|m| kode(*m)).collect();

    assert_eq!(kode, KODE_LAMA.map(String::from));
}

#[test]
fn sukses_pengaturan_label_modul_terisi_untuk_setiap_kasus() {
    for (modul, label) in ModulKlinik::SEMUA.iter().zip(ModulKlinik::LABEL.iter().copied()) {
        assert_eq!(modul.label(), label);
        assert!(!label.is_empty(), "label `{}` kosong", kode(*modul));
    }
}

#[test]
fn sukses_pengaturan_modul_aktif_sama_dengan_aplikasi_lama() {
    let dasar: BTreeSet<String> = DASAR.iter().map(|k| k.to_string()).collect();

    for jenis in [
        JenisFasilitas::Pratam,
        JenisFasilitas::Utama,
        JenisFasilitas::Puskesmas,
        JenisFasilitas::Mandiri,
        JenisFasilitas::RumahSakit,
    ] {
        let aktif: BTreeSet<String> = ModulKlinik::aktif_untuk(jenis).map(kode).collect();
        let harapan: BTreeSet<String> = dasar
            .union(&tambahan(jenis).iter().map(|k| k.to_string()).collect())
            .cloned()
            .collect();

        assert_eq!(aktif, harapan, "modul aktif untuk {} berbeda", jenis.label());
        assert_eq!(
            ModulKlinik::aktif_untuk(jenis).count(),
            aktif.len(),
            "ada modul ganda untuk {}",
            jenis.label()
        );
    }
}

#[test]
fn sukses_pengaturan_hanya_rumah_sakit_mendukung_rawat_inap() {
    for jenis in [
        JenisFasilitas::Pratam,
        JenisFasilitas::Utama,
        JenisFasilitas::Puskesmas,
        JenisFasilitas::Mandiri,
        JenisFasilitas::RumahSakit,
    ] {
        assert_eq!(
            jenis.mendukung_inap(),
            jenis == JenisFasilitas::RumahSakit,
            "{}",
            jenis.label()
        );
    }
}

#[test]
fn sukses_pengaturan_nilai_jenis_fasilitas_sama_dengan_kolom_enum() {
    let nilai: Vec<String> = [
        JenisFasilitas::Pratam,
        JenisFasilitas::Utama,
        JenisFasilitas::RumahSakit,
        JenisFasilitas::Puskesmas,
        JenisFasilitas::Mandiri,
    ]
    .iter()
    .map(|j| {
        serde_json::to_value(j)
            .expect("serialisasi")
            .as_str()
            .expect("teks")
            .to_owned()
    })
    .collect();

    assert_eq!(
        nilai,
        ["pratam", "utama", "rumah_sakit", "puskesmas", "mandiri"].map(String::from)
    );
}

/// Nilai tersimpan sebuah modul, yaitu kuncinya di kolom `kode`.
fn kode(modul: ModulKlinik) -> String {
    serde_json::to_value(modul)
        .expect("serialisasi")
        .as_str()
        .expect("teks")
        .to_owned()
}
