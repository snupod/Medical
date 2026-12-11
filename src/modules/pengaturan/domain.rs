//! Aturan pengaturan yang murni: pemaaf baca dan pilihan yang dibatasi, tanpa framework.

/// Penanda layanan luar yang dikelola lewat tombol alih, satu nilai satu definisi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    Bpjs,
    Satusehat,
    GudangUtama,
}

impl Toggle {
    /// Kode `toggle_type` yang dikirim frontend lama.
    pub fn dari_kode(kode: &str) -> Option<Self> {
        match kode {
            "toggleBPJS" => Some(Self::Bpjs),
            "toggleSatusehat" => Some(Self::Satusehat),
            "toggleGudangutama" => Some(Self::GudangUtama),
            _ => None,
        }
    }

    /// Menyalakan gudang utama memutus pemilihan database eksternal lain: keduanya
    /// menyediakan data barang yang sama.
    pub fn memutus_database_eksternal(self, sebelumnya: bool, baru: bool) -> bool {
        matches!((self, sebelumnya, baru), (Self::GudangUtama, false, true))
    }
}
