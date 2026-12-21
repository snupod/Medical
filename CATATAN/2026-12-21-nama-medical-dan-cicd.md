# Catatan #033 — Nama Medical dan CI/CD demo ke server

- **Dibuka**: 2026-12-21
- **Ditutup**: 2026-12-21
- **Status**: `Selesai` untuk rename dan CI/CD; akses publik demo dicatat terpisah (TD-04)
- **Tugas terkait**: TD-02 sampai TD-05 di `TUGAS.md`
- **Versi rilis**: `0.4.0-alpha.2` (MINOR), tag `v0.4.0-alpha.2`

## Tujuan
Pemilik proyek meminta: nama aplikasi tidak lagi "medisarva" melainkan **Medical**; kode
di-push ke GitHub; GitHub Actions melakukan build; hasil build dikirim ke server demo
`root@109.123.235.168` port `20143` dan demo dijalankan di sana.

## Yang dikerjakan
- **Ganti nama Medical**: paket Cargo `medisarva-v2` → `medical`; `APP_NAME=Medical` di `.env`
  dan `.env.example`; teks cadangan antarmuka dan handler `pendaftaran`; judul `AGENTS.md`,
  `DIAGRAM.md`, dan `LICENSE.md`; database CI `medical_test`. Riwayat `TUGAS.md`/`CATATAN/`
  dan rujukan ke aplikasi lama `medisarva/` sengaja tidak diubah karena itu catatan sejarah.
- **Akun demo**: command `demo:akun` (`src/demo/akun.rs`) membuat posisi kerja `Demo`,
  peran `Admin`, akun `demo@medical.test` (sandi `demo-medical`), dan baris `staff`
  penempatannya; idempoten. Diuji di `tests/demo/akun.rs` (bisa login, tetap ada setelah reset).
- **CI/CD**: `.github/workflows/deploy.yml` berjalan setelah workflow CI sukses di `main`:
  build binary release + aset Vite, paket rilis, kirim lewat SSH, buat direktori rilis baru,
  arahkan symlink `current`, jalankan `migrate`, `db:seed`, `demo:akun`, `demo:persiapan`,
  lalu restart layanan. Bila secret `DEPLOY_SSH_KEY` belum ada, tahap deploy dilewati dengan
  pemberitahuan.
- **Server** (VPS Ubuntu 24.04, Docker berisi MariaDB 11.8, Redis 8, Elasticsearch):
  pengguna sistem `medical`; `/opt/medical/{releases,shared}` dengan storage bersama;
  `.env` di `/opt/medical/shared/.env` (640, medical); database `medical_demo`; nginx port 80
  sebagai proxy ke `127.0.0.1:8000`; unit `medical.service` dan `medical-queue.service`.
  `APP_KEY` dibuat langsung di server (tidak pernah tampil di obrolan), kredensial MariaDB/Redis
  diambil dari kontena di server, Redis memakai db 0 sesuai permintaan pemilik.
- **Kunci SSH deploy** dibuat di `%TEMP%\opencode\medical_deploy` (di luar repo); kunci
  publiknya sudah ditambahkan ke `authorized_keys` server dan diuji. Kunci privatnya harus
  disalin pemilik ke secret GitHub `DEPLOY_SSH_KEY`.
- **HTTPS**: Certbot (metode webroot `/var/www/certbot`) menerbitkan sertifikat Let's Encrypt
  untuk `medical.snupod.web.id`; nginx memuat blok 443 dan mengalihkan 80 → 443 (kecuali jalur
  ACME). `APP_URL` menjadi `https://medical.snupod.web.id`. Aplikasi mempercayai proxy lokal
  `127.0.0.1` (nginx) lewat `trust_proxies` agar skema dan IP klien terbaca benar.

## Keputusan dan alasan
| Keputusan | Alasan |
|---|---|
| Riwayat dokumen tidak diganti namanya | `TUGAS.md`/`CATATAN/` adalah catatan sejarah; menulis ulang akan mengaburkan apa yang benar-benar terjadi |
| Deploy dipicu `workflow_run` CI sukses | Build tidak di-deploy bila test CI gagal |
| Artefak rilis: binary + `public/` + `resources/views/` | Sesuai panduan deployment framework; migrasi dan seeder sudah tertanam di binary |
| Rilis per-SHA dengan symlink `current` | Rollback cukup mengarahkan symlink ke rilis lama |
| `.env` dan `storage` di `shared/` | Bertahan antar-rilis; tidak pernah ikut di repo |
| Database demo terpisah `medical_demo` + guard `DEMO_DATABASE` | Reset demo tidak mungkin menyentuh database SIMRS asli |
| Server memakai `runuser -u medical` saat deploy | Berkas yang ditulis aplikasi tetap milik pengguna layanan |

## Hasil verifikasi
| Pemeriksaan | Hasil |
|---|---|
| `cargo test --test demo` (10 test) | Lulus setelah rename dan akun demo |
| Suite penuh `cargo test` | **825 lulus, 0 gagal, 144 diabaikan** (36 target; yang diabaikan suite performa) |
| `cargo fmt --check` | Lolos |
| SSH ke server dengan kunci deploy baru | Berhasil (`vps-yxtmib-22488`) |
| nginx, unit systemd, `.env`, database `medical_demo` | Terpasang dan terverifikasi di server |
| Deploy Demo #1 (commit `35cd158`) | Build sukses (11m 14s); rilis aktif di `/opt/medical/releases/35cd158…`; `medical.service` dan `medical-queue.service` aktif |
| Data demo di server | 1 akun (`demo@medical.test`), 1 posker, 1 staff, 1 peran posker, **232 tabel baseline** |
| Akses HTTP di server (`Host: 109.123.235.168`) | 200 pada `/` dan `/login` |
| Akses publik `http://medical.snupod.web.id` | **200** pada `/` dan `/login` (DNS Cloudflare, `APP_URL` disesuaikan); IP publik bersama tetap hanya menjawab halaman panel bila dipanggil tanpa domain |
| HTTPS `https://medical.snupod.web.id/login` | **200**, sertifikat Let's Encrypt valid (sampai 2027-03-21, perpanjangan otomatis); `http://` dijawab **301** ke https |
| Deploy rilis `ddf655d` (0.4.0-alpha.2) | Rilis aktif, kedua layanan aktif, HTTPS `/login` **200**; `Cargo.lock` sempat tertinggal dari versi baru sehingga build `--locked` gagal, diperbaiki lalu deployed ulang |

## Terblokir
- Tidak ada. Domain `medical.snupod.web.id` sudah diarahkan ke VPS dan aplikasi menjawab 200.

## Lanjutan
- Data contoh demo lintas modul menyusul sesuai keputusan pemilik.
- Bila Cloudflare dipakai sebagai proxy (bukan DNS saja), setel mode SSL **Full (strict)** (jangan Flexible, karena redirect 80 → 443 akan berputar) dan tambahkan rentang Cloudflare ke `trust_proxies`.
- Pertimbangkan rotasi kredensial MariaDB/Redis karena sudah dikirim lewat obrolan.
