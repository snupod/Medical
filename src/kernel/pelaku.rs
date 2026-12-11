//! Pelaku proses: pengguna yang menyimpan atau mengubah data. Namanya adalah stempel audit pada
//! kolom `user_input` di tabel transaksional, seperti trait `HasUserInput` aplikasi lama.

/// Pengguna yang menjalankan proses; namanya tercatat sebagai stempel audit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pelaku {
    pub nama: String,
}
