use laravel::event::Event;

/// Pasien baru saja didaftarkan dari halaman pasien. Modul lain ikut bereaksi lewat listener tanpa
/// dipanggil modul ini — misalnya `pendaftaran` yang mencatat nomor antrian (lama: satu kueri ke
/// tabel `antrian__pasiens` langsung dari controller pasien).
#[derive(Event)]
pub struct PasienDidaftarkan {
    pub pasien_id: i64,
}
