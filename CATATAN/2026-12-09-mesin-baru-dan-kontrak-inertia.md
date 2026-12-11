# Catatan #003 — Mesin baru dan kontrak Inertia (F2-09)

- **Dibuka**: 2026-12-09 12:07
- **Ditutup**: 2026-12-09 13:25
- **Status**: `Selesai` untuk PM-01 sampai PM-05 dan F2-09
- **Tugas terkait**: PM-01 sampai PM-05 dan F2-09 di `TUGAS.md`

## Tujuan
Menyiapkan kembali lingkungan kerja setelah proyek dipindahkan ke komputer baru, membuktikan bahwa dasar dari catatan #002 masih berlaku di sini, lalu menyelesaikan F2-09: kontrak Inertia dengan frontend lama (prop bersama, `errors`, redirect-back, 404, `/sanctum/csrf-cookie`, CSRF `/api`, API key gudang utama), diuji di seluruh kategori.

## Keadaan komputer baru (terukur)
| Komponen | Hasil |
|---|---|
| Lokasi | `C:\Users\dhrig\Documents\D` (dulu `D:\develop`). Komputer ini punya drive `D:` berisi USB instalasi Windows, jadi jalur lama tidak bisa dipakai |
| Sistem | Windows 11 build 26200.9974, terpasang 2026-11-21. Ryzen 5 3600X (6 inti, 12 utas), RAM 31,9 GB |
| Ruang disk | C: 237 GB, bebas 23,6 GB saat sesi mulai dan terus berkurang selama pemasangan. `hiberfil.sys` 12,8 GB |
| Akun | `desktop-h5q1hkb\dhrigo`, profil di `C:\Users\dhrig`; administrator dengan token yang difilter, jadi shell ZCode tidak punya hak administrator |
| Shell | `cmd.exe`, berganti `Git Bash` di tengah sesi setelah Git terpasang; PATH shell perlu ditambah sendiri (lihat `AGENTS.md` workspace) |
| Smart App Control | `VerifiedAndReputablePolicyState` = `0x2` (mode evaluasi): tidak memblokir, tetapi biasanya mematikan dirinya sendiri setelah evaluasi kalau melihat aplikasi tanpa tanda tangan dijalankan |

## Yang dikerjakan
- **PM-01, toolchain** (`Selesai`):
  - Git 2.56.1.2 (`winget Git.Git`).
  - Node 24.14.1: tidak ada di winget (hanya 24.10.0), jadi diambil pemasang resminya dari `nodejs.org`; SHA256 cocok dengan `SHASUMS256.txt`. Pemasangan pertama gagal (1603, galat 1925) karena `msiexec /qn` dari shell tanpa hak administrator tidak bisa meminta elevasi; diulang dengan `Start-Process -Verb RunAs` dan berhasil.
  - rustup 1.29.3 (`winget Rustlang.Rustup`): rustc dan cargo 1.100.1, `stable-x86_64-pc-windows-msvc`, sama dengan komputer lama.
  - Laravel CLI 0.5.2 lewat `laravel-cli-installer.ps1` dari aset rilis `laravel/cli-releases` v0.5.2 (komputer lama memakai 0.5.1). `laravel.exe` yang terpasang sama dengan aset rilis, dan arsipnya cocok dengan checksum resmi.
  - Docker Desktop 4.102.0 (`winget Docker.DockerDesktop`, `install --quiet --accept-license`); Engine 29.10.1. Shell ZCode sudah bisa memanggil `docker`.
  - MSVC Build Tools 2026 (18.12.1): bootstrapper resmi dari manifest winget, SHA256 cocok; dipasang dengan `--passive --norestart --wait --nocache --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended` (MSVC 14.52, Windows SDK 10.0.26100).
  - `cargo fetch --locked`: percobaan pertama gagal memverifikasi checksum `icu_segmenter` 2.4.0; percobaan kedua lolos tanpa perubahan apa pun.
- **PM-02, kontena dan database** (`Selesai`): MariaDB 13.1.2 dan Redis 8.12.1 sebagai kontena `Mariadb`/`Redis` di `127.0.0.1:3306`/`6379` dengan volume `Mariadb_data`/`Redis_data`; database `medisarva_v2` dan `medisarva_v2_test`; migrasi 19 berkas (25 tabel) dan `db:seed` (fasilitas 26 ms, peran 77 ms).
- **PM-03, verifikasi dasar** (`Selesai`): lihat tabel di bawah.
- **PM-04, aplikasi lama** (`Selesai`): `medisarva/` disalin pemilik ke workspace pukul 11:58, tanpa `vendor/` dan `node_modules/` (aplikasi lama hanya rujukan baca). Tiga test yang membacanya berjalan sungguhan, bukan dilewati.
- **PM-05, aturan proyek** (`Selesai`): `AGENTS.md` workspace dan proyek menunjuk lokasi baru; tip PATH untuk cmd dan bash.
- **F2-09, kontrak Inertia** (`Selesai`), melanjutkan kode sesi 06/12 yang belum tercatat:
  - **Prop bersama** ditinjau terhadap yang dibaca frontend lama: `auth` (id, name, username, email, roles; `permissions`), `fasilitas` (kode, nama, jenis, `jenis_label`, `supports_inap`, modul), `web_setting` (nama, `kode_klinik`, `kode_group_klinik`, alamat, profile_image, tiga penanda aktif), `flash` (`success`, `error`, `nomor_antrian`), `sidebarOpen` (cookie `sidebar_state`), `name`, `status`. Data database dimuat `inertia::lazy`.
  - **R-02**: prop `set_bpjs` tidak dibagikan; test membuktikan kredensial tidak muncul di halaman.
  - **`errors` dan redirect-back**: diuji lewat rute login — masukan kosong dialihkan kembali dengan `errors.login`/`errors.password` terisi di halaman berikutnya.
  - **404**: Inertia menjawab halaman `Error` dengan `error.status` 404; JSON menjawab `{"message": "Halaman tidak ditemukan."}` seperti kontrak lama.
  - **`/sanctum/csrf-cookie`**: 204 dan menyegarkan cookie `XSRF-TOKEN`.
  - **CSRF `/api` (R-03)**: `PreventRequestForgery` framework berlaku tanpa pengecualian; permintaan lintas situs tanpa token ditolak 419, dengan token dari sesi yang menerbitkannya diterima.
  - **API key gudang (R-05)**: `akses::kunci_api_gudang` + konfigurasi `config::gudang::GudangUtama` (`GUDANG_API_KEY`); tiga bentuk header diterima, salah/bolong 401, belum dikonfigurasi 500.
  - **Test**: `tests/akses/{kontrak_inertia,csrf,kunci_api}.rs` (6, 6, 5 test; pembantu bersama di `tests/akses/dukungan.rs`) dan `performa_akses_{kontrak_inertia,csrf,kunci_api_gudang}` di `tests/performa/`. Tiga proses terdaftar di matriks, kelima kategorinya lengkap.
- **Catatan #002 ditutup**: sesi 06/12 berhenti setelah mulai F2-09 tanpa mencatatnya. Isi dan sisa lingkupnya dipindah ke baris F2-09 di `TUGAS.md`.

## Hasil verifikasi
| Pemeriksaan | Hasil |
|---|---|
| `rustc -V`, `cargo -V` | 1.100.1 dan 1.100.1 |
| `node --version` | v24.14.1 |
| `laravel --version` | Laravel CLI 0.5.2 |
| `docker version` | Engine 29.10.1 (server), klien 29.10.1 |
| Kompilasi pertama (`cargo build --locked`) | Lolos, 3 menit 1 detik, tanpa peringatan |
| Migrasi dan seeder | 19 migrasi; seeder fasilitas 26 ms, peran 77 ms, total 103 ms (sama dengan komputer lama) |
| `cargo fmt --check`, clippy `-D warnings` | Lolos keduanya |
| `cargo test` (debug, tanpa berhenti di kegagalan pertama) | 140 lulus, 13 diabaikan (suite performa); satu-satunya kegagalan matriks uji adalah tanda centang performa yang belum dicatat, setelah dicatat 16/16 lulus |
| Test pembanding aplikasi lama | Berjalan sungguhan: paritas skema "17 tabel, 12 perubahan tercatat, 241 kolom diperiksa"; 241 izin sama dengan `PeranIzin.php`; seluruh tabel lama tercatat |
| Matriks uji ketat (`MATRIKS_UJI_HARUS_SELESAI=1`) | Melaporkan 5 proses auth yang masih `Uji` sesuai keadaan; tidak ada pelanggaran lain |
| Suite performa release | 13 test lulus, semuanya dalam anggaran. Baru: halaman kontrak inertia 5 kueri tetap, p95 20,8 ms; kunci api gudang 0 kueri, p95 0,3 ms; csrf asal sama 0 kueri, p95 0,3 ms |
| Smart App Control | Tidak memblokir binari test hasil kompilasi |

## Keputusan dan alasan
| Keputusan | Alasan |
|---|---|
| Toolchain dipasang di Windows seperti di komputer lama, bukan di WSL Ubuntu | Keputusan pemilik proyek. Catatan #001 sudah memutuskan jalur Windows lebih cepat dan sederhana |
| Node diambil dari `nodejs.org`, bukan winget | Supaya versinya sama dengan yang tercatat di F0-01 |
| Versi Rust tidak diunci ke versi tertentu | `stable` saat ini memang 1.100.1, sama dengan komputer lama |
| Laravel CLI memakai 0.5.2, bukan 0.5.1 | Itu rilis terbaru resminya; CLI hanya menjalankan perintah proyek dan tidak ikut dikompilasi |
| MSVC dipasang dengan `--nocache` | Ruang disk tipis; tembolok pemasangan hanya diperlukan untuk perbaikan atau pencopotan |
| Kontena database dibuat ulang di komputer ini dengan nama dan setelan yang sama | Kontena `Mariadb` dan `Redis` milik pemilik proyek hanya ada di komputer lama |
| Smart App Control dibiarkan; tidak diubah | Kebijakan keamanan milik pemilik proyek. Mode evaluasi tidak memblokir; kalau nanti memblokir, dilaporkan |
| Prop bersama ditambah `jenis_label`, `kode_klinik`, `kode_group_klinik`; `no_telp` dan `video_youtube` tidak dibagikan | Bentuk prop mengikuti yang dibaca frontend lama (`types/index.d.ts`, dialog pengaturan, `app-shell`); dua kolom itu tidak pernah dibaca frontend lama |
| Prop `set_bpjs` tidak dibagikan (R-02) | Kredensial tidak boleh sampai ke peramban; diteruskan ke Gerbang 1 karena dialog pengaturan BPJS frontend lama membacanya |
| Data prop dari database dimuat dengan `inertia::lazy` | Prop bersama dihitung saat halaman dirender, bukan saat permintaan berakhir redirect; halaman yang dialihkan tidak membayar kuerinya |
| Cookie `sidebar_state` dikecualikan dari enkripsi | Ditulis dan dibaca JavaScript peramban (setelan sidebar); nilai itu bukan data sensitif, seperti `encryptCookies(except: ['sidebar_state'])` aplikasi lama |
| Halaman galat Inertia tetap `Error` dengan prop `error.status`; teks Indonesia di JSON 404 saja | Komponen frontend lama (`errors/not-found`) sudah menyediakan teks menurut status; halaman server hanya perlu statusnya, seperti kontrak lama yang merender `errors/not-found` |
| `errors` dan redirect-back memakai jalur validasi framework (`Valid<T>`/`invalid!`) | Aplikasi lama memakai mekanisme Inertia yang sama: redirect kembali dengan prop `errors` terisi; framework yang mengisinya, jadi tidak dibuat ulang |
| CSRF `/api` memakai `PreventRequestForgery` framework tanpa pengecualian (R-03) | Aplikasi lama melewati CSRF di `api/*` padahal endpointnya memakai sesi; frontend lama sudah mengirim token via axios, jadi pengetatan ini tidak merusaknya |
| `kunci_api_gudang` tanpa parameter kueri `api_key` dan tanpa log `Log::error` per kegagalan | Kunci di URL berisiko masuk log akses; framework sudah mencatat kegagalan HTTP di log aplikasi. Bentuk header (`Bearer`, `X-Gudang-API-Key`, `X-API-Key`) dan bentuk balasan JSON (`success`/`error`/`message`) dipertahankan agar klien antar-instalasi tidak berubah |
| Perbandingan kunci ditulis waktu-konstan sendiri | Pengganti `hash_equals`; dua kunci beda panjang tetap ditolak segera (sama seperti `hash_equals`) |
| Helper `kode_modul_pada` di modul `pengaturan` | Middleware prop butuh modul aktif dari fasilitas yang sudah dimuat, tanpa kueri kedua; logika daftar bawaan dipakai bersama `kode_modul_aktif` |

## Temuan
- Salinan proyek yang pertama saya periksa sedang berlangsung: pukul 11:41 `src/` dan `tests/` belum ada, pukul 11:44 sudah masuk. Jangan menilai kelengkapan salinan sebelum ukuran berkasnya berhenti berubah.
- `target/` yang tersalin hanya berisi dua eksekutable dan `libapp.rlib` dari komputer lama (12 berkas, 0,21 GB), tanpa `deps/`; hasil kompilasi dibangun ulang dari nol.
- `winget` tidak bisa memasang Node 24.14.1 karena daftarnya untuk mayor 24 hanya memuat 24.10.0.
- `msiexec /qn` dari proses tanpa hak administrator gagal dengan 1603 (galat 1925); elevasi harus diminta eksplisit dengan `-Verb RunAs`.
- Instalasi MSI mencatat `MsiSystemRebootPending = 1`: Windows menandai ada mulai ulang yang tertunda sebelum sesi ini. Sampai catatan ini ditulis belum ada pemasangan yang membutuhkannya.
- Klien MariaDB 13.1.2 tidak membaca variabel `MARIADB_PWD`; administrasi lewat `docker exec` memakai berkas opsi sementara (`--defaults-extra-file`) yang dihapus setelah selesai.
- Proses yang dimulai dari shell ZCode (Docker Desktop, `cargo test`) ikut mati saat shell berganti dari cmd.exe ke Git Bash. Docker Desktop kini dinyalakan lewat `explorer.exe` supaya terlepas dari sesi shell.
- `TestResponse::cookie(..)` mengembalikan nilai yang sudah didekripsi; header `X-XSRF-TOKEN` harus berisi nilai terenkripsi cookie `XSRF-TOKEN` yang dibungkus persen pada `Set-Cookie`, lalu di-decode — persis yang dilakukan axios di frontend lama.
- `acting_as` tidak menyimpan pengguna di sesi (dokumen dan sumber framework). Untuk menguji permintaan ber-CSRF sekaligus berpengguna, permintaan perlu `acting_as` **dan** `with_cookies_from` respons yang menerbitkan token.
- Kegagalan pemeriksa test kontrak Inertia sesi 06/12 (`auth.permissions` kosong) bukan bug kode: pengguna ujinya dibuat tanpa penempatan posisi kerja, dan peran memang hanya datang dari posisi. Testnya yang diperbaiki membuat pegawai berperan.
- Halaman kontrak Inertia memakai 5 kueri tetap (izin 2, fasilitas beserta modulnya 2, pengaturan 1) berapa pun banyaknya izin; `acting_as` tidak menyentuh database.

## Terblokir
- Tidak ada yang memblokir Fase 2.
- Belum diputuskan pemilik proyek: commit pertama proyek. `.git` di `medisarva-v2` masih klon `laravel/rust`, jadi seluruh pekerjaan proyek belum pernah tersimpan di git.

## Lanjutan
- F2-10: pindahkan test otorisasi lama ke Rust dan pisahkan kategori test 5 proses auth yang masih `Uji` (`akses_login`, `akses_lupa_sandi`, `akses_atur_ulang_sandi`, `akses_konfirmasi_sandi`, `akses_verifikasi_email`).
- F2-11: laporan Gerbang 1. Disampaikan: usulan R-09 dan R-12, perubahan perilaku R-02 dan R-13, dan keputusan anggaran performa final (F2-04) yang kini punya data endpoint sungguhan.
