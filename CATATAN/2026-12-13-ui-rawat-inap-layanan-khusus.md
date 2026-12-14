# Catatan #025 — UI rawat inap dan layanan khusus (ambulans, CSSD, bank darah, jenazah, laundry, ICU/HD, radioterapi, forensik, transplantasi)

- **Dibuka**: 2026-12-13
- **Status**: `Berjalan` (semua agen + integrasi + verifikasi selesai; uji peramban pemilik pending)
- **Tugas terkait**: F5-08 di `TUGAS.md` (baru)
- **Konteks**: lanjutan UI baru (#022–#024). Pemilik meminta halaman rawat inap, ambulans, dan layanan khusus lain dibuat; dikerjakan tiga agen paralel (rawat inap, layanan operasional CRUD, ICU/HD/radio/forensik/transplantasi), integrasi menu+kamus oleh sesi ini.

## Tujuan

1. Rawat inap: admisi (masuk/pulang/batal pulang), papan tempat tidur (kohirkan/lepas), mutasi ruang, tarif kamar (CRUD), rekonsiliasi obat.
2. Layanan operasional (pola CRUD bersama): ruang layanan khusus, CSSD, bank darah, jenazah (+serah terima keluar), ambulance, laundry.
3. ICU (penilaian), HD (jadwal+selesai/batal), radioterapi (fraksi), forensik (visum+final), transplantasi (antrean+pencocokan).
4. Menu grup Rawat Inap dan Layanan Khusus dengan izin rutenya masing-masing.

## Yang dikerjakan

Dikerjakan tiga agen paralel, diintegrasikan sesi ini (kamus + menu + verifikasi):

- **Rawat inap** (agen A): 5 halaman di `pages/module/rawat-inap/` — admisi (baru/pulangkan/batal pulang), tempat tidur (papan kosong, kohirkan, lepas), mutasi (catat + daftar berpaginasi), tarif kamar (CRUD), rekonsiliasi obat (saring pendaftaran, daftar per titik, form obat dinamis). Catatan agen: backend tidak menyediakan daftar dokter pada halaman admisi (select dokter dilewati, `dokter_id` tak dikirim) dan `lepas` mensyaratkan permintaan berstatus `dipenuhi` padahal daftar hanya memuat yang `kosong` — tombol Lepas disediakan, penolakan server tampil sebagai galat.
- **Layanan operasional** (agen B): komponen bersama baru `components/CrudLayanan.tsx` (daftar + cari `q` debounce, modal tambah/ubah lewat POST karena rute ubah backend memang POST, hapus, pintasan `/`/`N`/`Esc`) dan 6 halaman tipis: ruang layanan khusus, CSSD, bank darah, jenazah (termasuk aksi keluar Diambil/Dimakamkan), ambulance (supir dari pegawai), laundry.
- **ICU/HD/radioterapi/forensik/transplantasi** (agen C): 5 halaman — penilaian ICU, jadwal HD (+selesai/batal), fraksi radioterapi (+selesai/batal), visum (+finalkan), antrean transplantasi (+pencocokan donor). `pasien_id`/`dokter_id` masih input numerik karena backend tidak menyertakan pemilih pada halaman-halaman ini.
- **Integrasi sesi ini**: key kamus ketiga agen ditambahkan ke `bahasa.ts` (grup, rawat inap, layanan operasional, ICU/HD/radio/forensik/transplantasi); key ganda `prioritas` dan `tanggalKeluar` dari batch agen dibuang (definisi sesi paralel dipertahankan); menu grup **Rawat Inap** (5 item, gerbang `rawat_inap.view`/`rawat_inap.rekonsiliasi`) dan **Layanan Khusus** (11 item, gerbang `*.view` masing-masing) dipasang di `AppLayout.tsx` dan ikut pencarian Ctrl+K.

## Hasil verifikasi

- `npm run types:check` — lolos penuh (setelah key ganda `prioritas`/`tanggalKeluar` dibuang dan 77 key baru terdaftar).
- `npm run check:fix`/`check` — lolos: 127 berkas tanpa galat/warning.
- `npm run build` — lolos; ke-16 komponen halaman terkonfirmasi ada di `public/build/manifest.json`.
- HTTP live: server dev yang sempat mati dinyalakan ulang sesi ini (binari terbaru, port 8000, log di `%TEMP%\opencode\medisarva-v2-serve*.log`); `GET /up` 200 dan ke-16 rute baru menjawab 302 ke `/login` (rute terdaftar di belakang auth + gerbang modul).
- Backend tidak diubah sesi ini (test Rust tidak dijalankan ulang).

## Lanjutan

- Uji manual pemilik atas alur admisi sampai pulang dan tiap layanan khusus.
