# Catatan #012 — Eksekusi pertama Fase 4 (F4-03 sampai F4-07)

- **Dibuka**: 2026-12-10
- **Status**: `Berjalan`
- **Tugas terkait**: F4-03..F4-07 di `TUGAS.md`

## Keputusan pemilik (2026-12-10)
Pemilik menyetujui eksekusi pertama Fase 4 dilakukan sekarang, menindaklanjuti laporan bahwa
kode dan test F4-03..F4-07 sudah ditulis lengkap tanpa eksekusi (catatan #011). Penundaan
eksekusi dari aturan kerja #011 berakhir dengan keputusan ini. Rencana yang disetujui:
eksekusi Fase 4 sampai hijau, lalu lanjut Fase 5 (paritas data & persiapan cutover).

## Rencana kerja
1. Lingkungan: PATH cargo/laravel CLI, kontena `Mariadb` dan `Redis` menyala.
2. Kompilasi hijau (`cargo check`/`build`, `cargo fmt`).
3. `cargo clippy --all-targets -- -D warnings` hijau.
4. `cargo test` debug hijau, termasuk pemeriksa statis `batas_modul`, `paritas_skema`,
   `matriks_uji` (ketat bila syarat terpenuhi).
5. Suite performa mode release; luruskan angka kueri perkiraan dari #011.
6. Menyambung titik integrasi lintas modul (daftar di #011).
7. Perbarui status proses dan tugas di `TUGAS.md`.

## Yang dikerjakan
(diisi berlangsungnya pekerjaan)

## Hasil verifikasi
(diisi)

## Terblokir
(diisi)

## Lanjutan
(diisi)
