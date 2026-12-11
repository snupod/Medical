//! Event modul `pelayanan`: perubahan antrean pelayanan yang diikuti modul lain — utama
//! `bridging` yang meneruskan tahapnya ke Antrean PCare BPJS.

use laravel::event::Event;

/// Tahap antrean satu kunjungan berubah; pendengar `bridging` meneruskannya ke Antrean PCare.
#[derive(Event)]
pub struct AntrianPelayananDiperbarui {
    pub nomor_register: String,
    pub no_rawat: String,
    pub kejadian: String, // "hadir" | "dilayani" | "selesai_perawat" | "selesai_dokter" | "selesai_bidan"
}

/// Rujukan baru diterbitkan pelayanan; pendengar modul `bridging` meneruskannya ke PCare.
#[derive(Event)]
pub struct RujukanPelayananDikirim {
    /// Identitas kunjungan v2 (semua tabel pelayanan memakai nomor register sebagai no_rawat).
    pub nomor_register: String,
    /// Fasilitas tujuan rujukan.
    pub tujuan: String,
}
