# Catatan #029 — Diagram web interaktif (folder diagram-web/)

- **Dibuka**: 2026-12-14
- **Status**: `Selesai` (statis; uji visual pemilik pending)
- **Tugas terkait**: lanjutan #028; tidak ada entri `TUGAS.md` baru

## Tujuan

Pemilik meminta diagram bentuk web seperti GitDiagram untuk medisarva-v2,
di folder baru saja.

## Yang dikerjakan

- Folder baru `diagram-web/` (vanilla HTML/CSS/JS, tanpa build/deps):
  `index.html`, `style.css`, `app.js`, `data.js`, `build-data.mjs`, `README.md`.
- Kanvas SVG interaktif: 17 modul urut dependensi + node pengguna/frontend/
  publik/API gudang/kernel/adaptor/MariaDB/Redis/layanan luar; zoom roda +
  tombol, pan seret, sorot koneksi saat hover.
- Klik modul → panel detail: deskripsi, 128 proses & 269 tabel dari
  `src/modul.rs`, navigasi modul dasar/lanjut. Pencarian modul/proses/tabel.
  Toggle Dependensi Modul / Alur Klinis (9 tahap bernomor). Tab Mermaid:
  salin + unduh `.mmd`.
- `build-data.mjs` mem-parsing `../src/modul.rs` → `data.js`
  (17 modul, 128 proses, 269 tabel terverifikasi).

## Hasil verifikasi

- `node --check app.js` + `build-data.mjs` lolos; hitungan generator cocok
  dengan pembacaan manual `modul.rs`.
- Server statis lokal: `/`, `app.js`, `data.js`, `style.css` semua 200.
- Uji visual peramban: pending pemilik (server jalan di port 8791 sesi ini).
- Revisi atas umpan balik pemilik (screenshot GitDiagram asli): layout
  diganti meniru persis — 5 grup berwarna ACCESS AND PLATFORM /
  CLINICAL SERVICES / HOSPITAL OPERATIONS / PATIENT ENCOUNTERS /
  EXTERNAL INTEGRATION, node pill judul + nama berkas (`handlers.rs`/
  `mod.rs` sesuai berkas nyata tiap modul), edge ortogonal berlabel
  ("uses", "routes to", "reads visits", …), lingkaran Hospital staff.
  17 modul asli tetap jadi node. Screenshot peramban sesi ini
  terverifikasi: grup tak tumpang tindih, judul muat.
- Revisi kedua (umpan balik pemilik: kurang detail per modul, tumpang
  tindih, tak ada alur pasti): layout grup dibuang. Kini satu alur
  tunggal bernomor 1–17 (urutan `DAFTAR` di `modul.rs`) dibaca
  kiri→kanan lalu turun baris; edge hanya antar-nomor berurutan
  (lurus dalam baris, satu siku di pita kosong antarbaris) sehingga
  mustahil menyilang node. Tiap node memuat detail langsung:
  nomor, nama modul, grup, jumlah proses/tabel, deskripsi 2 baris,
  4 proses pertama + "+N lain — klik". Klik tetap membuka panel
  lengkap. Kernel/adaptor/MariaDB/Redis/layanan luar jadi strip
  infrastruktur bersama di bawah alur, tanpa edge menyilang.
  Toggle Alur Klinis menyusun ulang grid menurut 9 tahap klinis.
  Screenshot peramban terverifikasi: nol tumpang tindih.
- Revisi ketiga (pemilik: bentuk pohon proses): pohon akar→modul→
  proses interaktif (klik membentangkan cabang). Bug klik ditemukan &
  diperbaiki: `setPointerCapture` me-retarget `pointerup` ke `<svg>`
  sehingga node tak terdeteksi — kini node disimpan saat `pointerdown`.
- Revisi keempat (pemilik: alur arsitektur seperti login → dashboard →
  menu lain): flowchart perjalanan pengguna sebagai tulang utama.
- Revisi kelima (pemilik: panel overview tak perlu): statistik, daftar
  1–17, catatan rute, dan cara regen dibuang dari panel; tersisa
  penjelasan singkat.
- Revisi keenam (pemilik: jabarkan per submodul): tiap modul pada alur
  dijabarkan menjadi kotak-kotak submodul (satu proses = satu submodul)
  berurutan di bawah judul modulnya, masing-masing bermeta UI halaman
  Inertia / rute / tabel yang cocok (pencocokan kata kunci terhadap
  data hasil generate; `routePaths` ditambahkan ke `build-data.mjs`).
  Menu pendukung (master, pengaturan, sdm, gudang, akuntansi, program,
  layanan khusus) dan cabang kanan (pemulihan akses, publik, SEP)
  sama-sama dijabarkan per submodul di kolom samping.
  Screenshot akhir terverifikasi: 154 node, nol tumpang tindih.
- Revisi ketujuh (pemilik: jalur relasi master ke modul lain): bus
  vertikal di gutter kosong — master (8 cabang bernomor: pasien,
  pendaftaran, pelayanan, penunjang, apotek, rawat_inap, kasir,
  sdm_payroll), pengaturan (→ gudang, → bridging), sdm_payroll
  (→ pendaftaran, → pelayanan), akses (bus kanan → semua modul alur).
  Nomor bus cocok daftar "Jalur relasi memakai" di panel. Screenshot
  terverifikasi: 27 segmen bus, 8 badge, nol menyilang kotak.
- Revisi kedelapan (pemilik memilih bentuk: pohon top-down ala
  screenshot GitDiagram): kanvas diganti total menjadi pohon grup —
  lingkaran Hospital staff → ACCESS AND PLATFORM (React screens,
  Web routing, Kernel contracts, Accounts and access, Facility
  settings) bercabang ke CLINICAL SERVICES, HOSPITAL OPERATIONS,
  EXTERNAL INTEGRATION, PATIENT ENCOUNTERS. Tiap modul = pill judul +
  pill-pill submodulnya (128 terverifikasi). Edge ortogonal berlabel
  ala screenshot (uses, routes to, reads visits, …); jalur master
  lewat bus bawah dengan badge nomor pada pill tujuan. CSS grup/
  label/lingkaran yang hilang saat rewrite dipulihkan. Screenshot
  terverifikasi: 156 node, 5 grup.
- Revisi kesepuluh (pemilik: garis internal terlalu tempel): celah
  antar-pill submodul dilonggarkan — horizontal 8→22px, vertikal
  8→18px, tinggi pill 30→32, lebar kolom klaster 320→330. Batang
  alur kini di tengah celah 22px dengan mata panah antarbaris yang
  lega. Screenshot area Billing and cashier terverifikasi.
- Revisi kesebelas (pemilik: harus per satu submodul saling
  terhubung): batang tengah diganti rantai eksplisit per submodul —
  pill modul → submodul pertama → tiap submodul berikutnya
  berpanah satu-satu (kiri→kanan sebaris, turun ke baris berikut
  lewat pita kosong antarbaris). Screenshot terverifikasi di
  kasir, apotek, bridging, sdm, master, program.
- Revisi ketiga belas (pemilik: garis lintas modul kurang terlihat):
  edge sublink + bus master dipindah ke lapisan paling atas (di atas
  kotak grup & pill), stroke 2.2px, dan 9 sambungan nyata ditambah
  (total 34 sublink): data pegawai→SDM, ICD bidan, verifikasi→simpan,
  papan→status, dokter→SOAP, perawat→SO, visite inap, poli KIA→bidan,
  tutup kas→jurnal akuntansi.
- Revisi keempat belas (pemilik: semua line tumpang tindih): lapisan
  atas dibatalkan. Garis sublink + bus master kini digambar di atas
  kotak grup tetapi di bawah pill — segmen yang melewati pill
  tertutup isinya sendiri sehingga tak pernah menimpa teks; yang
  terlihat hanya segmen di ruang kosong (celah antarklaster dan
  antargrup). Label tetap di lapisan atas dengan halo. Screenshot
  atas & tengah terverifikasi.
- Revisi kedua belas (pemilik: harus bisa lintas modul antar-sub):
  mata panah diperkecil (marker userSpaceOnUse 8px — sebelumnya
  membengkak menimpa pill) dan 25 edge biru antar-submodul lintas
  modul ditambahkan (master_* → pasien/pendaftaran/pelayanan/
  penunjang/apotek/kasir, pendaftaran_simpan → pelayanan_status &
  bridging_sep, soap_dokter → lab_order & apotek_resep, finalisasi
  → kasir_tagihan, jadwal dokter → papan, posker → izin, kredensial
  → SEP, kunci API → gudang utama, tagihan → INA-CBG, admisi →
  billing, factur prabayar → kasir_bayar, batch gudang → stok apotek,
  event antrean & rujukan → bridging). Screenshot terverifikasi:
  25 sublink, panah kecil bersih.
- Revisi kesembilan (pemilik: tiap bagian pakai line agar jalurnya
  terlihat): tiap klaster modul kini punya garis alur internal —
  batang vertikal ungu di celah antar-kolom pill submodul, dari pill
  modul turun melewati tiap baris submodul dengan mata panah antar-
  baris dan cabang horizontal ke tiap pill. Screenshot area bawah
  (Pharmacy, bridging, pasien, pendaftaran) terverifikasi.

## Keputusan

- Statis satu folder, bukan bagian app Rust/Inertia: nol risiko ke gerbang
  CI, modul, dan test proyek. Ekspor PNG dilewati — Mermaid (.mmd) cukup.

## Lanjutan

- Jalankan ulang `node build-data.mjs` bila `modul.rs` berubah.
- `TUGAS.md` tidak diubah sesi ini.
