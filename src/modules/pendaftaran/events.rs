//! Event modul `pendaftaran`: perubahan kunjungan yang diikuti modul lain — utama `pelayanan`
//! yang mencatat tahapan atas tabelnya sendiri dan `bridging` yang menghimpun kunjungan.

use laravel::event::Event;

/// Kunjungan baru tercatat; lama pendaftaran menulis status daftar langsung ke tabel tahap
/// pelayanan, kini pendengar modul `pelayanan` yang menulisnya.
#[derive(Event)]
pub struct PendaftaranTercatat {
    pub pendaftaran_id: i64,
    pub pasien_id: i64,
    pub nomor_register: String,
    /// Teks `YYYY-MM-DD HH:MM:SS`.
    pub tanggal: String,
}

/// Pasien ditandai hadir di loket; pendengar `pelayanan` menaikkan status daftar menjadi 2.
#[derive(Event)]
pub struct PendaftaranHadir {
    pub pendaftaran_id: i64,
    pub nomor_register: String,
    /// Teks `YYYY-MM-DD HH:MM:SS`.
    pub tanggal: String,
}

/// Kunjungan dibatalkan dan barisnya dihapus; pendengar `pelayanan` menghapus tahapannya.
#[derive(Event)]
pub struct PendaftaranDibatalkan {
    pub nomor_register: String,
}

/// Antrean dipanggil pada satu tahap (`pendaftaran`, `perawat`, atau `dokter`); pendengar
/// `pelayanan` mencatat tahapnya beserta waktu panggilan dokter.
#[derive(Event)]
pub struct PendaftaranDipanggil {
    pub nomor_register: String,
    pub tahap: String,
}
