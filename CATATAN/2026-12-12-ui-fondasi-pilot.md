# Catatan #018 — UI fondasi + pilot vertikal (pengaturan, master)

- **Dibuka**: 2026-12-12
- **Status**: `Berjalan`
- **Tugas terkait**: F5-01 di `TUGAS.md` (baru)
- **Keputusan pemilik (sesi ini)**: UI ditulis baru dari nol (frontend lama **tidak** disalin, sesuai `AGENTS.md` proyek); mulai fondasi + pilot vertikal; Gerbang 2 (F3-03, #008) ditunda — keputusan di sana menyusul bila UI menyentuhnya.

## Tujuan

1. Fondasi frontend v2: layout, halaman auth (login, lupa/atur ulang/konfirmasi sandi, verifikasi email), dashboard.
2. Pilot vertikal: halaman pengaturan (identitas, tombol alih, kredensial, gudang utama) dan master (poli, asuransi, data umum) terhubung ke backend yang sudah `Selesai` di Fase 3/4.
3. Tanpa dependensi UI baru bila native + Tailwind cukup.

## Rencana

1. Kontrak backend dipetakan dari handler Rust + testnya (prop bersama, field, endpoint) → verifikasi: daftar prop/field tertulis di catatan ini.
2. Fondasi (`types`, layout, controls) + halaman auth + dashboard → verifikasi: `npm run types:check`, `npm run check`, `npm run build`.
3. Halaman pengaturan (route halaman baru di modul `pengaturan`; data lewat `/api/web-settings/*` yang ada) + master (poli, asuransi, data umum generik) → verifikasi sama + `cargo test` terkait + clippy bila backend tersentuh.
4. Uji jalan di peramban (dev server + login) bila memungkinkan.

## Yang dikerjakan

- Fondasi: `resources/js/types.ts` (prop bersama mengikuti `handle_inertia_requests.rs`), `layouts/AppLayout.tsx` + `GuestLayout.tsx`, `components/Controls.tsx` (field, tombol, flash), token warna brand di `app.css`. Tanpa dependensi baru.
- Auth: `pages/auth/{login,forgot-password,reset-password,confirm-password,verify-email}.tsx` memakai `<Form>` Inertia; dashboard di `pages/dashboard.tsx` (kartu per izin).
- Pengaturan: route halaman baru `GET /pengaturan` di modul `pengaturan` (`settings.view`); `pages/pengaturan/index.tsx` membaca/menyimpan lewat `/api/web-settings/*` yang ada (identitas + logo multipart, tiga toggle, kredensial BPJS/Satu Sehat, gudang utama) dengan header `X-XSRF-TOKEN` dari cookie.
- Master: `poli/index.tsx` (cari, paginasi, CRUD), `asuransi/index.tsx` (CRUD penuh), dan `components/DataUmum.tsx` generik dipakai 11 halaman data umum (9 satu kolom + golongan darah + pendidikan).
- Catatan `TUGAS.md` + catatan ini dibuka; F5-01 `Berjalan`.
- Halaman depan `/` (permintaan pemilik): tamu melihat halaman login, yang sudah masuk diarahkan ke `/dashboard`; test `sukses_akses_login_dari_akar` di `tests/akses/auth.rs`.
- Dwibahasa penuh antarmuka + pesan backend pilot: cookie `bahasa` (id/en) dibaca server sebagai prop `tampilan`; kamus `resources/js/bahasa.ts`; pesan flash/galat kustom modul pilot (akses, pengaturan, master) memilih teks lewat `kernel::bahasa::Bahasa` + `adaptor::bahasa::dari_request`. Modul lain menyusul bersama halaman UI-nya.
- Kelanjutan sesi (13 Des): desain auth/dashboard/pengaturan/notifikasi/profil/pengaturan-akun ala referensi (logo+wordmark, kartu split, panel Sesuaikan tema/warna/kepadatan/tata letak, dark mode, command palette Ctrl+K, sidebar collapsible + rail ikon, toast flash, modal tambah/edit/hapus, paginasi bernomor + filter, ikon FontAwesome CDN); CRUD backend baru `master_data_medis` (15 item medis) + halaman frontend Gudang; endpoint `/health` + alias `/up` dan stub `/v1/models`; migrasi dev `medisarva_v2` dijalankan sampai 219; akun admin pertama dibuat di database lokal (tidak masuk repo). Test baru ditulis (`master_data_medis`, `halaman_pengaturan`, login dari `/`) — eksekusi tetap ditunda sesuai instruksi pemilik. Rilis push: `0.2.0-alpha.1`.

## Hasil verifikasi

Belum.

## Keputusan dan alasan

| Keputusan | Alasan |
|---|---|
| Test tetap ditulis/dibangun selama UI dibuat, tetapi **tidak dijalankan dulu**; eksekusi ditunda sampai UI selesai (instruksi pemilik, 2026-12-12) | Siklus UI lebih cepat tanpa menunggu suite Rust; verifikasi penuh di akhir tahap UI |
| UI baru dari nol, bukan porting frontend lama | Keputusan pemilik sesi ini; perilaku backend adalah sumber kebenaran kontrak (prop/field/route), bukan halaman lama |
| Pilot = pengaturan + master | Backend Fase 3 sudah `Selesai`; tiga pola CRUD terbukti di sana |
| Gerbang 2 belakangan | Keputusan pemilik sesi ini |

## Terblokir

- Tidak ada.

## Lanjutan

- Selesaikan rencana di atas; tutup catatan dan perbarui `TUGAS.md`.
