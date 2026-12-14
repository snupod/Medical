# Catatan #019 — UI inti: data pasien dan pendaftaran pelayanan

- **Dibuka**: 2026-12-13
- **Status**: `Berjalan`
- **Tugas terkait**: F5-02 di `TUGAS.md` (baru)
- **Konteks**: lanjutan UI baru dari nol (F5-01). Backend `pasien` dan `pendaftaran` sudah `Selesai`; sesi ini membangun halaman Inertia yang memakainya.

## Tujuan

1. Halaman `/pasien`: statistik, daftar berpaginasi dengan saringan, tambah pasien, verifikasi/lengkapi data (identitas, wilayah, BPJS, penjamin), dan tautan riwayat.
2. Halaman `/pasien/riwayat/{no_rm}`: ringkasan pasien dan linimasa riwayat.
3. Halaman `/pendaftaran`: papan kunjungan harian, tambah kunjungan (pasien, poli, dokter, penjamin, jenis, perawatan, tanggal, jam), tandai hadir, ubah dokter, dan batalkan kunjungan.
4. Menu sidebar `Pasien` dan `Pendaftaran`, kamus dwibahasa id/en, tanpa dependensi UI baru.

## Kontrak backend yang dipakai

- `GET /pasien` prop: `pasiensData` (paginator), `filters`, `pasienallold`, `pasienallnewnow`, `pasienall`, `pasiennoverif`, `provinsi`, `kelamin`, `goldar`, `pernikahan`, `agama`, `pendidikan`, `pekerjaan`, `suku`, `bangsa`, `bahasa`, `asuransi`.
- `POST /pasien/store`: nama, nik, no_bpjs, tgl_lahir, kelamin, telepon, alamat, goldar, pernikahan, foto (multipart).
- `POST /pasien/verifikasi`: nama, nik, tempat_lahir, tanggal_lahir, provinsi/kabupaten/kecamatan/desa, rt, rw, kode_pos, alamat, noka, noihs, jenis_kartu, kelas, provide, kodeprovide, hubungan_keluarga, tgl_exp_bpjs, seks, goldar, pernikahan, kewarganegaraan, agama, pendidikan, status_kerja, telepon, suku, bangsa, bahasa, penjamin_2/3, aktif_penjamin_2/3, pst_prol, pst_prb, profile_image.
- `GET /pasien/kabupaten/{id}`, `/pasien/kecamatan/{id}`, `/pasien/desa/{id}` untuk wilayah berantai.
- `GET /pasien/riwayat/{no_rm}` prop: `pasien`, `entries`.
- `GET /pendaftaran` prop data induk; papan lewat `GET /api/pendaftaran/data?tanggal=`.
- `POST /api/pendaftaran` (JSON) → nomor_register, antrian, tujuan.
- `POST /api/pendaftaran/hadir`, `/dokter/update`, `/batal`.
- `GET /api/master/pasien`, `/poli`, `/penjamin`; `POST /api/master/dokter/by-poli`.

## Rencana

1. Tambah menu + kamus + helper API → verifikasi: `npm run types:check`.
2. Halaman pasien, modal tambah, modal verifikasi, halaman riwayat → verifikasi: typecheck/lint/build.
3. Halaman pendaftaran + form kunjungan + aksi papan → verifikasi: typecheck/lint/build.
4. Isi data induk contoh di database dev (poli, loket, penjamin, dokter, jadwal, pasien) supaya alur bisa dicoba di peramban; tidak masuk repo.
5. Uji manual di peramban; test Rust tetap ditulis/di-build tetapi eksekusi suite ditunda sesuai instruksi pemilik.

## Yang dikerjakan

- `resources/js/api.ts`: pembungkus `fetch` JSON (`ambilJson`, `kirimJson`) dengan `GalatApi` dan token `X-XSRF-TOKEN` dari cookie.
- `resources/js/components/Controls.tsx`: `ToastLokal` untuk balasan fetch JSON (auto-hilang 5 detik).
- `resources/js/bahasa.ts`: kamus id/en untuk pasien, pendaftaran, wilayah, BPJS, penjamin tambahan, rekap dokter, dan aksi papan.
- `resources/js/layouts/AppLayout.tsx`: grup sidebar `Pelayanan` berisi `Pasien` (`pasien.view`) dan `Pendaftaran` (`pendaftaran.view`).
- `resources/js/pages/module/pasien/pasien.tsx`: empat kartu statistik, pencarian debounce, saringan verifikasi, jumlah baris per halaman, tabel berpaginasi, modal tambah pasien, modal verifikasi bertahap (pribadi, alamat, BPJS, penjamin 2/3, foto), wilayah berantai provinsi→kabupaten→kecamatan→desa, dan tautan riwayat.
- `resources/js/pages/module/pasien/riwayat-pasien.tsx`: ringkasan pasien (usia, kelamin, kontak) dan linimasa CPPT dengan lencana profesi serta tindakan baru/diperbarui.
- `resources/js/pages/module/pendaftaran/index.tsx`: papan kunjungan harian dengan pemilih tanggal, pencarian, paginasi, empat kartu statistik, rekap dokter, modal pendaftaran (pencarian pasien, poli berloket, tanggal/jam/hari otomatis, dokter per poli, penjamin, jenis kunjungan, perawatan), peringatan BPJS, tandai hadir, ubah dokter, dan batalkan kunjungan.
- Data induk contoh di database dev: 4 poli + 4 loket, 3 penjamin, 2 dokter + jadwal harian, 3 pasien, master kelamin/goldar/pernikahan/pendidikan/pekerjaan/suku/bangsa/bahasa/asuransi, dan satu set wilayah Jawa Timur→Sidoarjo. Tidak ada perubahan berkas repo untuk data ini.
- Layar monitor antrian publik `resources/js/pages/module/antrian/monitor.tsx` untuk `/monitor/{pendaftaran|perawat|dokter}`: header nama fasilitas + label kategori + jam berjalan, panel video YouTube dari pengaturan (fallback panel gradasi nama fasilitas), kartu per loket (antrian + nama pasien sedang dilayani, total hari ini), overlay panggilan besar dari `force_announce_data` dengan suara TTS (`speechSynthesis`, tombol Aktifkan Suara, fullscreen). Data awal dari prop `initialQueueData`; pembaruan live lewat SSE papan yang sama lalu refetch `/api/antrian/data?loket=` (debounce 500ms), polling 15 dtk hanya saat SSE putus. Di database dev ditambah 3 loket monitor aktif (pendaftaran/perawat/dokter) agar halaman bisa dibuka; tanpa loket aktif backend menjawab 404.
- Halaman kelola **Loket Monitor** (`/loket`, menu Data Master › Umum, izin `master_data.umum`): tabel loket dengan badge kategori/status, modal tambah/ubah (nama, kategori, multi-poli, dokter, urutan, aktif), tombol aktif/nonaktifkan per baris. Backend-nya sudah ada sebelumnya; halaman frontend dan menu sidebarnya yang belum.
- **Token monitor dinamis** menggantikan token env statik: kolom baru `web_settings.token_monitor` (migrasi `2026_12_13_140000`, dicatat di `PERUBAHAN` `tests/paritas_skema.rs`), dibuat/diputar sistem dari kartu Token Monitor di halaman Pengaturan (`POST /api/web-settings/token-monitor`, izin `settings.update`); pemeriksaan token di SSE/data publik membaca database. Migrasi tertunda `2026_12_13_033205_create_user_permissions_table` sekalian dijalankan (tanpanya pemeriksaan izin `/loket` menjawab 500). Verifikasi live: generate token baru → data publik 200 tanpa `nama_pasien`, token env lama 403, rotate → token sebelumnya 403 dan token baru 200, SSE bertoken menerbitkan `sambung`, `/loket` 200 dengan 3 loket dev.
- Realtime papan pendaftaran (SSE per tanggal, tanpa polling): `src/modules/pendaftaran/realtime.rs` — kanal siaran dalam proses `tokio::sync::broadcast`, endpoint `GET /api/pendaftaran/aliran?tanggal=` memakai `EventStream` bawaan framework; pengumuman `kabarkan(tanggal, jenis)` dipanggil dari `simpan` (tercatat), `hadir`, `ubah_dokter`, `batal`, pendaftaran online, dan panggilan monitor. Peramban berlangganan lewat `aliranPapan` di `resources/js/api.ts`; papan hanya dimuat ulang diam (debounce 300ms, tanpa reset halaman) saat ada pengumuman tanggal yang sama, plus indikator Langsung/Terputus. Koneksi diam tidak menjalankan kueri apa pun. Tombol Muat ulang manual dihapus karena SSE sudah menyegarkan papan otomatis (termasuk saat sambung ulang); toolbar tabel memakai label terlihat untuk Tanggal dan Baris per halaman (10/25/50/100, sama seperti halaman Pasien).

## Hasil verifikasi

- `npm run types:check` — lolos.
- `npm run check` — lolos (78 berkas terformat, 69 berkas tanpa peringatan/lint/tipe).
- `npm run build` — lolos; bundel `pasien` dan `pendaftaran` terbentuk.
- Pemeriksaan HTTP dengan sesi login: `/pasien` mengembalikan prop lengkap (3 pasien, statistik 3/2/3/1, 2 kelamin, 8 goldar, 10 pekerjaan), `/pendaftaran` memuat data induk; `/api/master/poli`, `/api/master/pasien/search`, dan `POST /api/master/dokter/by-poli` menjawab 200.
- `POST /api/pendaftaran` berhasil membuat register `001-01-0912-131226` dengan antrian `LOKET 1-1`; papan `GET /api/pendaftaran/data?tanggal=2026-12-13` menampilkan baris tersebut beserta relasi pasien/poli/dokter/penjamin.
- `POST /pasien/verifikasi` (multipart, sesi login) untuk `RM-0002` tersimpan: seluruh kolom wajib, wilayah berantai, dan status `verifikasi=2`.
- Realtime: `cargo check` dan `cargo clippy --all-targets` lolos; `npm run types:check` + `npm run check` lolos. Uji HTTP live: koneksi `GET /api/pendaftaran/aliran?tanggal=2026-12-13` menerima `event: papan` data `{"jenis":"sambung"}`, lalu `POST /api/pendaftaran/hadir` (200) menghasilkan pengumuman `{"jenis":"hadir","tanggal":"2026-12-13"}` pada koneksi yang sama.
- Uji peramban dan suite test Rust tetap ditunda sesuai instruksi pemilik.

## Keputusan dan alasan

| Keputusan | Alasan |
|---|---|
| Halaman pasien dan pendaftaran dipisah | Backend memang memisahkan modul; alur tambah/verifikasi pasien dipakai ulang pendaftaran |
| Data induk contoh hanya di database dev | Database repo tidak diubah; pengguna bisa langsung mencoba alur |
| Tanpa dependensi UI baru | Native React + Tailwind + FontAwesome sudah cukup |
| Verifikasi pasien memakai modal bertahap dalam satu formulir | Semua field `MasukanVerifikasi` terkirim sekali; wilayah dimuat berantai lewat endpoint yang ada |
| Papan pendaftaran memakai paginasi klien 10 baris | Backend membatasi per tanggal; paginasi klien menjaga tabel tetap ringkas tanpa endpoint baru |
| Tidak mengarahkan otomatis ke halaman tujuan perawatan | Rute `/rawat-inap`, `/igd`, dan `/obstetri` belum tersedia di UI baru; nomor antrian tetap ditampilkan |
| Realtime memakai SSE `EventStream` + siaran dalam proses, bukan polling/WebSocket/Reverb | Koneksi diam tidak menghasilkan kueri; pengumuman hanya saat aksi mengubah kunjungan. `ponytail:` kanal satu proses — bila multi-proses, ganti isi `kabarkan`/`langganan` dengan Redis pub/sub tanpa mengubah pemanggil/peramban |

## Lanjutan

- Uji manual di peramban oleh pemilik: `/pasien` (tambah, verifikasi, riwayat) dan `/pendaftaran` (daftar, hadir, ubah dokter, batal).
- Perbaiki temuan uji peramban bila ada; setelah lolos, tutup catatan dan ubah F5-02 menjadi `Selesai`.
- Rute lanjutan perawatan (`/rawat-inap/tempat-tidur`, `/igd/triase`, `/obstetri/persalinan`) menunggu modul pelayanan terkait.
