//! Matriks peran dan izin: satu-satunya sumber kebenaran nama izin (`domain.aksi`) dan izin tiap
//! peran. Peran tidak ditempel langsung pada akun; ia melekat pada posisi kerja.

use std::collections::BTreeSet;
use std::sync::OnceLock;

/// Aksi yang diizinkan pada sebuah domain.
#[derive(Clone, Copy)]
pub enum Aksi {
    /// Seluruh aksi yang dikenal pada domain itu.
    Semua,
    /// Hanya aksi yang disebut.
    Daftar(&'static [&'static str]),
}

/// Cakupan izin sebuah peran.
#[derive(Clone, Copy)]
pub enum Cakupan {
    /// Seluruh domain.
    SemuaDomain,
    /// Izin per domain.
    PerDomain(&'static [(&'static str, Aksi)]),
}

/// Satu peran. `butuh_modul` memuat kode modul yang semuanya harus aktif supaya peran dibuat.
#[derive(Clone, Copy)]
pub struct Peran {
    pub nama: &'static str,
    pub cakupan: Cakupan,
    pub butuh_modul: &'static [&'static str],
}

/// Domain izin beserta aksi yang dikenal padanya.
struct Domain {
    nama: &'static str,
    aksi: &'static [&'static str],
}

const DOMAIN: &[Domain] = &[
    Domain {
        nama: "pasien",
        aksi: &["view", "create", "update", "lock"],
    },
    Domain {
        nama: "pendaftaran",
        aksi: &["view", "create", "update", "cancel", "final"],
    },
    Domain {
        nama: "pelayanan",
        aksi: &[
            "view",
            "soap_dokter",
            "soap_bidan",
            "so_perawat",
            "resep",
            "triase",
            "kunjungan_final",
            "kunjungan_batal_final",
            "skala_view",
            "skala_create",
        ],
    },
    Domain {
        nama: "surat",
        aksi: &["view", "terbitkan"],
    },
    Domain {
        nama: "lab",
        aksi: &[
            "order",
            "order_batal",
            "hasil_view",
            "hasil_create",
            "hasil_update",
            "hasil_final",
            "hasil_batal_final",
            "hasil_view_all",
            "nilai_kritis",
            "parameter_view",
            "parameter_manage",
            "rentang_verify",
        ],
    },
    Domain {
        nama: "radiologi",
        aksi: &[
            "order",
            "order_batal",
            "hasil_view",
            "hasil_create",
            "hasil_final",
            "hasil_batal_final",
            "viewer",
            "verifikasi",
            "baca",
        ],
    },
    Domain {
        nama: "apotek",
        aksi: &[
            "view",
            "resep_create",
            "resep_batal",
            "resep_verify",
            "resep_bypass",
            "stok_view",
            "stok_create",
            "retur",
            "margin",
        ],
    },
    Domain {
        nama: "kasir",
        aksi: &[
            "view",
            "transaksi",
            "batal",
            "deposit",
            "kembalian_deposit",
            "diskon",
            "diskon_dokter",
            "piutang_create",
            "piutang_lunasi",
            "edc",
            "transfer",
            "virtual_account",
            "tutup",
        ],
    },
    Domain {
        nama: "tagihan",
        aksi: &["view", "create", "update", "batal", "gabung", "split", "subsidi"],
    },
    Domain {
        nama: "gudang",
        aksi: &[
            "view",
            "barang",
            "kategori",
            "satuan",
            "penerimaan",
            "penerimaan_batal",
            "pengembalian",
            "pengiriman",
            "permintaan",
            "opname",
            "opname_final",
            "stok_minimum",
        ],
    },
    Domain {
        nama: "inventory",
        aksi: &["view", "barang", "penerimaan", "pengembalian", "opname", "opname_final"],
    },
    Domain {
        nama: "sdm",
        aksi: &[
            "view", "pegawai", "dokter", "perawat", "bidan", "staff", "lisensi", "payroll",
        ],
    },
    Domain {
        nama: "master_data",
        aksi: &[
            "view",
            "medis",
            "umum",
            "barang",
            "tarif",
            "kelas",
            "ruangan",
            "referensi",
        ],
    },
    Domain {
        nama: "laporan",
        aksi: &[
            "view",
            "pendapatan",
            "pelayanan",
            "stok",
            "laboratorium",
            "radiologi",
            "rawat_inap",
            "kas_harian",
        ],
    },
    Domain {
        nama: "bridging_bpjs",
        aksi: &["peserta_view", "rujukan_create", "rujukan_view", "sep", "monitoring"],
    },
    Domain {
        nama: "bridging_satusehat",
        aksi: &["view", "send", "sinkronisasi", "mapping"],
    },
    Domain {
        nama: "inacbg",
        aksi: &["view", "grouping", "hasil_grouping", "katalog", "mapping"],
    },
    Domain {
        nama: "berkas_klaim",
        aksi: &["view", "kelengkapan", "dokumen_create", "submit"],
    },
    Domain {
        nama: "lis",
        aksi: &["view", "mapping", "parameter", "vendor", "log"],
    },
    Domain {
        nama: "rawat_inap",
        aksi: &[
            "view",
            "planning",
            "permintaan_tempat_tidur",
            "pengkjian",
            "discharge_planning",
            "rekonsiliasi",
            "mutasi",
            "kamar",
            "admisi",
        ],
    },
    Domain {
        nama: "bedah",
        aksi: &[
            "view",
            "operasi_create",
            "operasi_update",
            "operasi_batal",
            "pelaksana",
            "laporan_operasi",
            "implant",
        ],
    },
    Domain {
        nama: "anastesi",
        aksi: &["view", "persiapan", "pra_anastesi", "protokol"],
    },
    Domain {
        nama: "obstetri",
        aksi: &["view", "pemeriksaan", "kelahiran", "persalinan", "nifas"],
    },
    Domain {
        nama: "kipi",
        aksi: &["view", "create", "verifikasi"],
    },
    Domain {
        nama: "audit_keselamatan",
        aksi: &["view", "create"],
    },
    Domain {
        nama: "sep",
        aksi: &["view", "terbit", "update", "hapus", "kirim"],
    },
    Domain {
        nama: "visite",
        aksi: &["view", "catat"],
    },
    Domain {
        nama: "depo",
        aksi: &["view", "kelola", "distribusi"],
    },
    Domain {
        nama: "layanan_khusus",
        aksi: &["view", "kelola"],
    },
    Domain {
        nama: "cssd",
        aksi: &["view", "kelola"],
    },
    Domain {
        nama: "bank_darah",
        aksi: &["view", "kelola"],
    },
    Domain {
        nama: "jenazah",
        aksi: &["view", "kelola"],
    },
    Domain {
        nama: "ambulance",
        aksi: &["view", "kelola"],
    },
    Domain {
        nama: "laundry",
        aksi: &["view", "kelola"],
    },
    Domain {
        nama: "sirs",
        aksi: &["view", "susun", "kirim"],
    },
    Domain {
        nama: "billing",
        aksi: &["view", "gabung", "kunci"],
    },
    Domain {
        nama: "kia",
        aksi: &["view", "create", "update"],
    },
    Domain {
        nama: "kb",
        aksi: &["view", "create", "update"],
    },
    Domain {
        nama: "imunisasi",
        aksi: &["view", "create", "jadwal"],
    },
    Domain {
        nama: "gizi",
        aksi: &["view", "create", "timbang"],
    },
    Domain {
        nama: "kesling",
        aksi: &["view", "create"],
    },
    Domain {
        nama: "surveilans",
        aksi: &["view", "create", "alert"],
    },
    Domain {
        nama: "spm",
        aksi: &["view", "susun"],
    },
    Domain {
        nama: "pis_pk",
        aksi: &["view", "create", "hitung"],
    },
    Domain {
        nama: "radioterapi",
        aksi: &["view", "create", "jadwal"],
    },
    Domain {
        nama: "residensi",
        aksi: &["view", "create", "verifikasi"],
    },
    Domain {
        nama: "forensik",
        aksi: &["view", "create"],
    },
    Domain {
        nama: "transplantasi",
        aksi: &["view", "create"],
    },
    Domain {
        nama: "penelitian",
        aksi: &["view", "create"],
    },
    Domain {
        nama: "asuhan_keperawatan",
        aksi: &["view", "create", "update", "implementasi", "verifikasi", "indikator"],
    },
    Domain {
        nama: "settings",
        aksi: &[
            "view",
            "update",
            "fasilitas",
            "modul",
            "role",
            "permission",
            "audit_log",
        ],
    },
];

/// Seluruh peran, berurutan. `Admin` selalu ada; tiga peran terakhir hanya dibuat bila modulnya
/// aktif, karena klinik pratam dan klinik utama tidak menjalankan rawat inap maupun bedah.
pub const PERAN: &[Peran] = &[
    Peran {
        nama: "Admin",
        cakupan: Cakupan::SemuaDomain,
        butuh_modul: &[],
    },
    Peran {
        nama: "Pendaftaran",
        cakupan: Cakupan::PerDomain(&[
            ("pasien", Aksi::Daftar(&["view", "create", "update", "lock"])),
            ("pendaftaran", Aksi::Semua),
            ("pelayanan", Aksi::Daftar(&["view", "triase"])),
            ("kasir", Aksi::Daftar(&["view", "deposit"])),
            ("tagihan", Aksi::Daftar(&["view"])),
            ("laporan", Aksi::Daftar(&["view", "pelayanan"])),
            ("sep", Aksi::Daftar(&["view", "terbit", "kirim"])),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Dokter",
        cakupan: Cakupan::PerDomain(&[
            ("pasien", Aksi::Daftar(&["view"])),
            ("pendaftaran", Aksi::Daftar(&["view"])),
            ("pelayanan", Aksi::Semua),
            ("surat", Aksi::Semua),
            ("lab", Aksi::Daftar(&["order", "order_batal", "hasil_view"])),
            (
                "radiologi",
                Aksi::Daftar(&["order", "order_batal", "hasil_view", "viewer"]),
            ),
            (
                "apotek",
                Aksi::Daftar(&["view", "resep_create", "resep_batal", "resep_verify"]),
            ),
            (
                "rawat_inap",
                Aksi::Daftar(&["view", "planning", "discharge_planning", "rekonsiliasi", "mutasi"]),
            ),
            (
                "bedah",
                Aksi::Daftar(&[
                    "view",
                    "operasi_create",
                    "operasi_update",
                    "pelaksana",
                    "laporan_operasi",
                    "implant",
                ]),
            ),
            ("anastesi", Aksi::Daftar(&["view"])),
            ("obstetri", Aksi::Semua),
            ("kipi", Aksi::Daftar(&["view", "create"])),
            ("audit_keselamatan", Aksi::Daftar(&["view", "create"])),
            ("berkas_klaim", Aksi::Daftar(&["view", "dokumen_create"])),
            ("inacbg", Aksi::Daftar(&["view", "grouping"])),
            ("sep", Aksi::Daftar(&["view"])),
            ("visite", Aksi::Semua),
            ("kia", Aksi::Daftar(&["view"])),
            ("kb", Aksi::Daftar(&["view"])),
            ("imunisasi", Aksi::Daftar(&["view"])),
            ("gizi", Aksi::Daftar(&["view"])),
            ("radioterapi", Aksi::Semua),
            ("residensi", Aksi::Semua),
            ("forensik", Aksi::Semua),
            ("transplantasi", Aksi::Daftar(&["view", "create"])),
            ("penelitian", Aksi::Semua),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Bidan",
        cakupan: Cakupan::PerDomain(&[
            ("pasien", Aksi::Daftar(&["view"])),
            ("pendaftaran", Aksi::Daftar(&["view"])),
            (
                "pelayanan",
                Aksi::Daftar(&["view", "soap_bidan", "triase", "skala_view", "skala_create"]),
            ),
            ("surat", Aksi::Semua),
            ("lab", Aksi::Daftar(&["order", "hasil_view"])),
            ("radiologi", Aksi::Daftar(&["order", "hasil_view"])),
            ("apotek", Aksi::Daftar(&["view", "resep_create"])),
            ("obstetri", Aksi::Semua),
            ("rawat_inap", Aksi::Daftar(&["view"])),
            ("kipi", Aksi::Daftar(&["view", "create"])),
            ("visite", Aksi::Daftar(&["view"])),
            ("kia", Aksi::Semua),
            ("kb", Aksi::Semua),
            ("imunisasi", Aksi::Semua),
            ("gizi", Aksi::Daftar(&["view"])),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Perawat",
        cakupan: Cakupan::PerDomain(&[
            ("pasien", Aksi::Daftar(&["view"])),
            ("pendaftaran", Aksi::Daftar(&["view"])),
            (
                "pelayanan",
                Aksi::Daftar(&["view", "so_perawat", "triase", "skala_view", "skala_create"]),
            ),
            (
                "rawat_inap",
                Aksi::Daftar(&[
                    "view",
                    "pengkjian",
                    "discharge_planning",
                    "rekonsiliasi",
                    "mutasi",
                    "kamar",
                    "admisi",
                ]),
            ),
            ("asuhan_keperawatan", Aksi::Semua),
            ("kipi", Aksi::Daftar(&["view"])),
            ("audit_keselamatan", Aksi::Daftar(&["view", "create"])),
            ("visite", Aksi::Daftar(&["view"])),
            ("layanan_khusus", Aksi::Daftar(&["view"])),
            ("jenazah", Aksi::Daftar(&["view", "kelola"])),
            ("kia", Aksi::Daftar(&["view"])),
            ("imunisasi", Aksi::Daftar(&["view", "create"])),
            ("gizi", Aksi::Daftar(&["view", "create", "timbang"])),
            ("surveilans", Aksi::Daftar(&["view", "create"])),
            ("pis_pk", Aksi::Daftar(&["view", "create"])),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Apoteker",
        cakupan: Cakupan::PerDomain(&[
            ("pasien", Aksi::Daftar(&["view"])),
            ("pelayanan", Aksi::Daftar(&["view", "resep"])),
            ("apotek", Aksi::Semua),
            (
                "gudang",
                Aksi::Daftar(&["view", "barang", "stok_minimum", "permintaan"]),
            ),
            ("depo", Aksi::Semua),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Lab",
        cakupan: Cakupan::PerDomain(&[
            ("pasien", Aksi::Daftar(&["view"])),
            ("pendaftaran", Aksi::Daftar(&["view"])),
            ("lab", Aksi::Semua),
            ("lis", Aksi::Semua),
            ("berkas_klaim", Aksi::Daftar(&["view", "dokumen_create"])),
            ("bank_darah", Aksi::Semua),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Radiografer",
        cakupan: Cakupan::PerDomain(&[
            ("pasien", Aksi::Daftar(&["view"])),
            ("pendaftaran", Aksi::Daftar(&["view"])),
            ("radiologi", Aksi::Semua),
            ("berkas_klaim", Aksi::Daftar(&["view", "dokumen_create"])),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Kasir",
        cakupan: Cakupan::PerDomain(&[
            ("pasien", Aksi::Daftar(&["view"])),
            ("kasir", Aksi::Semua),
            (
                "tagihan",
                Aksi::Daftar(&["view", "create", "update", "batal", "gabung", "split", "subsidi"]),
            ),
            ("pendaftaran", Aksi::Daftar(&["view"])),
            ("laporan", Aksi::Daftar(&["view", "kas_harian"])),
            ("sep", Aksi::Daftar(&["view", "terbit", "update", "kirim"])),
            ("billing", Aksi::Semua),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Keuangan",
        cakupan: Cakupan::PerDomain(&[
            ("kasir", Aksi::Semua),
            ("tagihan", Aksi::Semua),
            ("berkas_klaim", Aksi::Semua),
            (
                "inacbg",
                Aksi::Daftar(&["view", "grouping", "hasil_grouping", "katalog"]),
            ),
            ("bridging_bpjs", Aksi::Daftar(&["peserta_view", "sep", "monitoring"])),
            ("laporan", Aksi::Daftar(&["view", "pendapatan", "kas_harian"])),
            ("billing", Aksi::Daftar(&["view"])),
            ("sirs", Aksi::Semua),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Gudang",
        cakupan: Cakupan::PerDomain(&[
            ("gudang", Aksi::Semua),
            ("inventory", Aksi::Semua),
            ("master_data", Aksi::Daftar(&["view", "barang"])),
            ("laporan", Aksi::Daftar(&["view", "stok"])),
            ("depo", Aksi::Daftar(&["view"])),
            ("cssd", Aksi::Daftar(&["view", "kelola"])),
            ("laundry", Aksi::Daftar(&["view", "kelola"])),
            ("ambulance", Aksi::Daftar(&["view", "kelola"])),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Gudang_utama",
        cakupan: Cakupan::PerDomain(&[
            ("gudang", Aksi::Semua),
            ("inventory", Aksi::Semua),
            ("master_data", Aksi::Daftar(&["view", "barang"])),
            ("laporan", Aksi::Daftar(&["view", "stok"])),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Administrasi_sdm",
        cakupan: Cakupan::PerDomain(&[
            ("sdm", Aksi::Semua),
            ("pasien", Aksi::Daftar(&["view"])),
            ("laporan", Aksi::Daftar(&["view"])),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Administrasi_master_data",
        cakupan: Cakupan::PerDomain(&[
            ("master_data", Aksi::Semua),
            ("gudang", Aksi::Daftar(&["view", "barang", "kategori", "satuan"])),
            ("laporan", Aksi::Daftar(&["view"])),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Manajemen",
        cakupan: Cakupan::PerDomain(&[
            ("pasien", Aksi::Daftar(&["view"])),
            ("pendaftaran", Aksi::Daftar(&["view"])),
            (
                "pelayanan",
                Aksi::Daftar(&["view", "kunjungan_final", "kunjungan_batal_final"]),
            ),
            ("kasir", Aksi::Daftar(&["view"])),
            ("tagihan", Aksi::Daftar(&["view"])),
            ("laporan", Aksi::Semua),
            ("berkas_klaim", Aksi::Daftar(&["view"])),
            ("inacbg", Aksi::Daftar(&["view", "hasil_grouping"])),
            ("bridging_bpjs", Aksi::Daftar(&["peserta_view"])),
            ("rawat_inap", Aksi::Daftar(&["view"])),
            ("sirs", Aksi::Daftar(&["view"])),
            ("billing", Aksi::Daftar(&["view"])),
            ("surveilans", Aksi::Daftar(&["view", "alert"])),
            ("spm", Aksi::Semua),
            ("pis_pk", Aksi::Daftar(&["view", "hitung"])),
            ("penelitian", Aksi::Daftar(&["view"])),
        ]),
        butuh_modul: &[],
    },
    Peran {
        nama: "Bedah",
        cakupan: Cakupan::PerDomain(&[
            ("pasien", Aksi::Daftar(&["view"])),
            ("bedah", Aksi::Semua),
            ("rawat_inap", Aksi::Daftar(&["view", "kamar"])),
        ]),
        butuh_modul: &["bedah"],
    },
    Peran {
        nama: "Anastesi",
        cakupan: Cakupan::PerDomain(&[
            ("pasien", Aksi::Daftar(&["view"])),
            ("anastesi", Aksi::Semua),
            ("bedah", Aksi::Daftar(&["view", "pelaksana"])),
        ]),
        butuh_modul: &["anastesi"],
    },
    Peran {
        nama: "Kamar",
        cakupan: Cakupan::PerDomain(&[
            ("pasien", Aksi::Daftar(&["view"])),
            (
                "rawat_inap",
                Aksi::Daftar(&[
                    "view",
                    "permintaan_tempat_tidur",
                    "pengkjian",
                    "mutasi",
                    "kamar",
                    "admisi",
                ]),
            ),
        ]),
        butuh_modul: &["rawat_inap"],
    },
    Peran {
        nama: "Bridging",
        cakupan: Cakupan::PerDomain(&[
            ("bridging_bpjs", Aksi::Semua),
            ("bridging_satusehat", Aksi::Semua),
            ("inacbg", Aksi::Semua),
            ("berkas_klaim", Aksi::Semua),
            ("lis", Aksi::Semua),
            ("sep", Aksi::Daftar(&["view", "kirim"])),
        ]),
        butuh_modul: &[],
    },
];

/// Nama seluruh domain yang dideklarasikan, terurut.
pub fn daftar_domain() -> Vec<&'static str> {
    DOMAIN.iter().map(|domain| domain.nama).collect()
}

/// Seluruh izin yang dikenal, ditulis `domain.aksi`, terurut dan tanpa pengulangan.
pub fn semua_izin() -> Vec<String> {
    DOMAIN
        .iter()
        .flat_map(|domain| domain.aksi.iter().map(move |aksi| format!("{}.{}", domain.nama, aksi)))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Peran yang boleh dibuat: modul yang disyaratkannya semuanya aktif pada `modul_aktif`.
pub fn daftar_peran<'a>(modul_aktif: &'a [&'a str]) -> impl Iterator<Item = &'a Peran> + 'a {
    PERAN
        .iter()
        .filter(move |peran| peran.butuh_modul.iter().all(|modul| modul_aktif.contains(modul)))
}

/// Seluruh izin satu peran, terurut dan tanpa pengulangan.
pub fn izin_untuk_peran(peran: &Peran) -> Vec<String> {
    let mut izin = izin_mentah(peran);
    izin.retain(|izin| terdaftar().contains(izin));

    izin
}

/// Izin yang disebut `peran` tetapi tidak terdaftar pada domain mana pun, ditulis
/// `peran: domain.aksi`. Kosong berarti matriks konsisten.
pub fn izin_tak_terdaftar(peran: &[Peran]) -> Vec<String> {
    peran
        .iter()
        .flat_map(|peran| izin_mentah(peran).into_iter().map(move |izin| (peran.nama, izin)))
        .filter(|(_, izin)| !terdaftar().contains(izin))
        .map(|(nama, izin)| format!("{nama}: {izin}"))
        .collect()
}

/// Izin satu peran apa adanya menurut [`PERAN`], terurut dan tanpa pengulangan.
fn izin_mentah(peran: &Peran) -> Vec<String> {
    match peran.cakupan {
        Cakupan::SemuaDomain => semua_izin(),
        Cakupan::PerDomain(daftar) => daftar
            .iter()
            .flat_map(|(domain, aksi)| izin_domain(domain, *aksi))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
    }
}

/// Izin pada satu domain: seluruh aksi domain, atau hanya aksi yang disebut. Domain tak dikenal
/// yang diminta seluruhnya ditandai `domain.*`, supaya salah tulis terlapor.
fn izin_domain(domain: &str, aksi: Aksi) -> Vec<String> {
    let daftar = match aksi {
        Aksi::Semua if aksi_domain(domain).is_empty() => return vec![format!("{domain}.*")],
        Aksi::Semua => aksi_domain(domain),
        Aksi::Daftar(daftar) => daftar,
    };

    daftar.iter().map(|aksi| format!("{domain}.{aksi}")).collect()
}

/// Aksi yang dikenal pada sebuah domain; kosong bila domainnya tidak dikenal.
fn aksi_domain(domain: &str) -> &'static [&'static str] {
    DOMAIN.iter().find(|d| d.nama == domain).map_or(&[], |d| d.aksi)
}

/// Himpunan [`semua_izin`], dibuat sekali dan dipakai berulang.
fn terdaftar() -> &'static BTreeSet<String> {
    static TERDAFTAR: OnceLock<BTreeSet<String>> = OnceLock::new();

    TERDAFTAR.get_or_init(|| semua_izin().into_iter().collect())
}
