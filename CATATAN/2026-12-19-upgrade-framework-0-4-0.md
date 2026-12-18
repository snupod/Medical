# Catatan #031 — Upgrade framework 0.3.0 → 0.4.0

- **Dibuka**: 2026-12-19
- **Ditutup**: 2026-12-19
- **Status**: `Selesai`
- **Tugas terkait**: pembaruan framework di `TUGAS.md` (mengikuti pola PE-01/#004)
- **Versi rilis**: `0.3.1-alpha.1` (PATCH: pemeliharaan tanpa fitur baru), tag `v0.3.1-alpha.1`

## Tujuan
Pemilik proyek meminta upgrade `laravel-rust` 0.3.0 → 0.4.0. Dikerjakan mengikuti skill `upgrading-laravel-rust`: naikkan versi di `Cargo.toml`, perbarui lockfile, baca `upgrade.md` versi baru secara penuh, terapkan perubahan yang berlaku dari terlama ke terbaru, lalu verifikasi (fmt, clippy, test, route:list).

## Yang dikerjakan
- Versi awal terkonfirmasi: `cargo pkgid laravel-rust` = `laravel-rust@0.3.0` (registry crates.io), tidak ada override lokal (`.cargo/config.local.toml` tidak ada, tidak ada `[patch.crates-io]`).
- `cargo info laravel-rust`: terbaru **0.4.0**. `Cargo.toml` `version = "0.3"` → `"0.4"` (fitur `database-mysql` + `redis` dipertahankan), lalu `cargo update -p laravel-rust` → lockfile menunjuk 0.4.0 (30 paket berubah; `jiff` 0.2 keluar, `aws-lc-rs`/`cmake` masuk sebagai dependensi framework).
- **Panduan `upgrade.md` 0.4.0** dibaca penuh; seksi yang berlaku hanya v0.4.0 (v0.3.0 sudah diterapkan pada #004). Yang berlaku pada proyek:
  1. **Rule validasi `one_of` kini mengambil array**: 28 titik `one_of("a", "b")` → `one_of(["a", "b"])` di 17 berkas (`layanan_khusus` ×5 berkas, `pelayanan` ×6, `sdm_payroll` ×2, `program_kesehatan` ×2, `penunjang` ×3, `rawat_inap` ×1). Tidak ada `not_one_of`, rule `contains`/`doesnt_contain`, maupun conditional rule (`required_if` dsb.) di kode, jadi tidak ada penyesuaian lain. Sintaks diverifikasi ke `docs/validation.md` 0.4.0.
  2. **`laravel::str::Ulid` bukan lagi re-export crate `ulid`**: `Ulid::new()` → `laravel::str::ulid()` di 4 titik — `sdm_payroll/unggah.rs` (nama berkas unggahan; import `laravel::str::Ulid` dihapus), `pengaturan/actions.rs` (nama berkas profil), `pasien/actions.rs` (nama berkas pasien), `tests/kasir/dukungan.rs` (kode faktur). Nilai yang dihasilkan kini huruf kecil; tidak ada tabel berkunci ULID dan tidak ada pencarian nilai lama, jadi tidak perlu migrasi data. MariaDB memakai collation case-insensitive pula. Tidak ada `ulid::Ulid`, `.increment()`, `with_source`, atau dependensi `ulid` di `Cargo.toml` proyek.
  3. **Tidak berlaku**: tidak ada field/metode `load_where` pada model proyek; tidak ada literal struct `TypesenseEngine` (pencarian memakai `SEARCH_ENGINE=database`).
- **Perilaku baru yang dicatat**: cookie remember-me dari 0.3.0 tidak lagi diterima (0.4.0 memeriksa tanggal kedaluwarsa pada cookie) — pengguna "ingat saya" akan diminta masuk ulang setelah sesi berakhir. Tidak ada tindakan kode.
- Salinan skill di `.agents/skills/` tidak mereferensikan API yang berubah (dicari `one_of(`, `Ulid::new`, `load_where`, `TypesenseEngine` — nol hasil), jadi tidak ada yang perlu disesuaikan.

## Hasil verifikasi
| Pemeriksaan | Hasil |
|---|---|
| `cargo pkgid laravel-rust` | `laravel-rust@0.4.0` |
| `cargo fmt` | Bersih |
| `cargo clippy --all-targets -- -D warnings` | Lolos, exit 0 (kompilasi pertama framework 0.4: 4m 30s) |
| `cargo test` (debug, seluruh suite) | **814 lulus, 0 gagal, 144 diabaikan** (35 suite; yang diabaikan adalah suite performa `#[ignore]`) |
| `cargo run -- route:list` | Exit 0, **614 rute** terdaftar |

Catatan: exit code 1 semu muncul sekali pada clippy pertama karena redirection stderr PowerShell (`2>&1 | Select-Object`); pemeriksaan ulang tanpa pipa menunjukkan `EXIT=0`. Suite performa release (`cargo test --release --test performa -- --ignored`) tidak dijalankan pada upgrade ini — lihat Lanjutan.

## Keputusan dan alasan
| Keputusan | Alasan |
|---|---|
| Hanya seksi v0.4.0 yang diterapkan | Versi awal 0.3.0; seksi v0.3.0 dan v0.2.0 di `upgrade.md` sudah diterapkan pada #004 |
| Transformasi `one_of` mekanis lewat skrip regex, lalu diverifikasi `rg` (nol `one_of("` tersisa) dan kompilasi | 28 titik dengan pola seragam `one_of("...", ...)` satu baris; tulisan ulang per titik lebih rawan salah ketik. Skrip menulis UTF-8 tanpa BOM dan mempertahankan akhir baris berkas |
| `Ulid::new()` diganti `laravel::str::ulid()` tanpa migrasi data | ULID di proyek hanya untuk nama berkas unggahan dan kode faktur test — nilai baru selalu dibuat baru, tidak ada pencarian nilai lama; MariaDB juga memakai collation case-insensitive |
| Suite performa release tidak dijalankan | Verifikasi menurut skill `upgrading-laravel-rust` adalah fmt + clippy + test + route:list, semuanya lulus; suite performa dijalankan terpisah di gerbang performa (lihat Lanjutan) |

## Terblokir
- Tidak ada.

## Lanjutan
- Jalankan suite performa release pada 0.4.0 di gerbang performa berikutnya: `cargo test --release --test performa -- --ignored --nocapture` (bandingkan latensi dan hitungan kueri terhadap anggaran; pada 0.3.0 tercatat di #004).
- Pengguna dengan cookie remember-me dari 0.3.0 akan diminta masuk ulang setelah sesi berakhir — perilaku bawaan 0.4.0, tidak ada tindakan.
- `.env` sesi ini dibuat baru dari data compose kontena lokal (MariaDB `rootpassword`, database `medisarva_v2` + `medisarva_v2_test` dibuat di kontena); `APP_KEY` diisi manual `base64:` 32 byte karena CLI `laravel` menolak perintah sebelum binary terkompilasi (`the application has no binary`) — kini binary sudah terbuild, `cargo run -- key:generate` dapat dipakai bila kunci perlu dirotasi.
