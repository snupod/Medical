# Catatan #004 — Pembaruan framework 0.2.0 → 0.3.0

- **Dibuka**: 2026-12-09 13:40
- **Ditutup**: 2026-12-09 14:05
- **Status**: `Selesai`
- **Tugas terkait**: PE-01 di `TUGAS.md`

## Tujuan
Framework masih beta; pemilik proyek meminta memeriksa pembaruan dan menariknya. Diterapkan mengikuti skill `upgrading-laravel-rust`: naikkan versi, baca panduan upgrade versi baru, terapkan yang berlaku, lalu verifikasi.

## Yang dikerjakan
- **Versi**: `cargo pkgid laravel-rust` menunjuk 0.2.0 (lockfile); `cargo info laravel-rust` menunjukkan terbaru **0.3.0**; tidak ada override lokal (`[patch]` atau `config.local.toml`).
- **Naikkan versi**: `Cargo.toml` `version = "0.2"` → `version = "0.3"` (fitur `database-mysql` dan `redis` dipertahankan), lalu `cargo update -p laravel-rust`. Lockfile kini menunjuk 0.3.0. Driver database internal framework diganti dari sqlx ke lapisan sendiri di atas `mysql_async`.
- **Panduan `upgrade.md` 0.3.0** dibaca penuh; yang berlaku pada proyek:
  1. **API database dipadatkan**: `AnyTransaction` → `Transaction` di seluruh 17 berkas migrasi proyek. Tidak ada `AnyConnection`, `AnyQuery`, `AnyRow`, `connection_for`, `default_connection_for`, `db::sqlx`, atau `sqlx::` lain di kode proyek.
  2. **Galat CSRF berubah 419 → 403 `TokenMismatch`**: dipulihkan ke 419 lewat `errors.render` di `src/app.rs`, karena frontend lama menunggu 419 di dua tempat (`resources/js/app.tsx`: interceptor axios memuat ulang token, listener Inertia mengarahkan ke `/login`) dan frontend tidak boleh diubah. Isi respons mengikuti bentuk lama: JSON `{"message": "CSRF token mismatch."}` untuk permintaan JSON, halaman `laravel-error` untuk yang lain. Empat test CSRF yang menegakkan 419 tetap lulus tanpa diubah.
  3. **Salinan skill diperbarui**: `database-and-models/SKILL.md` di kedua lokasi (workspace dan `medisarva-v2/.agents/skills`) — contoh migrasi kini `&mut Transaction<'_>` dan `&Connection`.
- **Perilaku baru yang tidak perlu tindakan**, dicatat untuk diingat: fallback hanya GET/HEAD (permintaan lain ke URI tak dikenal langsung 404); rute API menjawab 404/405 JSON; koneksi menganggur ditutup setelah 75 detik (`SERVER_IDLE_TIMEOUT`); koneksi tulis-sticky bawaan aktif; `jobs` (queue database) berindeks `(queue, id)` — proyek memakai queue Redis, jadi tidak relevan.
- **Pembaruan lain di lockfile**: 40-an crate ikut naik/turun mengikuti dependensi framework (misalnya `sha2` 0.11 → 0.10, `tokio` versi baru, `mysql_async` masuk).

## Hasil verifikasi
| Pemeriksaan | Hasil |
|---|---|
| `cargo pkgid laravel-rust` | `laravel-rust@0.3.0` |
| `cargo fmt`, clippy `-D warnings` | Lolos keduanya |
| `cargo test` (debug, tanpa berhenti di kegagalan pertama) | **141 lulus, 0 gagal**, 13 diabaikan (suite performa); termasuk seluruh test hitungan kueri pasti — penghitung tetap membaca span driver baru |
| `cargo run -- route:list` | 16 rute terdaftar, seperti sebelumnya |
| Suite performa release | 13 test lulus, semuanya dalam anggaran. Latensi turun dibanding 0.2.0: baca satu baris p95 6,3 → 1,0 ms; halaman daftar 10,5 → 3,7 ms; tulis 39,2 → 11,0 ms; halaman kontrak inertia 20,8 → 8,6 ms; seeder peran 35,5 → 19,5 ms; kunci api 0,32 → 0,15 ms; csrf 0,30 → 0,10 ms; permintaan tanpa database 59 → 40 µs. Hitungan kueri setiap test tetap persis |

## Keputusan dan alasan
| Keputusan | Alasan |
|---|---|
| Status 419 dipulihkan lewat `errors.render`, bukan mengikuti 403 bawaan 0.3.0 | Kontrak dengan frontend lama adalah inti F2-09; perubahan perilaku framework tidak boleh mengubah halaman yang dibaca frontend lama. Dicatat untuk Gerbang 1 |
| Migrasi diubah tanpa menambah berkas baru | Perubahan tanda tangan saja; isi skema tidak berubah |
| Salinan skill disesuaikan, bukan ditimpa dari sumber | Paket crates.io 0.3.0 tidak menyertakan berkas skill; salinan kerangka di GitHub tidak ditarik ke proyek karena `.git` proyek masih milik kerangka |

## Temuan
- `cargo update -p laravel-rust` menarik seluruh dependensi ikutannya; `Cargo.lock` berubah besar (wajar untuk upgrade minor framework beta).
- Kesalahan sed yang berulang: `&` pada string pengganti berarti teks yang dicocokkan, jadi `s/&mut AnyTransaction/&mut Transaction/` menghasilkan teks kacau; diperbaiki dengan penggantian kedua.
- Pemeriksaan `docker version` dari shell tanpa folder `docker` di PATH melapor gagal padahal mesin hidup — jangan menyimpulkan Docker mati sebelum PATH dicek.

## Terblokir
- Tidak ada.

## Lanjutan
- F2-10: pindahkan test otorisasi lama dan lengkapi kategori 5 proses auth yang masih `Uji`.
- F2-11: laporan Gerbang 1 — kini juga menyampaikan keputusan pemulihan 419 dan anggaran performa final dengan data driver baru.
