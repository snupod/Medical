//! Izin seorang pengguna: peran yang dipegangnya dan nama izin yang berasal dari peran itu.
//!
//! Rust murni. Pemuatannya dari database ada di modul `akses`; hasilnya diperiksa di sini.

use std::collections::BTreeSet;

use super::galat::{Galat, JenisGalat};

/// Izin pengguna pada satu permintaan. Dimuat sekali, lalu setiap pemeriksaan membacanya dari
/// memori, bukan menggali database ulang.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IzinPengguna {
    peran: Vec<String>,
    izin: BTreeSet<String>,
}

impl IzinPengguna {
    /// Susun dari pasangan nama peran → nama izin peran itu. Peran dicatat berurutan seperti
    /// diberikan, termasuk yang belum punya izin; nama izin yang sama dari dua peran dihitung sekali.
    pub fn baru(peran: impl IntoIterator<Item = (String, Vec<String>)>) -> Self {
        let mut hasil = Self::default();

        for (nama, izin) in peran {
            hasil.izin.extend(izin);
            hasil.peran.push(nama);
        }

        hasil
    }

    /// Apakah pengguna berizin `nama` (`domain.aksi`)?
    pub fn boleh(&self, nama: &str) -> bool {
        self.izin.contains(nama)
    }

    /// Beri satu izin tambahan di luar peran (override per pengguna di modul `akses`).
    pub fn beri(&mut self, nama: impl Into<String>) {
        self.izin.insert(nama.into());
    }

    /// Cabut satu izin yang datang dari peran (override per pengguna di modul `akses`).
    pub fn cabut(&mut self, nama: &str) {
        self.izin.remove(nama);
    }

    /// Nama peran yang dipegang, berurutan seperti diberikan.
    pub fn peran(&self) -> &[String] {
        &self.peran
    }

    /// Seluruh nama izin, terurut dan tanpa ganda.
    pub fn daftar(&self) -> impl Iterator<Item = &str> {
        self.izin.iter().map(String::as_str)
    }
}

/// Izinkan bila pengguna berizin `nama`; jika tidak, gagal dengan kategori `TidakBerizin`.
pub fn periksa(izin: &IzinPengguna, nama: &str) -> Result<(), Galat> {
    if izin.boleh(nama) {
        Ok(())
    } else {
        Err(Galat::baru(
            JenisGalat::TidakBerizin,
            "Anda tidak memiliki izin untuk tindakan ini.",
        ))
    }
}
