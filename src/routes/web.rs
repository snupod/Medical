use laravel::http::NoContent;
use laravel::prelude::*;

use crate::modules::{
    akses, akuntansi, apotek, bridging, gudang, kasir, laporan, layanan_khusus, master, pasien, pelayanan, pendaftaran,
    penunjang, program_kesehatan, rawat_inap, sdm_payroll,
};

pub fn routes(route: &mut Router) {
    // Login, logout, pengaturan ulang sandi, konfirmasi sandi, dan verifikasi email.
    akses::routes(route);

    // Halaman dan data induk yang diautentikasi dengan sesi.
    master::routes(route);

    // Data pasien; rute `/api/pasien/*` miliknya juga memakai sesi (R-03).
    pasien::routes(route);

    // Pegawai, lisensi, pemetaan, payroll, residensi, dan penelitian.
    sdm_payroll::routes(route);

    // Stok, permintaan, pembelian, pengeluaran, opname, aset, dan gudang utama.
    gudang::routes(route);

    // Jurnal umum dan bagan akun.
    akuntansi::routes(route);

    // Kunjungan, antrean, anjungan, dan pendaftaran online.
    pendaftaran::routes(route);

    // Admisi, tempat tidur, mutasi, dan tarif kamar.
    rawat_inap::routes(route);

    // Alur kunjungan: SOAP, rujukan, permintaan, dan visite.
    pelayanan::routes(route);

    // Laboratorium, radiologi, dan gizi.
    penunjang::routes(route);

    // Resep, gerbang keselamatan, stok, dan depo farmasi.
    apotek::routes(route);

    // ICU, CSSD, bank darah, jenazah, ambulans, laundry, radioterapi, forensik, transplantasi.
    layanan_khusus::routes(route);

    // KIA, KB, imunisasi, kesling, surveilans, SPM, dan PIS-PK.
    program_kesehatan::routes(route);

    // Kasir: faktur, tagihan, billing, dana, dan tutup kas.
    kasir::routes(route);

    // Bridging: SEP BPJS, jejak, Satu Sehat, INA-CBG, dan berkas klaim.
    bridging::routes(route);

    // Laporan: antrean SIRS dan indikator hunian.
    laporan::routes(route);

    // Alias `/up` untuk pemeriksa yang memakai path bawaan lama; yang bawaan framework
    // (cek boot sungguhan) kini ada di `/health`.
    route.get("/up", || async {
        Response::new("<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>Application up</title></head><body></body></html>")
    });

    // Menyegarkan cookie `XSRF-TOKEN` setelah sesi kedaluwarsa. Nama lamanya dipertahankan
    // karena frontend memanggilnya ketika menerima 419.
    route.get("/sanctum/csrf-cookie", || async { NoContent });

    // Klien kompatibel-OpenAI yang salah menunjuk ke port aplikasi ini mem polling
    // daftar model; jawab daftar kosong yang valid agar tidak membanjiri log 404.
    // Aplikasi ini bukan server AI, jadi memang tidak ada model yang dilayani.
    route.get("/v1/models", || async {
        Json(serde_json::json!({ "object": "list", "data": [] }))
    });

    route.fallback(async || laravel::abort_with(404, "Halaman tidak ditemukan."));
}
