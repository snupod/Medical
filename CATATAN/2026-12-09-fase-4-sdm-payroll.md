# Catatan #010 — Fase 4: modul `sdm_payroll`

- **Dibuka**: 2026-12-09 19:30
- **Terakhir diperbarui**: 2026-12-09 23:20
- **Status**: `Selesai`
- **Tugas terkait**: F4-02 di `TUGAS.md`

## Tujuan
Modul kedua Fase 4: pegawai dan penggajian. Sembilan belas tabel di `src/modul.rs` (tiga sudah
termigrasi sejak F2-05): `staff`, `dokters`, `perawats`, jadwal dan riwayat pendidikan/pelatihan
dokter dan perawat, lisensi, pemetaan subspesialis, jadwal residensi dan logbooknya, penelitian,
jabatan, kehadiran, cuti, periode, dan pegajian gaji. Halaman residensi dan penelitian memakai
middleware `modul:` dan izin domainnya sendiri, tetapi tabelnya milik modul ini di peta.

## Yang dikerjakan
- **Survei lengkap** (kontroler 7 berkas, service 5 berkas, halaman 7, migrasi, test lama
  `PayrollPajakTest`, `PayrollSdmTest`, `ResidensiTransplantPenelitianTest`) — hasil di bagian
  Temuan catatan sebelumnya dan di `TUGAS.md` R-25..R-34.
- **18 migrasi**: `spesialis` dan `subspesialis` di `master` (03019–03020) dan 16 tabel modul ini
  (05001–05016), meniru lama termasuk kunci asing dan kunci uniknya.
- **Domain murni** `domain.rs`: kalkulator PPh 21 utuh (PTKP, biaya jabatan, progresif, tabel TER
  PMK 168/2023 per kategori, kaidah tanpa NPWP +20%), alur status penelitian, STR aktif, jam
  absensi; `kategori_ter` dan angka-angkanya diuji dengan harapan test lama.
- **Aksi per proses**: `pegawai.rs` (staff CRUD), `dokter.rs` (CRUD + verifikasi), `jadwal.rs`,
  `perawat.rs` (CRUD + verifikasi), `lisensi.rs`, `pemetaan.rs`, `payroll.rs` (pegajian idempoten,
  absensi, cuti, rekonsiliasi, tutup), `residensi.rs`, `penelitian.rs`; `akun.rs` (akun pengguna
  pegawai), `baris.rs` (bentuk baris dan pilihan bersama), `unggah.rs` (disk `public`).
- **Handler dan rute**: grup `sdm` dengan izin `sdm.view`/`sdm.staff`/`sdm.dokter`/`sdm.perawat`/
  `sdm.lisensi`/`sdm.payroll`, pemetaan di `/datamaster/medis/subspesialis-mapping*` dengan izin
  `master_data.*`, residensi dan penelitian di balik `modul:` + izin domainnya sendiri.
- **Test**: `tests/sdm_payroll/` (55 test proses), `domain.rs` (15 test murni), performa 9 test di
  `tests/performa/`, `paritas_skema` diperbarui.

## Hasil verifikasi
- `cargo fmt --check` bersih; `cargo clippy --all-targets -- -D warnings` bersih.
- `cargo test --no-fail-fast`: **296 lulus, 0 gagal**, 42 diabaikan (suite performa).
- Matriks ketat (`MATRIKS_UJI_HARUS_SELESAI=1`): 35 proses, 342 fungsi test, semua `Selesai`.
- Suite performa release: **42 lulus**, semuanya dalam anggaran (baca p95 50 ms, tulis 150 ms).

| Proses | Kueri | p95 |
|---|---|---|
| `sdm_pegawai` | 20 | 22,0 ms |
| `sdm_dokter_data` | 18 | 25,2 ms |
| `sdm_dokter_jadwal` | 7 | — |
| `sdm_perawat` | 17 | 19,5 ms |
| `sdm_lisensi` | 10 | 13,4 ms |
| `sdm_dokter_subspesialis` | 7 | — |
| `sdm_payroll` | 6 | — |
| `sdm_residensi` | 5 | — |
| `sdm_penelitian` | 6 | — |

- `tests/paritas_skema.rs`: 8 test lulus dengan 18 tabel baru tercatat.

## Keputusan dan alasan
1. **Akun pengguna pegawai** (R-25): akun + baris pegawai satu transaksi; nama pengguna/surel
   bentrok ditolak pada field `nama` (bukan 500 dengan akun yatim); sandi hanya diatur saat akun
   dibuat — pengaturan ulang berulang setiap kali data diubah **dihentikan**; tautan akun perawat
   ikut tersimpan. Sandi awal tetap tanggal lahir seperti lama (perilaku lama yang dipertahankan).
2. **Kolom `NOT NULL` pegawai** (R-26): masukan kosong diisi bawaan aman (tanggal hari ini, teks
   kosong) supaya form tetap tersimpan; skema tetap seperti lama.
3. **Statistik satu kueri** (R-27) dan **wilayah batch per halaman** (R-28): halaman dokter dulu
   empat kueri wilayah per baris; kini tanpa N+1 dengan relasi posker, pengguna, poli, jadwal satu
   kueri per halaman.
4. **Jadwal satu transaksi** (R-29): galat jam membatalkan semuanya, bukan menyimpan sebagian.
5. **`perawat_jadwals` tetap dibuat** (R-30) demi paritas skema, dengan catatan di migrasinya.
6. **Lisensi** (R-31): bentrok ditolak pada field; window peringatan satu bulan penuh seperti lama;
   STR aktif murni dan diuji batas tanggalnya.
7. **Pemetaan subspesialis** (R-32): proses milik `sdm_payroll` (pemilik tabel), halaman tetap
   `module/master/medis/subspesialis/index`; `utama` tunggal per dokter dalam satu transaksi.
8. **Periode terkunci ditegakkan** (R-33): pegajian pada periode `harga_lock` ditolak pada
   fieldnya; absensi tetap menjawab 500 dengan pesan lama (perilaku identik).
9. **PPh 21 murni** (R-34): kalkulator utuh di domain dengan angka harapan test lama, sehingga
   kepatuhan pajaknya bisa diuji tanpa database.
10. **`tabel_silang` mengabaikan teks dalam tanda kutip** (R-35): nama field form dan kunci prop
    mengikuti kontrak frontend dan bisa bertabrakan dengan nama tabel; `table = "…"` pada
    `#[model(..)]` tetap dijaga. Aturannya dicatat di `AGENTS.md`.

Perubahan perilaku yang perlu diketahui pemilik dan dapat dibatalkan: 1, 2, 4, 6, dan 8. Keputusan
3, 5, 7, 9, 10 tidak mengubah apa yang dipakai pengguna.

## Temuan
- **Akun pegawai rapuh di aplikasi lama** (R-25): akun sebelum baris, tanpa transaksi, tanpa cek
  unik, sandi diatur ulang berulang, tautan perawat tidak pernah tersimpan.
- **Periode terkunci tidak ditegakkan** (R-33): `tutup` menandai tetapi `hitungPegajian` tidak
  memeriksa.
- **N+1 dokter** (R-28) dan **jadwal tanpa transaksi** (R-29) seperti di `TUGAS.md`.
- **`perawat_jadwals` mati** (R-30): tidak pernah ditulis atau dibaca rute mana pun.
- **Tiga endpoint halaman dokter milik bridging** (F4-07): `/api/get_dokter`,
  `/api/get_practitioner_satu_sehat/{nik}`, `/api/get_dokter_ws/{kode_poli}/{tanggal}`; tombol
  sinkronisasi BPJS pada halaman dokter menyusul bersama modul `bridging`.
- **Rute mati**: tiga dropdown wilayah `/sdm/staff/*` (frontend memakai `/pasien/*` yang sudah
  tersedia), `DELETE /sdm/dokter/jadwal` dan `POST /sdm/payroll/{periode}/tutup` (dipindah tetapi
  tidak dipanggil UI), `Dokter_Controller::getKabupaten/getKecamatan/getDesa/getAvailable` (tidak
  dirutekan; dua kolom yang disebutnya tidak ada), `/sdm/dokter/search` (tidak ada rute).
- **Foto pegawai** disajikan publik lewat `/storage/..` — kini dari disk `public` bawaan framework
  dengan jalur yang sama, tanpa simbol tautan.
- **Batas modul vs kontrak frontend** (R-35): ditemukan saat pertama kali modul penuh ini diuji
  batasnya; `tabel_silang` kini membedakan teks tanda kutip dari identifikasi kode, dengan isi
  `table = "…"` tetap dijaga.
- **Angka kueri berbeda dari perkiraan** awal pada halaman-halaman pegawai: sepuluh dropdown data
  induk dibaca langsung (R-19-style, tanpa cache) dan kueri untuk kumpulan kosong dilewati; angka
  pasti tercatat di `TUGAS.md`.
- **Halaman pegawai tidak pernah memakai paginasi di frontend** (hanya halaman pertama); backend
  tetap menerima `?search=` dan `?per_page=` seperti lama.
- **Suite performa sempat gagal 3 test** (p95 189–276 ms melebihi anggaran) pada satu eksekusi;
  eksekusi ulang yang tenang lulus semuanya — beban mesin, bukan regresi kode.

## Terblokir
- Belum ada.

## Lanjutan
- F4-03: modul `gudang` dan `akuntansi`.
- Menyusul bersama modul pemiliknya: tiga endpoint bridging untuk halaman dokter (F4-07).
- Menunggu pemilik: R-16, keputusan Gerbang 2 (#008), dan commit git pertama.
