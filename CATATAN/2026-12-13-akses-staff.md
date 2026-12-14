# Catatan #021 — Atur akses per staff: menu dan CRUD yang diizinkan

- **Dibuka**: 2026-12-13
- **Status**: `Berjalan` (kode + test + migrasi selesai; uji peramban pemilik pending, server dev perlu restart)
- **Tugas terkait**: F5-04 di `TUGAS.md` (baru); memperluas proses `akses_izin_pengguna` dan `sdm_pegawai` (tanpa proses baru)
- **Konteks**: lanjutan UI SDM (#020). Pemilik meminta dari menu Staff bisa mengatur tiap staff bisa akses menu apa dan diizinkan CRUD apa.

## Tujuan

1. Modal "Atur Akses" pada baris staff: centang izin per domain (`domain.aksi`) — domain adalah menu, aksi `view/create/update/delete` menentukan CRUD.
2. Izin efektif staff = izin dasar dari rantai posker→peran, diubah oleh override per akun pengguna (beri/tolak) yang disimpan sebagai selisih terhadap izin dasar.
3. Perubahan langsung tercermin pada visibilitas menu dan gerbang `can(..)` karena keduanya membaca `izin_pengguna` yang sama.

## Keputusan rancangan

| Keputusan | Alasan |
|---|---|
| Tabel baru `user_permissions` (user_id, permission_id, diizinkan) milik modul `akses` | `model_has_roles`/`model_has_permissions` R-09 tidak dibuat ulang karena tak terpakai di lama; kebutuhan pemilik hari ini adalah override eksplisit, dicatat sebagai revisi R-09. Menyimpan hanya selisih: beri untuk izin di luar dasar, tolak untuk izin dasar yang dicabut |
| Endpoint JSON di grup staff (`GET/POST /sdm/staff/{id}/akses`, gerbang `sdm.staff`) | Modal mengambil/menyimpan JSON lewat `api.ts`; aktornya pengelola staff, sesuai tombol yang hanya tampil dengan izin itu |
| Tanpa proses baru di `modul.rs` | Perilaku adalah perluasan `akses_izin_pengguna` (sumber kebenaran izin) + permukaan `sdm_pegawai`; test ditambahkan pada dua berkas proses itu |

## Rencana

1. Migrasi + `modul.rs` + kernel (`beri`/`cabut`) → verifikasi: `cargo test --test kernel_izin --test batas_modul`.
2. `akses` actions (muat override di `izin_pengguna`, daftar izin, izin dasar, simpan override) + endpoint staff → verifikasi: test akses & pegawai.
3. Modal frontend + kamus → verifikasi: `types:check`, `check`, `build`.
4. Migrasi DB dev + uji HTTP sesi login bila memungkinkan.

## Yang dikerjakan

- Migrasi `2026_12_13_033205_create_user_permissions_table.rs`: `user_permissions` (user_id, permission_id, `diizinkan`) milik modul `akses` (ditambah ke `tabel` di `src/modul.rs`).
- `src/kernel/izin.rs`: `IzinPengguna::beri`/`cabut` untuk override per akun.
- `src/modules/akses/actions.rs`: `izin_pengguna` kini menerapkan override sesudah izin dasar posker (kueri tetap konstan: 3); fungsi baru `daftar_semua_izin`, `izin_dasar_pengguna`, `simpan_override_izin` (validasi nama izin, hitung selisih terhadap dasar, ganti baris override dalam satu transaksi). Diekspor lewat `mod.rs` akses.
- `src/modules/sdm_payroll/`: `pegawai::MasukanAkses` + handler JSON `GET /sdm/staff/{id}/akses` (akun, posker, peran, izin dasar, izin efektif, semua izin) dan `POST /sdm/staff/{id}/akses`, keduanya di grup `sdm.staff` yang ada.
- Frontend: tombol ikon `fa-user-gear` "Atur Akses" pada baris Staff (`components/Pegawai.tsx`); `ModalAksesStaff` memuat JSON, menampilkan akun/posker/peran, pencarian izin, dan centang berkelompok per domain (`view/create/update/delete` diurutkan dulu) dengan tombol Semua/Bersih per domain; simpan mengirim daftar izin efektif terpilih, sukses ditandai toast. Kamus id/en: `aturAkses`, `cariIzin`, `belumAdaAkunStaff`, `aksesDisimpan`, `izinTerpilih`, `bersih`.
- Test: kernel `sukses_izin_pengguna_override_beri_dan_cabut`; akses `sukses_akses_izin_pengguna_override` + `gagal_akses_izin_pengguna_override_izin_tak_dikenal` dan hitungan kueri test lama 2→3; HTTP `sukses_sdm_pegawai_akses` + `gagal_sdm_pegawai_akses_tidak_sah` (422 JSON untuk nama izin palsu, 403 untuk Kasir).

## Hasil verifikasi

- `cargo check` — lolos.
- `cargo clippy --all-targets -- -D warnings` — lolos.
- `cargo test --test kernel_izin` — 5 lolos.
- `cargo test --test akses izin_pengguna` — 14 lolos (setelah perbaikan pilihan izin test menjadi `sdm.view` yang ada di matriks), termasuk hitungan kueri baru = 3.
- `cargo test --test sdm_payroll akses` — 2 lolos (ekspektasi galat awal disesuaikan ke 422 JSON, pola respons framework untuk permintaan JSON).
- `cargo test --test batas_modul` — 13 lolos (tabel baru punya pemilik tunggal).
- `cargo fmt --check`: berkas sesi ini bersih setelah empat penyesuaian format manual; sisa diff format adalah milik sesi #019 (`pendaftaran/*`) dan `pengaturan/actions.rs` pra-ada, tidak disentuh.
- Frontend: `npm run types:check`, `check:fix`/`check`, `build` — lolos.
- Migrasi DB dev: `cargo run -- migrate` melaporkan tidak ada pending; `migrate:status` membuktikan `2026_12_13_033205_create_user_permissions_table` sudah `ran` di database dev. Server dev yang sedang berjalan (port 8000) masih binari lama — perlu restart untuk memakai endpoint baru.

## Lanjutan

- Uji manual pemilik: buka Staff → Atur Akses pada satu staff, ubah centang, simpan, lalu masuk sebagai akun itu dan cek menu/aksi.
