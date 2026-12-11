//! Gerbang keselamatan obat: seluruh aturan ditegakkan di sini, dalam Rust murni.
//!
//! Perilakunya mengikuti `GerbangKeselamatan`, `HasilGerbang`, dan `PelanggaranKeselamatan`
//! aplikasi lama: delapan blok aturan, tiga di antaranya boleh dilewati dengan jejak audit.
//! Konteks dirangkai lapisan aksi dari database; lapisan ini murni dan diuji tanpa database.

use std::collections::BTreeMap;

use jiff::civil::Date;

use crate::kernel::galat::{Galat, JenisGalat};

/// Kategori pelanggaran keselamatan; tiga restriksi kebijakan farmasi boleh dilewati.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pelanggaran {
    TanggalMelampauiPulang,
    ItemTerduplikasi,
    StokTidakCukup,
    RestriksiHari,
    RestriksiVariabel,
    RestriksiDimensi,
    QtySisaLayanan,
    AsalResep,
}

impl Pelanggaran {
    /// Nilai enum aplikasi lama, mis. `restriksi_hari`; dipakai kolom `jenis_pelanggaran`.
    pub fn nilai(self) -> &'static str {
        match self {
            Self::TanggalMelampauiPulang => "tanggal_melampaui_pulang",
            Self::ItemTerduplikasi => "item_terduplikasi",
            Self::StokTidakCukup => "stok_tidak_cukup",
            Self::RestriksiHari => "restriksi_hari",
            Self::RestriksiVariabel => "restriksi_variabel",
            Self::RestriksiDimensi => "restriksi_dimensi",
            Self::QtySisaLayanan => "qty_sisa_layanan",
            Self::AsalResep => "asal_resep",
        }
    }

    /// Penanda yang setara dengan istilah SIMGOS agar laporan lama tetap terbaca.
    pub fn kode(self) -> &'static str {
        match self {
            Self::TanggalMelampauiPulang => "TANGGAL",
            Self::ItemTerduplikasi => "DOUBLE_ITEM",
            Self::StokTidakCukup => "STOK",
            Self::RestriksiHari => "RETRIKSI_HARI",
            Self::RestriksiVariabel => "RETRIKSI_VARIABEL",
            Self::RestriksiDimensi => "RETRIKSI_DIMENSI",
            Self::QtySisaLayanan => "QTY_SISA",
            Self::AsalResep => "ASAL_RESEP",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::TanggalMelampauiPulang => "Tanggal tindakan melewati tanggal pulang",
            Self::ItemTerduplikasi => "Item terduplikasi di ruang yang sama",
            Self::StokTidakCukup => "Jumlah obat melebihi stok tersedia",
            Self::RestriksiHari => "Obat dibatasi pada hari pelayanan tertentu",
            Self::RestriksiVariabel => "Obat dibatasi berdasarkan variabel resep",
            Self::RestriksiDimensi => "Obat dibatasi berdasarkan jenis kelamin atau usia pasien",
            Self::QtySisaLayanan => "Jumlah melebihi sisa layanan yang tersedia",
            Self::AsalResep => "Asal resep tidak dikenali",
        }
    }

    /// Stok, tanggal, duplikasi, dan kewajiban legal prescribing tidak dapat dibenarkan.
    pub fn boleh_dilewati(self) -> bool {
        matches!(
            self,
            Self::RestriksiHari | Self::RestriksiVariabel | Self::RestriksiDimensi
        )
    }
}

/// Satu temuan dari gerbang keselamatan; konteksnya untuk layar dan jejak audit.
#[derive(Clone, Debug, PartialEq)]
pub struct Temuan {
    pub jenis: Pelanggaran,
    pub pesan: String,
    /// Pasangan kunci-nilai, mis. `("kode_barang", "OBT-01")`.
    pub konteks: Vec<(&'static str, String)>,
}

impl Temuan {
    pub fn nilai_konteks(&self, kunci: &str) -> Option<&str> {
        self.konteks.iter().find(|(k, _)| *k == kunci).map(|(_, v)| v.as_str())
    }
}

/// Satu baris resep yang diperiksa; immutable selama pemeriksaan.
#[derive(Clone, Debug)]
pub struct ItemResep {
    pub id: i64,
    pub nama: String,
    pub kode_barang: String,
    /// Item identik di ruang berbeda bukan duplikasi; 0 berarti tanpa ruang.
    pub ruang_id: i64,
    pub qty: f64,
    pub satuan: String,
    pub asal_resep: Option<String>,
    pub sisa_layanan: Option<f64>,
}

impl ItemResep {
    /// Kunci duplikasi: barang yang sama di ruang yang sama dianggap satu.
    fn kunci_duplikasi(&self) -> String {
        format!("{}|{}", self.ruang_id, self.nama.trim().to_lowercase())
    }

    /// Jumlah terformat tanpa nol berlebihan, seperti format lama.
    pub fn qty_terformat(&self) -> String {
        format_angka(self.qty)
    }
}

/// Syarat variabel satu obat: formularium minimal, diagnosis, dan DPJP yang diizinkan.
#[derive(Clone, Debug, Default)]
pub struct SyaratVariabel {
    pub formularium: Option<u8>,
    pub diagnosis: Vec<String>,
    pub dpjp: Vec<String>,
}

/// Syarat dimensi satu obat: jenis kelamin dan rentang usia penerima.
#[derive(Clone, Debug, Default)]
pub struct SyaratDimensi {
    pub jenis_kelamin: Option<String>,
    pub usia_min: Option<i32>,
    pub usia_max: Option<i32>,
}

/// Seluruh masukan gerbang untuk satu resep; dirangkai lapisan aksi.
#[derive(Clone, Debug)]
pub struct KonteksGerbang {
    pub tanggal_tindakan: Date,
    pub tanggal_pulang: Option<Date>,
    pub items: Vec<ItemResep>,
    pub stok: BTreeMap<String, f64>,
    pub restriksi_hari: BTreeMap<String, Vec<i32>>,
    pub restriksi_variabel: BTreeMap<String, SyaratVariabel>,
    pub formularium_resep: u8,
    pub diagnosis: Vec<String>,
    pub dpjp: Vec<String>,
    pub asal_resep_sah: Vec<String>,
    pub usia_pasien: Option<i32>,
    pub jenis_kelamin_pasien: Option<String>,
    pub restriksi_dimensi: BTreeMap<String, SyaratDimensi>,
}

impl Default for KonteksGerbang {
    fn default() -> Self {
        Self {
            tanggal_tindakan: Date::constant(2000, 1, 1),
            tanggal_pulang: None,
            items: Vec::new(),
            stok: BTreeMap::new(),
            restriksi_hari: BTreeMap::new(),
            restriksi_variabel: BTreeMap::new(),
            formularium_resep: 3,
            diagnosis: Vec::new(),
            dpjp: Vec::new(),
            asal_resep_sah: ["P".into(), "I".into(), "AP1".into()].into(),
            usia_pasien: None,
            jenis_kelamin_pasien: None,
            restriksi_dimensi: BTreeMap::new(),
        }
    }
}

impl KonteksGerbang {
    /// Hari pelayanan ISO-8601: 1 (Senin) sampai 7 (Minggu).
    pub fn hari_pelayanan(&self) -> i32 {
        i32::from(self.tanggal_tindakan.weekday().to_monday_one_offset())
    }
}

/// Hasil pemeriksaan: temuan yang aktif adalah yang menghalangi finalisasi.
#[derive(Clone, Debug)]
pub struct HasilGerbang {
    pub temuan: Vec<Temuan>,
    /// Indeks temuan yang diputuskan dilewati.
    pub bypass: Vec<usize>,
    pub catatan_bypass: Option<String>,
}

impl HasilGerbang {
    /// Temuan aktif: bukan yang sudah dicatat sebagai bypass. Seluruh temuan aktif dihitung,
    /// bukan hanya yang tidak dapat dilewati: aturan yang boleh dilewati pun tetap dilanggar
    /// sampai seseorang benar-benar melewatinya.
    pub fn aktif(&self) -> Vec<&Temuan> {
        self.temuan
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.bypass.contains(i))
            .map(|(_, t)| t)
            .collect()
    }

    pub fn ada_yang_memblokir(&self) -> bool {
        !self.aktif().is_empty()
    }

    /// Temuan yang tidak dapat dilewati sama sekali.
    pub fn tidak_dapat_dilewati(&self) -> Vec<&Temuan> {
        self.aktif().into_iter().filter(|t| !t.jenis.boleh_dilewati()).collect()
    }

    pub fn ada_bypass(&self) -> bool {
        !self.bypass.is_empty()
    }

    /// Temuan yang diputuskan dilewati, untuk rincian audit dan respons.
    pub fn ringkasan_bypass(&self) -> Vec<&Temuan> {
        self.bypass.iter().filter_map(|i| self.temuan.get(*i)).collect()
    }

    /// Galat finalisasi bila masih ada temuan aktif, pesannya seperti lama.
    pub fn pastikan_boleh_difinalisasi(&self) -> Result<(), Galat> {
        if !self.ada_yang_memblokir() {
            return Ok(());
        }
        let daftar: Vec<String> = self
            .aktif()
            .iter()
            .map(|t| format!("{}: {}", t.jenis.label(), t.pesan))
            .collect();
        Err(Galat::baru(
            JenisGalat::AturanBisnis,
            format!(
                "Finalisasi ditolak karena {} pelanggaran keselamatan: {}.",
                daftar.len(),
                daftar.join("; ")
            ),
        ))
    }
}

/// Periksa seluruh aturan; tidak melempar galat, pemanggil memutuskan.
pub fn periksa(konteks: &KonteksGerbang) -> HasilGerbang {
    let mut temuan = Vec::new();
    temuan.extend(periksa_tanggal(konteks));
    temuan.extend(periksa_duplikasi(konteks));
    temuan.extend(periksa_stok(konteks));
    temuan.extend(periksa_restriksi_hari(konteks));
    temuan.extend(periksa_restriksi_variabel(konteks));
    temuan.extend(periksa_restriksi_dimensi(konteks));
    temuan.extend(periksa_sisa_layanan(konteks));
    temuan.extend(periksa_asal_resep(konteks));
    HasilGerbang {
        temuan,
        bypass: Vec::new(),
        catatan_bypass: None,
    }
}

/// Periksa lalu galat bila ada temuan aktif; bypass dibatasi pada temuan yang memang boleh.
pub fn pastikan_lolos(
    konteks: &KonteksGerbang,
    bypass: &[usize],
    catatan_bypass: Option<&str>,
) -> Result<HasilGerbang, Galat> {
    let dini = periksa(konteks);
    for &indeks in bypass {
        let temuan = dini.temuan.get(indeks).ok_or_else(|| {
            Galat::baru(
                JenisGalat::TidakValid,
                format!("Indeks bypass {indeks} tidak menunjuk temuan yang sedang diperiksa."),
            )
        })?;
        if !temuan.jenis.boleh_dilewati() {
            return Err(Galat::baru(
                JenisGalat::AturanBisnis,
                format!("Aturan '{}' tidak dapat dilewati.", temuan.jenis.label()),
            ));
        }
    }

    let hasil = HasilGerbang {
        temuan: dini.temuan,
        bypass: bypass.to_vec(),
        catatan_bypass: catatan_bypass.map(str::to_owned),
    };
    hasil.pastikan_boleh_difinalisasi()?;
    Ok(hasil)
}

fn periksa_tanggal(k: &KonteksGerbang) -> Vec<Temuan> {
    let Some(pulang) = k.tanggal_pulang else {
        return Vec::new();
    };
    if k.tanggal_tindakan <= pulang {
        return Vec::new();
    }
    vec![Temuan {
        jenis: Pelanggaran::TanggalMelampauiPulang,
        pesan: format!(
            "Tanggal tindakan {} melewati tanggal pulang {}.",
            k.tanggal_tindakan, pulang
        ),
        konteks: vec![
            ("tanggal_tindakan", k.tanggal_tindakan.to_string()),
            ("tanggal_pulang", pulang.to_string()),
        ],
    }]
}

fn periksa_duplikasi(k: &KonteksGerbang) -> Vec<Temuan> {
    let mut terlihat: BTreeMap<String, Vec<&ItemResep>> = BTreeMap::new();
    for item in &k.items {
        terlihat.entry(item.kunci_duplikasi()).or_default().push(item);
    }
    terlihat
        .into_values()
        .filter(|baris| baris.len() >= 2)
        .map(|baris| {
            let id: Vec<String> = baris.iter().map(|i| i.id.to_string()).collect();
            Temuan {
                jenis: Pelanggaran::ItemTerduplikasi,
                pesan: format!(
                    "Baris resep memuat {}x {} pada ruang yang sama.",
                    baris.len(),
                    baris[0].nama
                ),
                konteks: vec![
                    ("nama", baris[0].nama.clone()),
                    ("ruang_id", baris[0].ruang_id.to_string()),
                    ("jumlah_baris", baris.len().to_string()),
                    ("item_ids", id.join(",")),
                ],
            }
        })
        .collect()
}

fn periksa_stok(k: &KonteksGerbang) -> Vec<Temuan> {
    let mut diminta: BTreeMap<String, (String, f64)> = BTreeMap::new();
    for item in &k.items {
        if item.kode_barang.is_empty() {
            continue;
        }
        let entri = diminta.entry(item.kode_barang.clone()).or_default();
        entri.0 = item.nama.clone();
        entri.1 += item.qty;
    }
    diminta
        .into_iter()
        .filter_map(|(kode, (nama, qty))| match k.stok.get(&kode) {
            None => Some(Temuan {
                jenis: Pelanggaran::StokTidakCukup,
                pesan: format!("Stok {nama} tidak tercatat sehingga jumlah tidak dapat dipastikan."),
                konteks: vec![("kode_barang", kode), ("nama", nama), ("diminta", format_angka(qty))],
            }),
            Some(tersedia) if *tersedia < qty => Some(Temuan {
                jenis: Pelanggaran::StokTidakCukup,
                pesan: format!(
                    "Jumlah {nama} diminta {}, stok tersedia {}.",
                    format_angka(qty),
                    format_angka(*tersedia)
                ),
                konteks: vec![
                    ("kode_barang", kode),
                    ("nama", nama),
                    ("diminta", format_angka(qty)),
                    ("tersedia", format_angka(*tersedia)),
                ],
            }),
            Some(_) => None,
        })
        .collect()
}

fn periksa_restriksi_hari(k: &KonteksGerbang) -> Vec<Temuan> {
    let hari = k.hari_pelayanan();
    k.items
        .iter()
        .filter_map(|item| {
            let diizinkan = k.restriksi_hari.get(&item.kode_barang)?;
            if diizinkan.contains(&hari) {
                return None;
            }
            Some(Temuan {
                jenis: Pelanggaran::RestriksiHari,
                pesan: format!(
                    "{} hanya boleh diberikan pada hari {}, sedangkan pelayanan dilakukan hari {}.",
                    item.nama,
                    nama_hari_banyak(diizinkan),
                    nama_hari(hari)
                ),
                konteks: vec![
                    ("item_id", item.id.to_string()),
                    ("kode_barang", item.kode_barang.clone()),
                    ("nama", item.nama.clone()),
                    ("hari_pelayanan", hari.to_string()),
                    ("hari_diizinkan", nama_hari_banyak(diizinkan)),
                ],
            })
        })
        .collect()
}

fn periksa_restriksi_variabel(k: &KonteksGerbang) -> Vec<Temuan> {
    k.items
        .iter()
        .filter_map(|item| {
            let syarat = k.restriksi_variabel.get(&item.kode_barang)?;
            let mut pelanggaran: Vec<String> = Vec::new();
            if let Some(minimal) = syarat.formularium
                && k.formularium_resep < minimal
            {
                pelanggaran.push(format!(
                    "memerlukan formularium {minimal} sedangkan resep berformularium {}",
                    k.formularium_resep
                ));
            }
            if !syarat.diagnosis.is_empty() && tidak_beririsan(&syarat.diagnosis, &k.diagnosis) {
                pelanggaran.push(format!(
                    "hanya diindikasikan untuk diagnosis {} yang tidak tercantum pada episode ini",
                    syarat.diagnosis.join(", ")
                ));
            }
            if !syarat.dpjp.is_empty() && tidak_beririsan(&syarat.dpjp, &k.dpjp) {
                pelanggaran.push(format!(
                    "hanya untuk DPJP {} yang tidak menjadi penanggung jawab pasien",
                    syarat.dpjp.join(", ")
                ));
            }
            if pelanggaran.is_empty() {
                return None;
            }
            Some(Temuan {
                jenis: Pelanggaran::RestriksiVariabel,
                pesan: format!("{}: {}.", item.nama, pelanggaran.join("; ")),
                konteks: vec![
                    ("item_id", item.id.to_string()),
                    ("kode_barang", item.kode_barang.clone()),
                    ("nama", item.nama.clone()),
                    ("pelanggaran", pelanggaran.join("; ")),
                ],
            })
        })
        .collect()
}

fn periksa_restriksi_dimensi(k: &KonteksGerbang) -> Vec<Temuan> {
    if k.restriksi_dimensi.is_empty() {
        return Vec::new();
    }
    k.items
        .iter()
        .filter_map(|item| {
            let atur = k.restriksi_dimensi.get(&item.kode_barang)?;
            let pelanggaran = pelanggaran_dimensi(k, atur);
            if pelanggaran.is_empty() {
                return None;
            }
            Some(Temuan {
                jenis: Pelanggaran::RestriksiDimensi,
                pesan: format!("{}: {}.", item.nama, pelanggaran.join("; ")),
                konteks: vec![
                    ("item_id", item.id.to_string()),
                    ("kode_barang", item.kode_barang.clone()),
                    ("nama", item.nama.clone()),
                    ("pelanggaran", pelanggaran.join("; ")),
                ],
            })
        })
        .collect()
}

/// Kumpulkan pelanggaran jenis kelamin dan usia satu item terhadap aturan dimensinya.
fn pelanggaran_dimensi(k: &KonteksGerbang, atur: &SyaratDimensi) -> Vec<String> {
    let mut pelanggaran: Vec<String> = Vec::new();
    if let Some(dipilih) = &atur.jenis_kelamin {
        match &k.jenis_kelamin_pasien {
            None => pelanggaran.push(
                "syarat jenis kelamin tidak dapat dipastikan karena data jenis kelamin pasien tidak dikenal".to_owned(),
            ),
            Some(milik) if milik != dipilih => pelanggaran.push(format!(
                "hanya untuk pasien {} sedangkan pasien ini {}",
                nama_kelamin(dipilih),
                nama_kelamin(milik)
            )),
            Some(_) => {}
        }
    }
    if let Some(usia) = k.usia_pasien {
        if let Some(minimal) = atur.usia_min
            && usia < minimal
        {
            pelanggaran.push(format!("minimal usia {minimal} tahun saat pasien {usia} tahun"));
        }
        if let Some(maksimal) = atur.usia_max
            && usia > maksimal
        {
            pelanggaran.push(format!("usia maksimum {maksimal} tahun saat pasien {usia} tahun"));
        }
    } else if atur.usia_min.is_some() || atur.usia_max.is_some() {
        pelanggaran.push("rentang usia tidak dapat dipastikan karena usia pasien tidak dikenal".to_owned());
    }
    pelanggaran
}

fn periksa_sisa_layanan(k: &KonteksGerbang) -> Vec<Temuan> {
    k.items
        .iter()
        .filter_map(|item| {
            let sisa = item.sisa_layanan?;
            if item.qty <= sisa {
                return None;
            }
            Some(Temuan {
                jenis: Pelanggaran::QtySisaLayanan,
                pesan: format!(
                    "{} diminta {} sedangkan sisa layanan hanya {}.",
                    item.nama,
                    item.qty_terformat(),
                    format_angka(sisa)
                ),
                konteks: vec![
                    ("item_id", item.id.to_string()),
                    ("nama", item.nama.clone()),
                    ("diminta", format_angka(item.qty)),
                    ("sisa_layanan", format_angka(sisa)),
                ],
            })
        })
        .collect()
}

fn periksa_asal_resep(k: &KonteksGerbang) -> Vec<Temuan> {
    k.items
        .iter()
        .filter_map(|item| {
            let sah = item
                .asal_resep
                .as_deref()
                .is_some_and(|a| !a.is_empty() && k.asal_resep_sah.contains(&a.to_owned()));
            if sah {
                return None;
            }
            let asal = item
                .asal_resep
                .as_deref()
                .filter(|a| !a.is_empty())
                .unwrap_or("(kosong)");
            Some(Temuan {
                jenis: Pelanggaran::AsalResep,
                pesan: format!("Asal resep {asal} pada {} tidak dikenali instalasi ini.", item.nama),
                konteks: vec![
                    ("item_id", item.id.to_string()),
                    ("nama", item.nama.clone()),
                    ("asal_resep", item.asal_resep.clone().unwrap_or_default()),
                ],
            })
        })
        .collect()
}

/// Tingkat pertama: hanya memberi tahu, tidak pernah menolak (perilaku `PeringatanResep`).
pub fn peringatan(k: &KonteksGerbang) -> Vec<Temuan> {
    let hari = k.hari_pelayanan();
    let mut temuan: Vec<Temuan> = Vec::new();
    for item in &k.items {
        if let Some(diizinkan) = k.restriksi_hari.get(&item.kode_barang)
            && !diizinkan.contains(&hari)
        {
            temuan.push(Temuan {
                jenis: Pelanggaran::RestriksiHari,
                pesan: format!("{} tidak lazim diberikan pada hari pelayanan ini.", item.nama),
                konteks: vec![
                    ("kode_barang", item.kode_barang.clone()),
                    ("nama", item.nama.clone()),
                    ("hari_pelayanan", hari.to_string()),
                ],
            });
        }
        let Some(syarat) = k.restriksi_variabel.get(&item.kode_barang) else {
            continue;
        };
        let mut catatan: Vec<String> = Vec::new();
        if let Some(minimal) = syarat.formularium
            && k.formularium_resep < minimal
        {
            catatan.push(format!("formularium minimal {minimal}"));
        }
        if !syarat.diagnosis.is_empty() && tidak_beririsan(&syarat.diagnosis, &k.diagnosis) {
            catatan.push(format!(
                "indikasi diagnosis {} tidak ditemukan",
                syarat.diagnosis.join(", ")
            ));
        }
        if !syarat.dpjp.is_empty() && tidak_beririsan(&syarat.dpjp, &k.dpjp) {
            catatan.push("DPJP prescribing tidak sesuai".to_owned());
        }
        if !catatan.is_empty() {
            temuan.push(Temuan {
                jenis: Pelanggaran::RestriksiVariabel,
                pesan: format!("{}: {}.", item.nama, catatan.join("; ")),
                konteks: vec![
                    ("kode_barang", item.kode_barang.clone()),
                    ("nama", item.nama.clone()),
                    ("catatan", catatan.join("; ")),
                ],
            });
        }
    }
    temuan
}

fn tidak_beririsan(syarat: &[String], milik: &[String]) -> bool {
    !syarat.iter().any(|s| milik.contains(s))
}

pub fn nama_hari(hari: i32) -> &'static str {
    match hari {
        1 => "Senin",
        2 => "Selasa",
        3 => "Rabu",
        4 => "Kamis",
        5 => "Jumat",
        6 => "Sabtu",
        7 => "Minggu",
        _ => "hari tak dikenal",
    }
}

fn nama_hari_banyak(hari: &[i32]) -> String {
    hari.iter().map(|h| nama_hari(*h)).collect::<Vec<_>>().join(", ")
}

fn nama_kelamin(kode: &str) -> &'static str {
    if kode == "L" { "laki-laki" } else { "perempuan" }
}

/// Angka terformat empat desimal tanpa nol berlebihan, seperti format lama.
pub fn format_angka(nilai: f64) -> String {
    let teks = format!("{nilai:.4}");
    if let Some(posisi) = teks.find('.') {
        teks[..posisi].to_owned() + teks[posisi..].trim_end_matches('0').trim_end_matches('.')
    } else {
        teks
    }
}
