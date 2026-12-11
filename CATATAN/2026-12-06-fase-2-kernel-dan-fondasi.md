# Catatan #002 — Fase 2: kernel dan fondasi

- **Dibuka**: 2026-12-06 09:50
- **Ditutup**: 2026-12-09 12:18
- **Status**: `Berjalan` untuk Fase 2; F2-04, F2-06, F2-07, dan F2-09 dilanjutkan di catatan #003
- **Tugas terkait**: F2-01 sampai F2-11 di `TUGAS.md`

## Tujuan
Membangfondasi proyek supaya modul bisnis bisa ditulis di atasnya: peta modul, bukti teknis yang menjadi syarat Gerbang 1, infra test, skema inti, kernel, auth, otorisasi, dan kontrak Inertia.

## Kriteria Gerbang 1 (dari rencana yang disetujui)
1. `cargo test` hijau.
2. Login dengan hash bcrypt `$2y$` terbukti bisa dipakai.
3. Migrasi dan test database berjalan di MariaDB.
4. Konvensi waktu `Asia/Jakarta` ditetapkan dan diuji.
5. `PenghitungQuery`, matriks uji, dan pencatatan tugas bekerja.
6. Prop Inertia identik bentuknya dengan `medisarva/app/Http/Middleware/HandleInertiaRequests.php`.

## Keputusan pemilik proyek (berlaku terus)
1. **Skema tidak harus identik** dengan aplikasi lama. Boleh berbeda asal perbedaannya kecil, dan skema dibuat lebih rapi, terutama letak data dan cara memuatnya. Akibatnya: asumsi lama di rencana ("nama tabel dan kolom identik") tidak berlaku lagi; setiap perbedaan wajib tercatat di `PERUBAHAN` pada `tests/paritas_skema.rs`.
2. **Logika inti berupa struct dan module Rust murni**, terpisah dari handler HTTP, supaya kebal terhadap perubahan API framework. Akibatnya: `src/kernel/` tidak menyebut framework sama sekali; yang menyentuh framework hanya `src/adaptor/` dan lapisan model, aksi, serta handler di modul. Dijaga `tests/batas_framework.rs`.

Keduanya ditulis ke `AGENTS.md` (bagian "Skema dan pemuatan data" dan "Logika inti Rust murni").

## Urutan kerja
1. Hal yang bisa mengubah arah, dikerjakan lebih dulu: bukti bcrypt `$2y$` (F2-02), konvensi waktu (F2-03), infra test (F2-04).
2. Peta modul (F2-01), lalu skema inti dan seeder (F2-05).
3. Kernel (F2-06), auth (F2-07), otorisasi (F2-08), kontrak Inertia (F2-09).
4. Pindahkan test otorisasi lama (F2-10), lalu laporan Gerbang 1 (F2-11).

## Yang dikerjakan
- **F2-02 (Selesai)**: `tests/kernel_hash.rs` memeriksa hash bcrypt awalan `$2y$` buatan `password_hash` PHP 8.5. `hash::check` menerima sandi yang benar dan menolak sandi yang salah.
- **F2-03 (Selesai)**: modul waktu di `src/kernel/waktu.rs` (`ZONA_WAKTU`, `setempat`, `tanggal`), Rust murni di atas crate `jiff`. Waktu "sekarang" datang dari `src/adaptor/waktu.rs` (`sekarang()`), satu-satunya yang menyentuh `laravel::now`. `tests/kernel_waktu.rs` membuktikan batas hari memakai zona Jakarta, jam yang dibekukan saat test ikut terpakai, dan penyimpanan tetap UTC.
- **F2-04 (Berjalan)**:
  - **Penghitung query**: `src/testing/hitung_query.rs`. Satu lapisan tracing menghitung span `laravel::db` lewat medan `db.operation.name`. Pernyataan kendali transaksi (`BEGIN`, `COMMIT`, `ROLLBACK`, `SAVEPOINT`, `RELEASE`) tidak dihitung. Bukti: `tests/testing_hitung_query.rs` (2 test) dan `tests/testing_hitung_query_pemasangan_terlambat.rs` (1 test).
  - **Matriks uji**: `src/testing/matriks_uji.rs` (pemeriksa fungsi murni), `src/kernel/proses.rs` (`Proses`, `KATEGORI`, `STATUS`), pendaftaran proses di `src/modul.rs`. Bukti: `tests/matriks_uji.rs` (16 test). Sejak ada dua proses pertama, pemeriksaan sungguhannya ikut berjalan: lolos juga dengan `MATRIKS_UJI_HARUS_SELESAI=1`.
  - **Suite performa**: `src/testing/performa.rs` dan `tests/performa/main.rs`. Bukti: 8 test di mode release (5 `performa_dasar_*` dan 3 seeder), masing-masing menyatakan jumlah kueri yang pasti.
- Aturan pemakaian ketiga alat itu ditulis ke `AGENTS.md` bagian "Tiap proses diuji".
- **F2-01 (Selesai)**: peta modul di `src/modul.rs`: 17 modul berurutan dari yang paling dasar (akses, pengaturan, master, pasien, sdm_payroll, gudang, akuntansi, pendaftaran, rawat_inap, pelayanan, penunjang, apotek, layanan_khusus, program_kesehatan, kasir, bridging, laporan), dengan pemilik 280 tabel lama. Pemeriksa batas modul di `src/testing/batas_modul.rs`, dibuktikan `tests/batas_modul.rs` (13 test). Aturannya ditulis ke `AGENTS.md` bagian "Modular monolith".
- **F2-05 (Selesai), skema inti dan seeder**:
  - **Skema**: 19 berkas migrasi, 25 tabel: 6 tabel framework, `users`, RBAC (`permissions`, `roles`, `role_has_permissions`, `poskers`, `posker_role`), pegawai (`staff`, `dokters`, `perawats`), dan pengaturan (`modul`, `setting_fasilitas`, `setting_fasilitas_modul`, `web_settings`, `set_bpjs`, `set_sehats`, `external_databases`, `nomor_dokumens`). Modelnya di dalam modul masing-masing (`src/modules/<modul>/models/`), bukan di `src/models/`.
  - **Perbedaan dari skema lama** (12, tercatat di `PERUBAHAN`): enam kolom `set_bpjs` yang ditulis kapital diseragamkan huruf kecil; kolom `users` pada tiga tabel pegawai menjadi `user_id` karena isinya id pengguna; `tanggal_lahir` disimpan sebagai tanggal, bukan teks. Di luar kolom: enum `jenis` dilengkapi (R-10), kunci asing dan indeks ditambahkan (R-11).
  - **Enum `ModulKlinik`**: 49 kode, label, modul bawaan tiap jenis fasilitas, dibuktikan sama dengan `app/Enums/ModulKlinik.php` oleh `tests/pengaturan_modul_klinik.rs` (5 test).
  - **Jenis fasilitas dari `KODE_FASILITAS`**: `src/config/fasilitas.rs` (bagian konfigurasi bertipe). Kode tak dikenal menggagalkan penyalaan aplikasi (R-13).
  - **Pembacaan modul aktif**: `pengaturan::fasilitas_aktif()` mengambil fasilitas aktif beserta modul terpasangnya dalam 2 kueri, berurutan menurut `urutan` modul. `pengaturan::kode_modul_aktif()` memakai daftar bawaan bila belum ada modul terpasang. Penyedia kontrak `PenyediaModul` dibuat di `src/modules/pengaturan/modul_aktif.rs`.
  - **Seeder** (proses pertama yang terdaftar di matriks uji): `pengaturan::fasilitas` memuat 49 modul dengan satu `upsert`, fasilitas menurut `KODE_FASILITAS`, lalu modul bawaannya dengan satu `upsert` (5 kueri). `akses::peran` memuat 241 izin dan peran yang berlaku, lalu menyelaraskan hubungan peran–izin dengan satu hapus dan satu sisip (6 kueri ditambah 2 kueri pembacaan modul aktif). `database/seeders/mod.rs` hanya merangkai urutannya.
  - Dijalankan sungguhan di database lokal: `cargo run -- db:seed` menghasilkan 241 izin, 19 peran, 676 pasangan peran–izin, 49 modul, 1 fasilitas (`RS`), 49 pemasangan; 103 ms.
- **F2-06 (Berjalan), kernel**:
  - **`peran_izin`** (Selesai): `src/kernel/peran_izin.rs`, matriks 51 domain, 241 izin, 19 peran, 3 peran yang bergantung modul. `tests/kernel_peran_izin.rs` (10 test) memindahkan `PeranIzinTest` lama dan membandingkan nama 241 izin langsung dengan `app/Support/PeranIzin.php`.
  - **Inti murni** (Selesai): `src/kernel/galat.rs` (`JenisGalat`, `Galat`), `src/kernel/hasil.rs` (`HasilProses`, `Peringatan`), kontrak `src/kernel/kontrak/modul.rs` (`PenyediaModul`). Jembatannya di `src/adaptor/galat.rs` (kategori galat menjadi status HTTP 422, 403, 404, 409, atau 500).
  - **Rantai izin** (Selesai): inti murni `src/kernel/izin.rs` (`IzinPengguna`: peran + gabungan izinnya; `periksa` mengembalikan galat `TidakBerizin`), diuji murni di `tests/kernel_izin.rs` (4 test). Kontrak `PenyediaPosker` di kernel, disediakan `sdm_payroll::posker_pengguna` (satu kueri UNION atas staff, dokter, perawat; pegawai tanpa penempatan dianggap tidak ada). Aksi `akses::izin_pengguna(id)` memuat izin dengan 2 kueri dan ditembolok sekali per permintaan lewat `#[laravel::once]`; `akses::periksa_izin(id, nama)` mengembalikan galat 403 bila tidak berizin. Bukti proses `akses_izin_pengguna`: `tests/akses/izin_pengguna.rs` (9 test) dan `performa_akses_izin_pengguna` (p95 0,2 µs; 2 kueri tetap). Menutup R-06.
  - **Belum**: `KunciAtomik`, stempel audit (dibuat saat pertama dibutuhkan, Fase 3 ke atas).
- `AGENTS.md` ditambah: aturan kontrak lintas modul, letak seeder, `KODE_FASILITAS`, dan letak test proses. `.env.example` disesuaikan dengan variabel proyek (sebelumnya masih bawaan kerangka: PostgreSQL dan Reverb).
- **F2-07 (Uji), auth**: tinjauan `LoginRequest.php` dan 7 controller auth lama menemukan kontrak yang dijaga: field `login` (email atau username), galat pada field `login`, prop `status` dan `canResetPassword`, balasan netral untuk email tak terdaftar, tunda kirim 60 detik, token sekali pakai 60 menit, konfirmasi sandi, dan throttle `6,1` untuk verifikasi.
  - **Login**: satu field `login` dipilih kolomnya menurut bentuknya (ada `@` → `email`, selain itu `username`) lewat penyedia kustom `akses::PenggunaLogin` (`#[singleton]`, mencari menurut `User::email` atau `User::username`; penyedia bawaan `model::Users` hanya menerima satu kolom). Login: `auth.validate` + `auth.login(..).remember(..)`.
  - **Throttle (R-04)**: kunci `login|IP`, 5 per menit, `check` → `hit` hanya saat gagal → `clear` saat sukses. Percobaan ke-6 mendapat 429 dari `rate_limit::check` sebelum kredensial dibaca; identitas berbeda punya hitungan sendiri.
  - **Sandi**: lupa (`passwords.send_reset_link`, balasan netral), atur ulang (`passwords.reset`, token dari email tiruan), konfirmasi (`auth.check_password`). Verifikasi email: kirim ulang + `EmailVerification::verify`, halaman notice menahan pengguna yang belum terverifikasi.
  - **Rute**: `login`, `forgot-password`, `reset-password/{token}`, `confirm-password`, `verify-email/{id}/{hash}`, `email/verification-notification`, `logout` — path sama seperti `routes/auth.php` lama. `RedirectIfAuthenticated` untuk halaman tamu, `Authenticate` untuk halaman berpengguna. `/dashboard` sementara sebagai penanda `home` dan tujuan `Redirect::intended`.
  - **Test**: `tests/akses/auth.rs` (10) dan `tests/akses/sandi_dan_verifikasi.rs` (10), memakai `mail::fake` untuk membaca token dan tautan dari email yang dimasukkan ke antrean.
  - **Belum**: 5 kategori `performa_<id>` untuk proses auth — sengaja ditunda ke F2-08, karena latensi yang bermakna diukur pada permintaan yang menjalankan middleware `can` dan `ensure_modul_aktif` sekalian.
- **F2-08 (Selesai), otorisasi**: middleware `akses::can(nama)` — 403 untuk tamu dan pengguna tanpa izin, izin dimuat sekali per permintaan lewat `akses::izin_pengguna` — dan `akses::pastikan_modul(kode)` — 404 bila modul tidak aktif pada fasilitas, daftar modul diterima lewat kontrak `PenyediaModul` (bukti pemeriksa batas modul menangkap pelanggaran: percobaan pertama memanggil `pengaturan::kode_modul_aktif` langsung, diperbaiki memakai kontrak). Proses `akses_otorisasi` terdaftar di matriks dengan 5 kategori: `tests/akses/middleware.rs` (6 test) dan `performa_akses_otorisasi` (p95 0,5 µs; 2 kueri tetap untuk berapa pun izinnya).
  - **Sisa**: 5 proses auth lain masih `Uji` — fungsi test `performa_<id>` per proses dan beberapa kategori per proses (gagal/peringatan) belum dipisah sesuai konvensi nama; kini perilaku dan hitungan kuerinya sudah terukur di `akses_otorisasi`, pemecahan test mengikuti di F2-09/F2-10 atau saat endpoint per proses dikerjakan.

## Hasil verifikasi
| Pemeriksaan | Hasil |
|---|---|
| `cargo fmt --check` | Lolos |
| `cargo clippy --all-targets -- -D warnings` | Lolos |
| `cargo test` (debug) | Lolos: 118 test lulus, 10 diabaikan (suite performa, memang dijalankan terpisah) |
| F2-01 peta modul | Lolos: 13 test. Seluruh 280 tabel lama tercatat; pemeriksaannya dibuktikan dengan mengeluarkan satu tabel dari peta, test gagal dengan pesan yang benar, lalu peta dipulihkan |
| F2-02 hash `$2y$` | Lolos: 2 test |
| F2-03 konvensi waktu | Lolos: 3 test |
| F2-04 penghitung query | Lolos: 3 test (hitungan pasti; pola N+1 terbaca `1 + N`; pemasangan terlambat tetap terhitung) |
| F2-04 matriks uji | Lolos: 16 test (4 kasus diterima, 11 jenis pelanggaran terdeteksi, 1 pemeriksaan data sungguhan); pemeriksaan data sungguhan lolos juga dengan `MATRIKS_UJI_HARUS_SELESAI=1` |
| F2-04 batas framework | Lolos: 3 test (kernel tanpa rujukan `laravel`; rujukan yang disisipkan terdeteksi) |
| F2-05 paritas skema | Lolos: 8 test; 17 tabel dibandingkan, 12 perbedaan tercatat |
| F2-05 inti tetap terjaga | Lolos: 2 test (`tests/integritas_skema.rs`) |
| F2-05 proses `pengaturan_seeder_fasilitas` | Lolos: 7 test (alur lewat perintah `db:seed`, 4 sukses, 1 gagal, 1 tanpa peringatan) |
| F2-05 proses `akses_seeder_peran` | Lolos: 6 test (alur lewat perintah `db:seed`, 3 sukses, 1 gagal, 1 tanpa peringatan) |
| F2-06 `peran_izin` | Lolos: 10 test, termasuk kesamaan 241 nama izin dengan sumber aplikasi lama |
| F2-06 inti `izin` | Lolos: 4 test murni (gabungan peran, izin kosong, periksa menerima, periksa menolak) |
| F2-06 proses `akses_izin_pengguna` | Lolos: 9 test (alur, 5 sukses termasuk tembolok, pindah posker, tanpa posker, dokter; 1 gagal 403; 1 tanpa peringatan) |
| F2-06 suite performa (release) | Lolos: 9 test. `muat izin pengguna` p95 0,2 µs (panggilan berulang dari tembolok `once`, 2 kueri tetap); test lain dalam anggaran |
| F2-07 proses `akses_login` | Lolos: 10 test (alur lewat HTTP sungguhan; sukses: username, remember-me, logout, hitungan kosong; gagal: sandi salah, throttle 429, per identitas; tanpa peringatan) |
| F2-07 proses sandi dan verifikasi | Lolos: 10 test (alur lupa; sukses: tanpa akun, tunda 60 dtk, atur ulang + masuk dengan sandi baru, konfirmasi, verifikasi + tautan idempoten; gagal: token salah, konfirmasi salah, tautan rusak; tanpa peringatan) |
| F2-07 matriks uji | Lolos: 16 test termasuk 8 proses terdaftar; mode ketat `MATRIKS_UJI_HARUS_SELESAI=1` melaporkan 5 proses auth yang masih `Uji` (performa menyusul) sesuai rancangannya |
| F2-08 proses `akses_otorisasi` | Lolos: 6 test (alur: berizin lolos, tanpa izin 403; sukses: modul aktif, izin berubah terbaca pada permintaan baru; gagal: tamu 403, modul tidak aktif 404; tanpa peringatan) |
| F2-08 batas modul | Lolos: 13 test; pelanggaran arah dependensi oleh middleware tertangkap dan diperbaiki lewat kontrak |
| F2-08 suite performa (release) | Lolos: 10 test. `otorisasi izin` p95 0,5 µs; hitungan kueri pemeriksaan izin tetap 2 berapa pun banyaknya izin |
| F2-04 suite performa (release, `cargo test --release --test performa -- --ignored --nocapture`) | Lolos: 8 test. Angka dasar p95 pada tiga run sebelumnya: baca satu baris 3,2–3,4 ms; halaman daftar 15 baris 6,3–6,5 ms; permintaan tanpa database 8–38 µs; tulis satu baris 3,5–3,7 ms; transaksi dua pernyataan 6,1–6,3 ms. Pada dua run sesi ini semuanya lebih tinggi (mesin baru selesai mengompilasi): baca satu baris 5,3–6,9 ms; halaman daftar 8,7–8,9 ms; permintaan tanpa database 29–93 µs; tulis 8,2–9,7 ms; transaksi 15,3–15,9 ms. Seeder fasilitas 24–30 ms (5 kueri, tetap dari 11 ke 49 modul terpasang); seeder peran 43 ms (8 kueri dengan penyedia sungguhan, 6 kueri dengan tiruan, tetap dari 1 ke 49 modul aktif) |

## Keputusan dan alasan
| Keputusan | Alasan |
|---|---|
| Waktu disimpan dalam UTC dengan presisi detik penuh (`DB_TIME_PRECISION=0`); semua logika tanggal memakai `kernel::waktu` (`Asia/Jakarta`) | Framework menyimpan UTC dan tidak punya zona waktu aplikasi. Data lama menyimpan jam dinding Jakarta, jadi saat pindah data perlu digeser −7 jam (ditunda ke Fase 5) |
| `serde_json` menjadi dependensi dev | Untuk memeriksa bentuk serialisasi `Timestamp` di test |
| Penghitung query: pencatat tracing dipasang **global sekali per proses**, hitungan disimpan **per utas** | Test tidak memasang logger framework. `#[laravel::test]` berjalan pada runtime satu utas, jadi hitungan per utas terpisah antar test paralel tanpa kunci |
| Pencatat tidak dipasang per utas (`set_default`) | Tembolok minat (interest cache) tracing-core bersifat global: span yang tercatat "mati" di utas lain tidak dihidupkan lagi. Aman hanya dengan subscriber global |
| Penyaring pencatat statis (target `laravel::db`, level DEBUG) | Log trace dari dependensi lain tidak ikut aktif di proses test |
| Test yang menghitung kueri wajib menyatakan jumlah pasti | Hitungan nol karena salah hitung tidak boleh lolos diam-diam |
| Matriks uji: pemeriksa dibuat fungsi murni dan diuji dengan data buatan | Kemampuannya mendeteksi pelanggaran harus terbukti, bukan hanya diyakini |
| Id proses tidak boleh berawalan id proses lain di batas garis bawah | Supaya nama fungsi test hanya merujuk satu proses |
| Proses tanpa jalur peringatan tetap wajib punya test `peringatan_<id>_tanpa_peringatan` | Aturan 5 kategori berlaku untuk semua proses |
| Test `#[ignore]` hanya dihitung sebagai cakupan di dalam `tests/performa/` | Suite performa memang dijalankan terpisah di mode release; `#[ignore]` di tempat lain berarti test tidak dijalankan |
| Anggaran awal (baca 50 ms, tulis 150 ms, laporan 1.000 ms, p95) dipertahankan; anggaran final ditetapkan setelah diukur dengan endpoint sungguhan | Di mesin ini satu pernyataan database ± 2,7–3,4 ms, jadi anggaran baca setara sekitar 15 pernyataan: cukup untuk halaman bebas N+1. Kompilasi release pertama 4 menit 53 detik; tiap run suite ± 1,2 detik |
| Latensi diukur sebagai p95 dari 50 sampel setelah 5 kali pemanasan | p95 tahan terhadap dua pencacah terluar; pada tiga run angkanya bergeser kurang dari 10% |
| 17 modul; urutan di `DAFTAR` adalah arah dependensi, modul hanya boleh mengimpor modul yang lebih awal | Aliran sebaliknya (misalnya hasil laboratorium ke pelayanan, pembayaran ke apotek) lewat event dan listener atau kontrak di kernel, supaya tidak ada saling memanggil |
| `akses` memiliki `users`, RBAC, `poskers`, dan `posker_role`; data pegawai milik `sdm_payroll` dan diserahkan lewat kontrak `PenyediaPosker` | Rantai izin lama: `User` → `staff`/`dokter`/`perawat` (kolom `users`, lalu `status_pegawaian`) → `poskers` → `roles`. Posisi yang membawa peran adalah data otorisasi |
| Data induk barang (barang, satuan, kategori, harga jual, pemasok) dimiliki `gudang`, bukan `master` | Barang berpasangan dengan stok, pembelian, dan permintaan; modul lain membacanya lewat API `gudang` |
| Semua tabel pengaturan, termasuk kredensial bridging (`set_bpjs`, `set_sehats`, `external_databases`), dimiliki `pengaturan` | Pengaturan hanya boleh diubah di satu tempat; `bridging` membacanya lewat API `pengaturan` (menunjang revisi R-02) |
| ICU, hemodialisis, radioterapi, forensik, transplantasi, dan layanan operasional dimiliki `layanan_khusus` | Migrasinya menunjuk `layanan_khususes` |
| 6 tabel milik framework dan `broadcast_events` tidak diklaim modul | Tabel framework dibuat migrasi bawaan; `broadcast_events` milik Reverb yang tidak dipakai |
| Pemeriksa cakupan tabel lama membaca `../medisarva/database/migrations` bila ada, dan dilewati bila tidak ada | Di CI folder aplikasi lama tidak tersedia |
| Model dipindahkan dari `src/models/` ke `src/modules/<modul>/models/`; enum fitur `ModulKlinik` dan `JenisFasilitas` ikut di modul `pengaturan` | Sesuai keputusan pemilik (2): tipe framework hanya di lapisan model; data dan perilakunya dimiliki modulnya |
| `ModulKlinik::aktif_untuk` memecah daftar modul tambahan lama yang menulis delapan modul program kesehatan dua kali (rumah sakit dan puskesmas) menjadi satu `PROGRAM_KESEHATAN` | Satu nilai satu definisi; hasilnya tetap sama dengan aplikasi lama, dibuktikan `tests/pengaturan_modul_klinik.rs` |
| Daftar modul aktif diurutkan menurut kolom `urutan` modul, di tabel terpasang maupun di daftar bawaan | Aplikasi lama mengandalkan urutan sisipan baris, yang tidak pasti. Frontend lama hanya memakai `includes`, jadi urutan tidak mengubah tampilan |
| `KODE_FASILITAS` menjadi bagian konfigurasi bertipe (`config::fasilitas::Fasilitas`) yang diperiksa saat menyala | Kode tak dikenal di aplikasi lama berakhir sebagai instalasi tanpa fasilitas (R-13). Bawaan tetap `RS` |
| `web_settings`, `set_bpjs`, `set_sehats`, dan `external_databases` tidak diisi seeder | Di aplikasi lama `WebSettingSeeder` dan `ExternalDatabaseSeeder` tidak pernah dipanggil, isinya data tiruan dan kredensial palsu; pembaca `web_settings` sudah tahan baris kosong. Dicatat sebagai usulan R-12 untuk Gerbang 1 |
| Seeder dibuat aman dijalankan ulang: `upsert` massal, lalu selaraskan hubungan peran–izin dengan satu hapus dan satu sisip | Aplikasi lama menyisipkan satu baris per kueri (R-14). Hubungan hanya diselaraskan untuk peran yang ada di matriks, supaya peran buatan pengguna tidak terganggu |
| `akses::peran` menerima daftar modul aktif lewat kontrak `PenyediaModul`, bukan membaca tabel `pengaturan` | Modul hanya boleh membaca tabel miliknya; `pengaturan` lebih dulu di urutan dependensi. Di test kontraknya diganti tiruan dengan `app.swap_as` |
| Seeder didaftarkan sebagai dua proses di matriks uji (`pengaturan_seeder_fasilitas`, `akses_seeder_peran`) dengan 5 kategori test | Matriks uji dan suite performa terbukti bekerja pada data sungguhan sebelum dipakai modul bisnis |
| Proses tanpa jalur peringatan diuji dengan `peringatan_<id>_tanpa_peringatan` pada keadaan yang paling mungkin menyisakan peringatan (belum ada fasilitas; instalasi terkecil) | Test tetap punya arti, bukan sekadar memenuhi kategori |
| Penyedia posker hanya mengembalikan pegawai yang sudah ditempatkan (`status_pegawaian IS NOT NULL`) | Aplikasi lama menganggap pegawai tanpa penempatan berhasil dimuat lalu memberinya nol peran; baris tanpa penempatan tidak boleh menutup pencarian baris pegawai lain. Perannya memang hanya datang dari posisi, jadi hasilnya setara dengan aplikasi lama |
| Izin pengguna ditembolok sekali per permintaan dengan `#[laravel::once]` dan hasilnya `Arc<IzinPengguna>` | Menutup R-06 tanpa cache lintas permintaan: izin boleh berubah di tengah sesi, dan setiap permintaan baru (`app.scope` di test) memuat ulang |
| Pemeriksaan izin di lapisan aksi (`periksa_izin`), bukan lewat `Gate`/policy framework | Satu jalur untuk handler dan middleware; kategorinya dari `JenisGalat::TidakBerizin` yang diterjemahkan adaptor menjadi 403. Policy framework tetap dipakai bila nanti ada aturan per-baris data |
| Test `pindah_posker` membuka permintaan baru dengan `app.scope`, bukan `travel` | Tembolok `once` menempel pada konteks permintaan; `travel` hanya menggeser jam, tidak mengakhiri konteks. `app.scope` membuat context baru, sama seperti permintaan berikutnya |
| Penyedia pengguna kustom `PenggunaLogin` untuk login email atau username | Aplikasi lama memilih kolom per percobaan (`filter_var`), sedangkan framework hanya mengenal satu kolom `#[auth(username)]`. Penyedia kustom satu trait; menyimpan sandi lewat `User::update_values` sehingga hook dan `updated_at` tetap berjalan |
| Throttle login: kunci `login|IP`, hanya percobaan gagal | Menutup R-04 tanpa mengubah aturan 5 per menit milik aplikasi lama |
| Tautan lupa sandi: balasan netral untuk email tak terdaftar | Kontrak aplikasi lama (tidak membocorkan keberadaan akun); bawaan framework `send_reset_link` sudah setia |
| `/dashboard` sementara sebagai penanda `home` | `RedirectIfAuthenticated` dan `Redirect::intended` butuh penanda `home` yang punya rute; dasbor sungguhan milik modul lain di Fase 3 |
| Test performa 5 proses auth ditunda ke F2-08 | Latensi yang bermakna diukur pada permintaan yang menjalankan middleware `can` dan `ensure_modul_aktif` sekalian; hitungan kueri auth saja (2) sudah tercakup di `performa_akses_izin_pengguna` |
| `pastikan_modul` memakai kontrak `PenyediaModul`, bukan memanggil `pengaturan` langsung | `akses` paling dasar di `DAFTAR`; pemeriksa batas modul menolak impor `pengaturan` oleh `akses` — kontrak sudah disediakan modul `pengaturan` dan dipakai ulang |
| `can` menolak pengguna tamu dengan 403 | `can:` aplikasi lama selalu di belakang `auth`, jadi tamu memang tak berizin; satu titik pemeriksaan, bukan dua middleware |
| `pastikan_modul` menjawab 404, bukan 403 | Halaman yang tidak ditawarkan pada instalasi ini tidak diungkapkan keberadaannya; setia dengan prinsip "prefer 404" di AGENTS.md |
| Proses auth lain tetap `Uji` walau perilakunya sudah terukur | Matriks menegakkan konvensi nama kategori per proses; status `Selesai` menuntut fungsi test per kategori, bukan sekadar cakupan tak langsung. Diisi di F2-09/F2-10 atau saat endpoint per proses dikerjakan |

## Temuan
- `#[laravel::test]` menjalankan tiap test pada runtime satu utas sendiri (`laravel-rust-0.2.0/src/testing.rs`). Selain atributnya sendiri, atribut lain (misalnya `#[ignore]`) diteruskan ke fungsi test yang dibuat.
- Framework memancarkan satu span per pernyataan di `laravel-rust-database-0.2.0/src/db/query.rs`, dengan nama operasi kata pertama SQL. Tidak ada API bawaan untuk menghitung kueri.
- Nama ruang model aplikasi lama tidak konsisten: ada model ganda (`Pembelian/` dan `pembelian.php` di akar, `perawat.php` di akar, `Module/SDM` dan `Sdm/`). Ini mendukung temuan R-07 dan menjadi catatan untuk peta modul (F2-01).
- Selama memetakan tabel ditemukan nama tabel yang mirip atau kembar di aplikasi lama; tercatat sebagai R-08 di `TUGAS.md` untuk diverifikasi saat modulnya dikerjakan.
- Dua kesalahan pemeriksa matriks langsung ketahuan oleh data buatannya: jumlah kolom tabel salah hitung dan pemindai tidak mengenali `async fn`. Keduanya sudah diperbaiki sebelum dipakai.
- **Koreksi angka**: ringkasan saya sebelumnya menyebut 238 izin. Jumlah yang benar 241, dibuktikan dengan membandingkan nama izin di `app/Support/PeranIzin.php` dengan hasil seeder (sama persis), lalu menjadi test tetap `peran_izin_sama_dengan_sumber_aplikasi_lama`. Aplikasi lama tidak bisa dijalankan di komputer ini (folder `vendor/` tidak ada), jadi perbandingan dilakukan terhadap sumbernya.
- Aplikasi lama: `WebSettingSeeder` dan `ExternalDatabaseSeeder` yatim (R-12); `KODE_FASILITAS` tak dikenal berakhir diam-diam (R-13); dua tabel Spatie tidak pernah ditulis (R-09); enum `jenis` hanya tiga nilai (R-10); kunci asing hanya nama indeks (R-11).
- Framework (0.2.0), diketahui dari dokumen dan sumbernya: `#[seeder]` dapat hidup di berkas mana pun dan ditemukan otomatis; nama fungsinya menjadi nama seeder di CLI dan kunci "sekali per jalankan", jadi harus unik; seeder tetap fungsi biasa yang bisa dipanggil langsung di test; `ApplicationBuilder::try_create` mengembalikan `StartupError::Env` untuk variabel lingkungan yang tidak sah; `app.command("db:seed")` menjalankan perintah sungguhan di dalam transaksi test; `#[singleton(as = dyn Kontrak)]` mendaftarkan kontrak di samping kodenya.
- Framework (0.2.0), diketahui dari sumber dan kegagalannya saat menulis auth: penanda `#[laravel::auth::page(..)]` divalidasi saat test menjalankan permintaan (penanda tanpa rute menggagalkan test dengan daftar masalahnya); `Session` membaca flash `status`; `route!(..)` menunjuk handler, jadi handler halaman login diekspor ulang dari modul untuk dipakai test; `rate_limit::check` yang habis menjawab 429 (bukan redirect); `assert_authenticated_as`, `assert_guest`, dan `with_cookies_from` membawa cookie sesi antar permintaan; argumen yang membaca isi permintaan (`ValidRequest`) harus paling akhir.
- Query builder framework: `values!` menuntut `kolom: nilai` (tanpa singkatan Rust); `Model::upsert` menerima tuple untuk kolom berbeda tipe; di MariaDB konflik `upsert` dideteksi lewat semua indeks unik tabel; query builder tidak mengisi `created_at` dan `updated_at`, jadi pada tabel pivot keduanya ditulis eksplisit; `laravel::now()` mengembalikan `ZonedDateTime` (bukan `Copy`), sedangkan model memakai `Timestamp`.
- Pemeriksa batas modul mencocokkan nama tabel sebagai kata utuh. Variabel lokal bernama `modul` di modul `akses` sempat terbaca sebagai "menyebut tabel `modul` milik `pengaturan`"; variabelnya diganti nama. Nama tabel `modul` perlu dihindari sebagai nama variabel di modul lain.
- Performa bergeser tergantung beban mesin: angka p95 dasar naik sekitar dua kali lipat pada dua run sesi ini dibanding tiga run sebelumnya, tetap jauh di bawah anggaran. Anggaran final tetap menunggu endpoint sungguhan.

## Terblokir
- Tidak ada.

## Lanjutan
- F2-09 kontrak Inertia (prop bersama, `errors`, flash, redirect-back, 404, `/sanctum/csrf-cookie`, CSRF `/api`, API key gudang), F2-10 pindahkan test otorisasi lama (dan isi kategori test per proses auth yang kurang), lalu F2-11 laporan Gerbang 1. Di Gerbang 1 disampaikan usulan R-09 dan R-12 serta perubahan perilaku R-13. `KunciAtomik` dan stempel audit menunggu pemakainya pertama di Fase 3 ke atas.
- F2-04: tetapkan anggaran performa final setelah ada endpoint sungguhan (auth dan halaman pertama).
- Pemeriksaan dependensi antar modul sudah aktif penuh; tetap dijalankan setiap kali menambah modul.

## Penutup (2026-12-09, ditulis dari catatan #003)
- Sesi 06/12 berhenti sekitar pukul 13:38 setelah mulai mengerjakan F2-09, tanpa memperbarui catatan ini dan `TUGAS.md`. Yang ditemukan di berkas: `src/http/middleware/handle_inertia_requests.rs` (terakhir diubah 13:38), `tests/kontrak_inertia.rs` (13:37), dan `Cargo.toml` (13:30). Isi dan sisa lingkupnya dicatat pada baris F2-09 di `TUGAS.md`; pekerjaannya dilanjutkan di catatan #003.
- Koreksi baris keputusan "`serde_json` menjadi dependensi dev": sejak `Cargo.toml` pukul 13:30, `serde_json` ada di `[dependencies]` karena prop bersama Inertia memakainya di luar test; `[dev-dependencies]` kini kosong.
- Angka verifikasi di atas adalah hasil di komputer lama. Di komputer baru diverifikasi ulang lewat PM-03 di `TUGAS.md`.
