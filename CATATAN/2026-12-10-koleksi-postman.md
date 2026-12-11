# Catatan #013 — Koleksi Postman medisarva-v2

- **Dibuka**: 2026-12-10
- **Status**: `Selesai`
- **Tugas terkait**: di luar daftar TUGAS.md (permintaan pemilik); tidak mengubah kode aplikasi

## Yang dikerjakan
Koleksi Postman untuk medisarva-v2 dibangun dari kode sumber dan diunggah ke Postman.

1. **Sumber rute.** Aplikasi belum bisa dikompilasi (F4-03..F4-07, 248 galat `cargo check`,
   sesuai keadaan di catatan #011/#012), sehingga `route:list` belum bisa dipakai. Daftar rute
   diambil langsung dari kode sumber: `src/routes/web.rs`, `src/routes/api.rs`, dan
   `src/modules/*/handlers.rs` (termasuk `akses/auth.rs`, `master/*.rs`, `pasien/handlers.rs`).
   Prefix gabungan tiap grup dibaca dari pemanggilan `.prefix(..)` bersarang.
2. **Generator.** `POSTMAN/bangun.cjs` (Node, `require` — bukan ESM karena `package.json`
   proyek `"type": "module"`) memuat peta rute dan menulis
   `POSTMAN/medisarva-v2.postman_collection.json` (skema v2.1.0). Jalankan `node bangun.cjs`
   di folder `POSTMAN/` bila rute berubah; perbarui peta rute di skrip itu.
3. **Isi koleksi.** 17 folder sesuai modul, 447 permintaan. Setiap permintaan diberi deskripsi
   (tujuan, izin yang menjaganya, revisi R-* yang relevan). Halaman Inertia (GET non-/api)
   dikirim dengan `X-Inertia: true` agar balasannya JSON prop, bukan HTML. Auth memakai sesi
   cookie (bukan token): skrip prarequest tingkat koleksi mengirim `X-XSRF-TOKEN` dari cookie
   `XSRF-TOKEN` dan header `Accept: application/json`.
4. **Endpoint khusus.** 10 endpoint `/api/gudang-utama|klinik` diberi header
   `Authorization: Bearer {{gudang_api_key}}` (R-05, isi dari `GUDANG_API_KEY` .env).
   `GET /monitor/{kategori}` dan tiga rute `/pendaftaran-online` ditandai publik (tanpa login).
5. **Unggah.** Koleksi dibuat lalu isinya diganti lewat REST API Postman
   (`PUT /collections/{uid}` dengan `X-Api-Key`) ke workspace **Personal Workspace**
   (`7bd7df82-…`), UID `48628912-ace08fa3-20de-46a4-a809-ea10a91dac0d`. Terverifikasi baca-balik:
   17 folder, 447 permintaan.

## Cara pakai (dibagikan ke pemilik)
1. Buka koleksi **medisarva-v2** di Postman (Personal Workspace).
2. Isi variabel koleksi: `base_url` (bawaan `http://localhost:8000`), `username`, `password`,
   dan `gudang_api_key` (dari `.env`).
3. Jalankan `GET /sanctum/csrf-cookie` (folder 01), lalu `POST /login`. Cookie sesi tersimpan.
4. Request berikutnya otomatis mengirim token CSRF dari cookie.

## Hasil verifikasi
- `medisarva-v2.postman_collection.json` valid JSON, 17 folder / 447 permintaan.
- Baca-balik dari API Postman cocok (17 folder, 447 permintaan, deskripsi utuh).

## Terblokir
Tidak ada. Isi body permintaan belum diberikan (kecuali login) — tiap endpoint punya
`Valid<T>` sendiri; lihat `src/modules/<modul>/`. Bisa dilengkapi menyusul bila diminta.

## Lanjutan
- Saat eksekusi F4-03..F4-07 hijau dan rute berubah, jalankan ulang `POSTMAN/bangun.cjs`.
- Bila koleksi jadi rujukan QA, pertimbangkan environment Postman terpisah (lokal vs server uji).
