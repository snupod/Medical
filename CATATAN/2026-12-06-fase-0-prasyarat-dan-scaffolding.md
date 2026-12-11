# Catatan #001 — Fase 0: prasyarat, scaffolding, dan Fase 1

- **Dibuka**: 2026-12-06 09:10
- **Ditutup**: 2026-12-06 09:45
- **Status**: `Selesai` untuk Fase 0 (F0-01 sampai F0-07). Fase 1 dimulai.
- **Tugas terkait**: F0-01 sampai F0-08, F1-01 di `TUGAS.md`

## Tujuan
Menyiapkan prasyarat, membuat proyek `medisarva-v2` dari kerangka resmi Laravel Rust, mengonfigurasi database dan cache, membersihkan kerangka, lalu membuktikan build, lint, migrasi, test, dan `/up` berjalan.

## Yang dikerjakan
1. Memeriksa prasyarat (Rust, Node, Docker, CLI Laravel).
2. Membuktikan apakah binari hasil kompilasi Rust bisa dijalankan di Windows, termasuk mendiagnosis kebijakan yang memblokir.
3. Memeriksa dan menjalankan pemasang CLI Laravel resmi.
4. Mengambil kerangka resmi Laravel Rust ke `D:\develop\medisarva-v2`.
5. Memverifikasi MariaDB dan Redis lokal milik pemilik proyek, lalu membuat database proyek.
6. Menyusun `Cargo.toml`, `.env`, `.env.testing`, `TUGAS.md`, catatan ini, dan aturan proyek di `AGENTS.md`.
7. Kompilasi pertama, mengisi `APP_KEY` lewat `key:generate`.
8. Membersihkan contoh kerangka dan dependensi yang tidak terpakai, mengaktifkan lint, menyesuaikan CI ke MariaDB.
9. Verifikasi akhir: format, build, clippy, migrasi, test, dan `GET /up`.

## Keadaan lingkungan (terukur)
| Komponen | Hasil |
|---|---|
| Rust | `rustc 1.100.1`, `cargo 1.100.1`, toolchain `stable-x86_64-pc-windows-msvc`, terpasang di `%USERPROFILE%\.cargo\bin` dan **belum ada di PATH shell ZCode** (perlu `export PATH="$HOME/.cargo/bin:$PATH"`). |
| MSVC | Build Tools di `C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools`; kompilasi dan tautan berhasil. |
| Node / npm | `v24.14.1` / `11.14.1`. Belum ada `npm install` karena frontend ditunda. |
| Docker | Docker Desktop 29.4.2 (backend WSL2), Compose v5.1.3. Tidak dipakai untuk toolchain. |
| CLI Laravel | `Laravel CLI 0.5.1` di `~/.laravel/bin/laravel.exe`. Pemasang menambahkan folder itu ke **depan PATH pengguna**, sehingga di terminal baru perintah `laravel` mengarah ke CLI ini dan mendahului `Laravel Installer 5.25.3` (PHP) di `AppData\Roaming\Composer\vendor\bin`. Shell ZCode yang sedang berjalan belum memuat PATH baru. |
| MariaDB | Kontena `Mariadb` (`mariadb:latest` = 13.1.2), `127.0.0.1:3306`. Kredensial dari pemilik proyek, disimpan hanya di `.env` dan `.env.testing`. Server: `utf8mb4`, `utf8mb4_uca1400_ai_ci`, `max_connections` 151. |
| Redis | Kontena `Redis` 8.12.1, `127.0.0.1:6379`, tanpa auth, 16 database. Proyek memakai indeks 2 (default) dan 3 (cache). |
| Kedua kontena tersebut | Milik pemilik proyek. **Jangan diubah, dihentikan, atau dihapus.** |

## Hasil verifikasi
| Pemeriksaan | Hasil |
|---|---|
| `cargo run` program uji, sebelum Smart App Control dimatikan | **Gagal**: "An Application Control policy has blocked this file" (os error 4551), di `%TEMP%` dan di `D:\develop`. |
| Perintah shell ZCode setelah perubahan pertama pemilik proyek (±09:20) | **Gagal**: `git.exe` ikut terblokir, shell tidak bisa dimulai. |
| `cargo run` program uji, setelah Smart App Control dimatikan (registry `0`) | **Lolos**: `rust ok`, exit 0, di `%TEMP%` dan di `D:\develop`. `git` kembali normal (2.56.1). |
| Unduh `laravel.com/install.ps1` lewat curl dan PowerShell | **Gagal**: HTTP 403 (`Cf-Mitigated: challenge`). |
| Pemasang CLI dari aset rilis GitHub resmi (`laravel/cli-releases` v0.5.1) | **Lolos**: "Installed Laravel CLI 0.5.1", `laravel --version` menjawab `Laravel CLI 0.5.1`. |
| Koneksi TCP ke 3306 dan 6379 dari Windows; `PING` Redis; login MariaDB | **Lolos** semuanya. |
| Skrip resmi penentu lokasi dokumentasi (`docs-path.mjs`) | **Lolos**: menunjuk `…\laravel-rust-0.2.0\docs`. |
| `cargo fetch` | **Lolos**. |
| `cargo build` pertama | **Lolos**: 2 menit 12 detik. |
| `key:generate` | **Lolos**: "Application key set." |
| `cargo build` setelah pembersihan | Awalnya **gagal** karena kesalahan saya (closure mengembalikan `&mut MiddlewareGroup`, bukan `()`); setelah diperbaiki **lolos** (6,1 detik). |
| `cargo fmt` | **Lolos**. |
| `cargo clippy --all-targets -- -D warnings` | **Lolos** (1,77 detik). |
| `migrate` | **Lolos**: 3 migrasi; 9 tabel di `medisarva_v2` (`cache`, `cache_locks`, `failed_jobs`, `job_batches`, `job_batch_jobs`, `jobs`, `migrations`, `sessions`, `users`). |
| `cargo test` | **Lolos**: 1 test lolos, 0 gagal, 0 warning. Framework membuat salinan database test `medisarva_v2_test_1` di MariaDB. |
| `GET /up` di server yang berjalan | **Lolos**: HTTP 200. |
| `GET /` dan path tak dikenal | HTTP 404 (sesuai harapan: belum ada route selain `/up`). |

Jumlah test dijalankan: 1 (lolos 1, gagal 0, warning 0).

## Temuan
1. **Smart App Control Windows** adalah penyebab utama blokir. Registry `VerifiedAndReputablePolicyState` dan log CodeIntegrity (event 3077 dan 3033, kebijakan `{0283AC0F-FFF1-49AE-ADA1-8A933130CAD6}`) menunjuk ke sana. Keadaan ini bukan galat konfigurasi Rust.
2. **Setelah Smart App Control dimatikan, semua berjalan normal di Windows tanpa restart.**
3. **Salinan database test per-test bekerja di MariaDB** dengan pengguna `root`. Ini salah satu syarat Gerbang 1 dan sudah terpenuhi lebih awal.
4. **Kerangka resmi memakai `database/schema`** sebagai tempat skema terkonsolidasi (squash migrasi) untuk mempercepat pembuatan salinan database test. Berguna nanti untuk ±280 tabel.
5. **`.env.testing` tidak diabaikan oleh `.gitignore` bawaan kerangka.** Sudah ditambahkan agar kredensial lokal tidak ikut ter-commit.
6. Kerangka resmi berisi `.git` milik `laravel/rust` (shallow, cabang `0.x`). Belum diputuskan apakah dipertahankan atau diganti repositori proyek.

## Keputusan dan alasan
| Keputusan | Alasan |
|---|---|
| Rust dijalankan langsung di Windows; jalur Docker untuk toolchain ditinggalkan; image `rust:1-bookworm` dihapus | Smart App Control sudah dimatikan pemilik proyek. Jalur Windows lebih cepat dan sederhana. |
| Memakai MariaDB dan Redis yang sudah ada; tidak membuat kontena database baru | Instruksi pemilik proyek. |
| Scaffold diambil langsung dari repositori kerangka resmi, bukan lewat `laravel new` | Saat itu pemasang resmi diblokir untuk klien non-browser. Isinya sama: kerangka `laravel/rust` cabang `0.x`. CLI resmi tetap dipasang setelah Smart App Control dimatikan. |
| Database `medisarva_v2` (pengembangan) dan `medisarva_v2_test` (dasar salinan test), keduanya `utf8mb4_unicode_ci` | Mengikuti collation aplikasi lama dan menghindari bentrok nama. |
| `.env.testing` memakai database `_test` dan diabaikan git | Test tidak menyentuh database pengembangan; kredensial tidak masuk repositori. |
| 14 berkas contoh kerangka dihapus (halaman `Welcome`, handler, event dan listener contoh, perintah `inspire` dan jadwalnya, middleware contoh, route `api/version` dan channel contoh, dua test contoh, seeder "Test User", contoh `Sentry`) | Aturan: tidak menumpuk fungsi yang tidak berfungsi. Semua akan dibuat ulang sesuai kebutuhan nyata di fase berikutnya. |
| Dependensi `serde`, `serde_json`, `thiserror`, `tokio`, `tracing` dibuang dari `Cargo.toml` | Tidak dipakai setelah contoh dihapus. Ditambahkan lagi saat benar-benar dipakai. |
| Lint di `[lints]` `Cargo.toml` (`dead_code = deny`, clippy `too_many_lines = warn`) dan `clippy.toml` (ambang 50 baris) | Satu definisi untuk semua target; dipaksa oleh `clippy -D warnings`. |
| CI (`.github/workflows/ci.yml`) dialihkan dari Postgres ke MariaDB | Konfigurasi lama tidak akan berfungsi untuk proyek ini. **Belum diverifikasi** karena perlu push ke GitHub. |
| `/` sementara menjawab 404 | Route `/` milik aplikasi lama mengarah ke dashboard atau login; dibuat di Fase 2 bersama auth. |

## Terblokir
Tidak ada yang menghambat Fase 2.

## Lanjutan (urutan)
1. Fase 1: salin 8 skill ke `D:\develop\.agents\skills\` dan periksa salinannya identik.
2. Fase 2: mulai dari peta modul (pemilik tabel dan arah dependensi), lalu skema inti dan seeder, auth, otorisasi, kontrak Inertia, infra test (`PenghitungQuery`, matriks uji, suite performa).
3. Belum diputuskan pemilik proyek: nasib `.git` kerangka dan isi `README.md`/`LICENSE.md` bawaan kerangka.
