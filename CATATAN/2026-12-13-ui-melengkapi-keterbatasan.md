# Catatan #026 — Lengkapi keterbatasan: dokter admisi, pemilih pasien/dokter layanan khusus, lepas tempat tidur, halaman hilang

- **Dibuka**: 2026-12-13
- **Status**: `Berjalan` (semua keterbatasan dibangun; uji peramban pemilik pending)
- **Tugas terkait**: F5-09 di `TUGAS.md` (baru)
- **Konteks**: tindak lanjut #022/#023/#025 atas instruksi pemilik ("yang masih ada keterbatasan terus bangun juga"). Empat agen paralel: backend (prop `dokters` admisi, permintaan `dipenuhi` di papan, prop `pasiens`/`dokters` ICU/HD/radio/forensik/transplantasi), frontend rawat inap, pemilih ICU/HD/dll, halaman hilang (subspesialis-mapping, residensi, penelitian). Tutup periode payroll dikerjakan sesi ini langsung.

## Tujuan

1. Admisi bisa memilih dokter pengirim; papan tempat tidur memuat permintaan `dipenuhi` sehingga Lepas berfungsi pada baris yang benar.
2. ICU/HD/radioterapi/forensik/transplantasi memakai pemilih pasien/dokter, bukan input ID angka.
3. Halaman hilang dibangun: subspesialis-mapping (menu datamaster sudah menautkannya), residensi, penelitian.
4. Payroll bisa menutup periode dari UI.

## Yang dikerjakan

Dikerjakan empat agen paralel + integrasi sesi ini:

- **Backend** (agen A): prop `dokters` pada halaman admisi; `halaman_tempat_tidur` kini memuat permintaan `dipenuhi` dengan field `status`/`tempat_tidur_id`; prop `pasiens` (+`dokters` khusus visum) pada halaman ICU, HD, radioterapi, forensik, transplantasi (helper `pilihan_pasien()` pola jenazah).
- **Rawat inap** (agen B): select dokter pada form admisi mengisi `dokter_id` (null bila kosong); Lepas hanya tampil pada permintaan `dipenuhi`.
- **Pemilih layanan khusus** (agen C): `pasien_id` di ICU/HD/radioterapi/transplantasi dan `dokter_id` visum menjadi select dari prop baru (fallback input angka bila prop kosong). Penyimpangan: visum tidak punya kolom `pasien_id` di backend — blok select pasien yang dibuat agen di halaman forensik **dibuang saat integrasi** (identitas visum tetap nama/no_identitas manual; pemilih dokter dipertahankan).
- **Halaman hilang** (agen D): subspesialis-mapping (daftar berpaginasi, pasang/lepas via form pasangan karena backend hanya menyediakan `dokters_count`), residensi (jadwal + logbook + verifikasi), penelitian (daftar, buat usulan, ubah status).
- **Sesi ini langsung**: tombol Tutup Periode di payroll (POST `/sdm/payroll/{id}/tutup`, toast sukses); key kamus semua agen ditambahkan ke `bahasa.ts` (key ganda `prioritas`/`tanggalKeluar` dari batch agen dibuang, definisi sesi paralel dipertahankan); menu Residensi + Penelitian masuk grup SDM; label odontogram FormSoap diganti key kamus; prop `existing_odontogram_data` disambungkan (dari #023, sekalian di sesi ini sudah terpasang sebelumnya).

## Hasil verifikasi

- Backend: `cargo check` lolos; `cargo test --test batas_modul` 13 lolos (agen backend; memakai `CARGO_TARGET_DIR` terpisah karena exe server lama terkunci).
- Frontend: `npm run types:check` lolos penuh; `npm run check:fix` lolos (131 berkas, tanpa galat/warning); `npm run build` lolos, komponen baru (subspesialis-mapping, residensi, penelitian) terkonfirmasi di manifest.
- HTTP live (server direstart ke binari terbaru sesi ini): `/up` 200; rute baru `/datamaster/medis/subspesialis-mapping`, `/residensi`, `/penelitian`, `/rawat-inap/admisi`, `/rawat-inap/tempat-tidur`, `/icu`, `/forensik`, `/api/apotek/obat-tersedia` menjawab 302 ke login. Uji terautentikasi/peramban tetap menunggu pemilik.

## Lanjutan

- Uji manual pemilik atas semua perbaikan; setelah lolos tutup F5-08/F5-09.
