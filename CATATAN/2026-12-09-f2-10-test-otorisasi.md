# Catatan #005 — F2-10: test otorisasi lama dan kategori proses auth

- **Dibuka**: 2026-12-09 14:20
- **Ditutup**: 2026-12-09 14:45
- **Status**: `Selesai` untuk F2-10
- **Tugas terkait**: F2-07, F2-10, F2-11 di `TUGAS.md`

## Tujuan
Memindahkan test otorisasi aplikasi lama ke Rust (`OtorisasiIzinTest`, `RantaiOtorisasiTest`), melengkapi kategori test yang kurang pada 5 proses auth yang masih `Uji` (`akses_login`, `akses_lupa_sandi`, `akses_atur_ulang_sandi`, `akses_konfirmasi_sandi`, `akses_verifikasi_email`), sehingga seluruh proses terdaftar berstatus `Selesai` dan syarat matriks ketat untuk Gerbang 1 terpenuhi.

## Yang dikerjakan
- **Port `OtorisasiIzinTest`** ke `tests/kernel_peran_izin.rs` (+5 test, murni tanpa database):
  - `sukses_peran_izin_pasangan_tidak_boleh_dimiliki` (12 pasangan dari `harusDitolak`, penjaga aturan hak akses yang pernah terbalik),
  - `sukses_peran_izin_pasangan_wajib_dimiliki` (19 pasangan dari `harusDimiliki`),
  - `sukses_peran_izin_wildcard_tidak_tersisa_dalam_hasil`,
  - `sukses_peran_izin_setiap_domain_punya_aksi` (memakai `peran_izin::daftar_domain()` yang ditambahkan ke kernel untuk keperluan ini),
  - `sukses_peran_izin_daftar_peran_klinik_tidak_melebihi_seluruh_peran`.
  - `admin_memiliki_izin_paling_banyak` tidak diporting terpisah: ia ikut terjaga `sukses_peran_izin_admin_mendapat_seluruh_izin` (admin = seluruh izin).
- **Port `RantaiOtorisasiTest`** (penjaga tanpa-superuser-implisit):
  - `tests/akses/izin_pengguna.rs` (+3): `sukses_akses_izin_pengguna_posker_tanpa_peran`, `sukses_akses_izin_pengguna_peran_kustom_hanya_domainnya` (peran buatan pengguna dengan satu izin), `sukses_akses_izin_pengguna_admin_melalui_posker` (peran = Admin dan izin = seluruh matriks).
  - `tests/akses/middleware.rs` (+1): `gagal_akses_otorisasi_tanpa_posker` (akun tanpa data pegawai ditolak 403 di halaman berizin).
  - Kasus `pengguna_tanpa_posker_tidak_memiliki_izin_sama_sekali` sudah terjaga `sukses_akses_izin_pengguna_tanpa_posker`; `gate_menolak_pengguna_tanpa_posker` setara kasus HTTP yang diporting.
- **Kategori 5 proses auth dilengkapi** (`tests/akses/sandi_dan_verifikasi.rs` +7, `tests/performa/main.rs` +5):
  - `akses_lupa_sandi`: `gagal_akses_lupa_sandi_email_tidak_valid`, `peringatan_akses_lupa_sandi_tanpa_peringatan`, `performa_akses_lupa_sandi` (1 kueri: token disimpan di cache, bukan database).
  - `akses_atur_ulang_sandi`: `alur_akses_atur_ulang_sandi` (utuh lewat HTTP: minta tautan → buka halaman dari tautan → atur ulang → masuk), `peringatan_akses_atur_ulang_sandi_tanpa_peringatan` (token sekali pakai), `performa_akses_atur_ulang_sandi` (4 kueri: cari pengguna, perbarui sandi, muat ulang pengguna).
  - `akses_konfirmasi_sandi`: `alur_akses_konfirmasi_sandi` (halaman dulu, lalu konfirmasi), `peringatan_akses_konfirmasi_sandi_tanpa_peringatan`, `performa_akses_konfirmasi_sandi` (0 kueri; sampel diukur setelah `app.travel(2.menit)` supaya batas 6/menit tidak menghentikan 50 sampel dengan 429).
  - `akses_verifikasi_email`: `alur_akses_verifikasi_email` (halaman notice → kirim tautan → buka tautan → dasbor), `performa_akses_verifikasi_email` (2 kueri).
  - `akses_login`: `performa_akses_login` (1 kueri).

## Hasil verifikasi
| Pemeriksaan | Hasil |
|---|---|
| `cargo fmt`, clippy `-D warnings` | Lolos |
| `cargo test` (debug, tanpa berhenti di kegagalan pertama) | **157 lulus, 0 gagal**, 18 diabaikan (suite performa) |
| Matriks uji biasa | 16/16: 12 proses terdaftar, 175 fungsi test |
| Matriks uji ketat (`MATRIKS_UJI_HARUS_SELESAI=1`) | **Hijau**: seluruh proses `Selesai` |
| Suite performa release | **18/18 lulus**, semuanya dalam anggaran (login p95 2,9 ms; lupa 1,8 ms; atur ulang 2,0 ms; konfirmasi 3,2 ms; verifikasi 0,2 ms) |

## Keputusan dan alasan
| Keputusan | Alasan |
|---|---|
| Test performa konfirmasi sandi menggeser jam antar sampel dengan `app.travel(2.minutes())` | Batas 6/menit yang dijaga proses ini memang menghentikan permintaan ke-7 dengan 429; menguras jendelanya dengan jam aplikasi (cache memori mengikuti `system_now`) menjaga pengukuran tetap pada jalur asli |
| `admin_memiliki_izin_paling_banyak` tidak dibuat sebagai test terpisah | `sukses_peran_izin_admin_mendapat_seluruh_izin` menyatakan admin memegang seluruh izin, sehingga sifat "paling banyak" sudah terjaga; test tambahan hanya akan mengulang hal yang sama |
| Port diuji pada perilaku baru (rantai izin lewat `izin_pengguna`), bukan pada API Spatie lama | Kesimpulan F2-06: peran pengguna hanya datang dari posisi kerja; API lama tidak dipindahkan |

## Temuan
- `assert_redirect_back_with_errors` menuntut `from(..)` pada permintaan; pesan galatnya sudah menjelaskan.
- `mail::fake()` bertanda `#[must_use]`: membuangnya langsung mematikan pemalsuan; wajib diikat ke nama.
- 5 proses auth dan semua proses lain kini `Selesai`; satu-satunya yang masih membuka Fase 2 adalah F2-04 (anggaran performa final) dan F2-06 (`KunciAtomik`, stempel audit — menunggu pemakai pertama).

## Terblokir
- Tidak ada.

## Lanjutan
- F2-11: laporan Gerbang 1 untuk pemilik proyek — keputusan yang diminta: usulan R-09 (tabel Spatie tidak dibuat ulang) dan R-12 (pengaturan tidak diisi seeder), perubahan perilaku R-02 (kredensial tidak dibagikan) dan R-13 (`KODE_FASILITAS` tak dikenal menggagalkan penyalaan), serta penetapan anggaran performa final (F2-04).
