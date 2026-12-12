//! Bahasa antarmuka pilihan pengguna (id bawaan, en alternatif), dibaca dari cookie
//! `bahasa` yang ditulis panel Sesuaikan. Murni: tanpa framework.

/// Bahasa pesan yang ditampilkan backend (flash, galat validasi kustom, pesan JSON).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bahasa {
    Id,
    En,
}

impl Bahasa {
    /// Bahasa dari isi cookie `bahasa`; nilai tak dikenal kembali ke Indonesia.
    pub fn dari(isi: Option<&str>) -> Self {
        match isi {
            Some("en") => Self::En,
            _ => Self::Id,
        }
    }

    /// Pilih teks menurut bahasa ini.
    pub fn pilih(self, indonesia: &'static str, english: &'static str) -> &'static str {
        match self {
            Self::Id => indonesia,
            Self::En => english,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Bahasa;

    #[test]
    fn pilih_teks_sesuai_bahasa() {
        assert_eq!(Bahasa::Id.pilih("Masuk", "Sign in"), "Masuk");
        assert_eq!(Bahasa::En.pilih("Masuk", "Sign in"), "Sign in");
    }

    #[test]
    fn cookie_tak_dikenal_kembali_ke_indonesia() {
        assert_eq!(Bahasa::dari(Some("en")), Bahasa::En);
        assert_eq!(Bahasa::dari(Some("xx")), Bahasa::Id);
        assert_eq!(Bahasa::dari(None), Bahasa::Id);
    }
}
