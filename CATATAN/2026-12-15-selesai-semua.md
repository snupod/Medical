# Catatan #030 — Selesai semua sisa pekerjaan

- **Dibuka**: 2026-12-15
- **Status**: `Selesai`
- **Tugas terkait**: F3-03, F5-01–F5-10, proses `master_data_medis`, revisi R-01/R-07/R-08/R-16, fitur cetak/ekspor/realtime/rencana klinis di `TUGAS.md`

## Tujuan

Instruksi pemilik "selesaikan semua dengan agen" atas inventaris sisa pekerjaan
per 2026-12-15: Gerbang 2 (F3-03), uji peramban Fase 5 (F5-01–F5-10), proses
`master_data_medis` (`Uji`), revisi terbuka R-01/R-07/R-08/R-16, dan fitur
tertunda di dalam proses `Selesai` (PDF ×5, ekspor SIRS, WebSocket gudang,
rencana klinis rawat inap). Dikerjakan 4 agen paralel (area disjoint;
`TUGAS.md`/`CATATAN` hanya diurus sesi utama), lalu diintegrasikan dan
diverifikasi penuh sesi ini.

## Yang dikerjakan

### Agen A — verifikasi backend (+ sesi utama)

- `master_data_medis`: test dieksekusi, 4/4 lolos (paket master 21/21) tanpa
  perbaikan kode → dipromosikan `Uji` → `Selesai` di `TUGAS.md`.
- **R-01**: bersih di v2 — nol rute `/test/pdf`; jalur PDF satu-satunya
  (persetujuan pasien) ter-autentikasi dan berizin. Tak ada kode ditambah.
- **R-07**: `kumpulan_episode()` di `src/modules/laporan/actions.rs` praktis
  tanpa batas atas (konstanta Julian day ≈ tahun 8660) dan tanpa batas bawah;
  diperbaiki ke rentang bulan berjalan + saringan `tanggal_keluar IS NULL OR
  >= awal_bulan`. Sesi utama menyelesaikan sisanya: `keadaan_tidur()` kini
  2 kueri `count()` (total + berstatus `terisi`), bukan memuat semua baris
  `TempatTidur` untuk dihitung di Rust. Tanggal laporan sudah bertipe `date`;
  tak ada controller yatim.
- **R-08**: per tabel dipastikan mana yang dibuat ulang (lihat baris R-08 di
  `TUGAS.md`); tak ada tabel duplikat terbuat. Lima klaim yatim di `DAFTAR`
  (`radiologis`, `odontograms`, `odontogram_details`, `pelayanan_rujukans`,
  `rujukans`) dipindah sesi utama ke `TABEL_TIDAK_DIBUAT_ULANG` dengan alasan;
  akuntansi `seluruh_tabel_aplikasi_lama_tercatat` tetap hijau.

### Agen B — cetak 5 dokumen + realtime gudang

- Tanpa generator PDF server (Cargo.toml tanpa crate PDF/spreadsheet;
  preseden v2 = PDF persetujuan pasien dibuat frontend). Tiap dokumen:
  aksi `data_cetak` tipis di modul pemilik + halaman `cetak.tsx` dengan
  kerangka bersama `resources/js/components/Cetak.tsx` (`window.print()`,
  `@page` per ukuran): faktur pembelian A4 portrait, faktur pengiriman
  A4 landscape, nomor antrean `80mm 100mm`, copy resep A5 portrait,
  bill kasir A5 landscape. Stub "belum tersedia" resep diganti jalur cetak.
  Tautan Cetak ditambah di halaman terkait; flash rincian antrean online
  kini diteruskan ke frontend.
- Realtime gudang: `src/modules/gudang/realtime.rs` meniru
  `pendaftaran/realtime.rs` (tokio broadcast + SSE in-process);
  `GET /api/gudang/aliran` berkabar saat permintaan kirim/konfirmasi/proses/
  terima/tolak berubah; dua halaman permintaan mengonsumsi via
  `router.reload()`. `ponytail:` satu proses — multi-proses pindah ke
  Redis pub/sub tanpa mengubah pemanggil.
- 10 test backend baru (sukses+gagal per endpoint cetak).

### Agen C — ekspor SIRS + rencana klinis

- Ekspor SIRS: `GET /sirs/{laporan}/ekspor` mengunduh **CSV** satu laporan
  (BOM UTF-8, pemisah `;`, header Indonesia); tombol Unduh di halaman SIRS.
  Keputusan sadar tanpa dependensi baru — jalur naik kelas ke XLSX tinggal
  mengganti `csv_laporan()` bila pemilik mau menambah crate spreadsheet.
- Rencana klinis: tabel `rawat_inap_rencanas` sudah milik v2 (migrasi lama
  pun tak pernah punya endpoint). Ditambah `POST /rawat-inap/rencana`
  (izin `rawat_inap.planning`) berlapis domain→aksi→handler sesuai modul;
  pasien diturunkan dari pendaftaran, status selalu `proses` dari server.
  UI dokter frontend **tidak** dikerjakan sesi ini (di luar mandat endpoint).

### Agen D — uji peramban Fase 5

- Backend+vite dijalankan, login dev, semua rute F5-01–F5-10 diuji render.
  5 bug kecil diperbaiki: prop `daftarHargaJualsKliniks` (halaman kosong),
  500 resep→404 baku, nama handler SSE gudang bentrok pendaftaran
  (`aliran`→`aliran_permintaan`), ikon SVG profil dibungkus `<svg>`,
  6 galat types jurnal akuntansi (kunci kamus + import `router`).
- Tak terjangkau penuh secara wajar: SOAP per kunjungan (tabel kosong di DB
  dev; handler redirect wajar), endpoint panel JSON merespons benar.
  Sandi admin dev yang sempat direset untuk uji dipulihkan persis.

### Integrasi sesi utama

- 2 galat clippy pre-existing (`needless_question_mark` bedah/obstetri #027)
  dan 1 di test ekspor diperbaiki mekanis → clippy `-D warnings` hijau.
- Bug laten ditemukan via full test: 4 test `sdm_dokter_jadwal` gagal karena
  handler jadwal memakai `request.accepts()` — framework mengembalikan true
  bila header Accept absen (test client `form()` tak mengirimnya) sehingga
  form biasa dibalas JSON, bukan redirect. Diperbaiki ke `prefers()` (None
  bila Accept absen). Test sdm_payroll 53/53 lolos setelahnya.
- Suite performa release: 100 assert hitungan bergeser (warisan +1 kueri
  `user_permissions` #021 per request terautentikasi, +1 lagi sesudah
  `keadaan_tidur` 2 kueri pada jalur laporan). Semua ekspektasi diperbarui
  ke hasil ukur dan pesan "terukur ulang 2026-12-15 (#030)"; 7 angka kueri
  di `TUGAS.md` disamakan. Dua galat latensi seeder pada run pertama
  (p95 219/895 ms) adalah dingin-cache sesaat — run berikutnya 14,7/32,6 ms.
- Keputusan Gerbang 2 dicatat di #008; F3-03 dan F5-01–F5-10 ditandai
  `Selesai` beserta bukti; anotasi basi "belum diverifikasi (#017)" (92
  baris) dibersihkan karena #017 sudah mengeksekusi penuh.
- Koleksi Postman diregenerasi: 447 → **455 permintaan** (8 rute baru sesi
  ini), `POSTMAN/bangun.cjs` diformat bersih. Unggah ulang ke Postman
  workspace belum dilakukan sesi ini (kredensial pemilik).

## Hasil verifikasi

- `cargo test` debug + `MATRIKS_UJI_HARUS_SELESAI=1`: **814 lolos / 0 gagal /
  144 ignored** (132 di antaranya suite performa). Matriks ketat hijau
  (128 proses kini seluruhnya `Selesai`).
- Suite performa release: **132/132 lolos** dalam anggaran (baca 50 ms,
  tulis 150 ms, laporan 1.000 ms p95).
- `cargo fmt --check` bersih; `cargo clippy --all-targets -- -D warnings` hijau.
- Frontend: `types:check` lolos, `build` lolos; `npm run check` gagal hanya
  pada 5 berkas `diagram-web/*` (WIP tak ter-track sesi diagram #029, bukan
  kode proyek) — jalankan `npm run check:fix` sebelum folder itu di-commit.
- Uji peramban: seluruh rute F5 render OK setelah 5 perbaikan agen D;
  halaman cetak baru terverifikasi build + test backend (uji visual cetak
  pemilik pending seperti biasa).

## Keputusan dan alasan

| Keputusan | Alasan |
|---|---|
| Gerbang 2: semua usulan diterima (instruksi pemilik 2026-12-15) | Menutup F3-03; pola pilot sudah dipakai seluruh Fase 4 tanpa keberatan |
| R-16: sinkronisasi antarklinik tidak diporting | Perilaku lama yang sebenarnya selalu gagal (rute penerima tak pernah terdaftar); bangun sebagai fitur baru bila kelak dibutuhkan |
| Cetak dokumen = halaman frontend + `window.print()` | Tanpa dependensi PDF baru; konsisten preseden persetujuan pasien; ukuran kertas `@page` menyamai DomPDF lama |
| Ekspor SIRS = CSV titik koma + BOM | Tanpa crate spreadsheet baru; Excel lokal membuka benar; upgrade XLSX terlokalisir di satu fungsi |
| Realtime gudang = SSE in-process | Pola pendaftaran yang sudah terbukti; WebSocket/Reverb memang tak dipakai proyek |
| Angka performa diukur ulang, bukan dilonggarkan | Anggaran tak berubah; yang bergeser adalah hitungan eksak akibat fitur #021 + perbaikan R-07 |

## Terblokir

- Tidak ada untuk kode. Dua hal administratif pemilik: format
  `diagram-web/` sebelum di-commit (`npm run check:fix`), dan unggah ulang
  koleksi Postman 455 permintaan bila berkenan.

## Lanjutan

- Tidak ada tugas tersisa di `TUGAS.md`: seluruh proses dan tugas berstatus
  `Selesai`. Pekerjaan berikutnya adalah sesi baru (fitur/keputusan baru).
