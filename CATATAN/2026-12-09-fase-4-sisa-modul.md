# Catatan #011 — Fase 4: modul tersisa (F4-03 sampai F4-07)

- **Dibuka**: 2026-12-09 23:15
- **Terakhir diperbarui**: 2026-12-11
- **Status**: `Selesai`
- **Tugas terkait**: F4-03 sampai F4-07 di `TUGAS.md`

## Tujuan
Menyelesaikan sisa Fase 4: modul `gudang` + `akuntansi` (F4-03), `pendaftaran` + `rawat_inap`
(F4-04), `pelayanan` + `penunjang` (F4-05), `apotek` + `layanan_khusus` + `program_kesehatan`
(F4-06), dan `kasir` + `bridging` + `laporan` (F4-07).

## Aturan kerja dari pemilik (2026-12-09)
**Test tidak dijalankan** — kode dan test ditulis lengkap lalu diserahkan tanpa eksekusi; eksekusi
pertama dilakukan pemilik di belakangan. Konsekuensinya:
- Status tiap proses dan tiap tugas: `Uji` (kode ada; eksekusi belum terbukti), bukan `Selesai`.
- Angka kueri pada test performa berupa perkiraan struktur kueri dan **wajib diverifikasi** saat
  eksekusi pertama; selisihnya diluruskan pada saat itu.
- `cargo fmt`, `clippy`, dan `cargo test` tidak dijalankan; kebersihan sintaks dijaga dengan
  kehati-hatian penulisan, bukan dengan build.
- Dampak ke pemeriksa statis: `batas_modul`, `paritas_skema`, dan `matriks_uji` juga menunggu
  eksekusi pertama, jadi pelanggaran yang biasanya ditangkap build bisa lolos sampai saat itu.

## Cakupan volume
- Aplikasi lama punya 284 `Schema::create` dalam 200 berkas migrasi; modul-modul tersisa
  mewakili ~250 tabel (56 migrasi sudah ada di v2 dari F0-F4-02).
- Skop tiap modul dibatasi pada rute yang benar-benar dipanggil frontend; tabel mati tidak
  dibuat migrasinya kecuali paritas skema menuntut (dengan catatan).

## Survei
Lima survei paralel selesai: gudang+akuntansi, pendaftaran+rawat_inap, pelayanan+penunjang,
apotek+layanan_khusus+program_kesehatan, kasir+bridging+laporan. Hasilnya menjadi dasar
rancangan proses tiap modul.

## Yang dikerjakan
F4-03..F4-07 dikerjakan paralel oleh enam agen per cakupan (gudang; pendaftaran+rawat_inap;
pelayanan inti; penunjang; apotek+layanan_khusus+program_kesehatan; kasir+bridging+laporan),
lengkap dengan migrasi, model, aksi, handler+rute, dan test lima kategori — **semuanya tanpa
eksekusi** sesuai aturan pemilik. Wiring bersama (modules/mod.rs, routes/web.rs, proses di
modul.rs, baris TUGAS.md) dipasang setelah tiap laporan masuk.

- **Migrasi baru**: blok `2026_12_09_06001`–`17003` (akuntansi 3, gudang 29, pendaftaran 9,
  rawat_inap 8, pelayanan 21, penunjang 13, apotek 14, layanan_khusus 11, program_kesehatan 11,
  kasir 12, bridging 10, laporan 3).
- **Proses terdaftar** (semua `Uji`): akuntansi 1, gudang 12, pendaftaran 6, rawat_inap 5,
  pelayanan 8, penunjang 9, apotek 7, layanan_khusus 10, program_kesehatan 7, kasir 8, bridging
  7, laporan 3.
- **Tabel mati tidak dibuat** (dicatat di TUGAS.md): `gudang_keluars`+`gudang_keluar_items`,
  `kipis`, `lis_vendors`+`lis_hasil_masuk_log`, `rujukans`/`pelayanan_rujukans`/`odontograms`/
  `odontogram_details`/`pelayanan_permintaans_files` (semua sudah didrop atau tak dipakai rute).
- **Domain tertunda** (tabel masih kosong migrasinya): `surats`, `pelayanan_rekonsiliasi_obats`,
  `pelayanan_penilaians`, `cppts`, kelahiran/persalinan/obstetri/operasi, triase, audit bundle
  (di luar cakupan proses inti; menyusul).
- **Perbaikan pemeriksaan silang**: model `Coa` akuntansi diberi `#[model(table = "akun_coas")]`
  (temuan agen F4-04); entri `PERUBAHAN` `tests/paritas_skema.rs` untuk kasir/bridging
  dilengkapi (kasirs/kasir_details/billing_gabungans/kasir_tutups/bridging_logs/
  kemkes_laporan_antreans).
- **Tidak ada izin baru** — seluruh Gate ability sudah terdaftar di `peran_izin` sebelumnya.

## Penyambungan titik integrasi (2026-12-10 s.d. 2026-12-11)

Titik integrasi di atas dikerjakan tiga agen paralel dengan pemilikan berkas terpisah
(migrasi: A `2026_12_10_10xxx`, C `12xxx`; agen dilarang menyentuh berkas wiring bersama),
lalu disambung pemilik sesuai kontrak nama yang dikunci sejak awal. Tanpa cargo sama sekali;
seluruh proses baru `Uji`; angka kueri performa = perkiraan.

- **Agen A (pelayanan sisa)**: migrasi `10001`–`10015`; `master/medis.rs` (ICD-10, ICD-9,
  GCS empat tabel, alergi, sarana, radiologi jenis+pemeriksaan); event
  `AntrianPelayananDiperbarui`; 4 pendengar event pendaftaran; penyedia
  `PenyediaStatusKunjungan` + `PerekamRekonsiliasi`; `GerbangKunjungan` di `apotek/gerbang.rs`;
  aksi surat/rekonsiliasi/penilaian Morse/cppt/triase/bedah/obstetri;
  `tandai_rincian_terbayar`; `rl4_operasi`/`rl4_kelahiran`. 7 proses baru, semua lima kategori
  test ditulis. **Audit bundle ditunda** (migrasi sudah ada; aksi+handler+test menyusul).
- **Agen B (bridging + konsol)**: pendengar PCare atas event antrian (endpoint
  `POST /antrean/panggil`, JSON bertanda tangan; pemetaan hadir→1, dilayani→2,
  selesai_dokter/bidan→3); proses `bridging_kunjungan` (panel SEP + Satu Sehat + sinkron,
  hanya rute yang benar-benar dipanggil frontend lama); RL 4a/4b memanggil penyedia
  `pelayanan`; konsol `pemantauan:kesehatan` (`src/console/`). Tanpa migrasi baru.
- **Agen C (kasir/apotek/penunjang)**: kait pasca-pembayaran kasir →
  `apotek::status_kasir::tandai_terbayar` + `pelayanan::tandai_rincian_terbayar`; sumber
  batch stok apotek dari gudang (`batch_gudang`, `expired` dari batch — bukan form; satu
  database, lewat API publik `gudang`, bukan HTTP ber-kunci); prop `tindakanTambahan`
  (kasir ← `master::tindakan_tambahan`) dan `group_lab` (penunjang ←
  `master::daftar_group_lab`); 3 tabel master baru (migrasi `12001`–`12003`).
- **Wiring pemilik**: API publik `gudang` stok klinik (`stok_klinik.rs`); fungsi
  `apotek::stok::tambah_batch`; sambungan stub `stok_klinik()`; `pub mod` di
  `master`, `master/models`, `apotek`; proses baru di `modul.rs` (7 pelayanan +
  `bridging_kunjungan`); entri `PERUBAHAN` paritas skema; baris `TUGAS.md`.

## Titik integrasi yang belum dipertemukan (wajib dicek saat eksekusi pertama)
1. Event `PendaftaranTercatat/Hadir/Dibatalkan/Dipanggil` (modul pendaftaran) belum punya
   pendengar; modul pelayanan memakai kait `kait.rs` alih-alih mendengarkan event. Salah satu
   sisi perlu disesuaikan agar tahapan kunjungan maju.
2. Kontrak di modul pemakai (`pendaftaran::kontrak`, `rawat_inap::kontrak`) menunggu penyedia
   dari `pelayanan`/`apotek`; tanpa penyedia, perilaku bawaan aman dipakai.
3. Kasir belum mengubah `apoteks.status_kasir` dan status rincian SOAP setelah dibayar —
   menunggu API/event modul pemiliknya (titik kait tertulis).
4. Prop halaman yang menunggu modul lain: `group_lab` (penunjang ← master), `tindakanTambahan`
   (kasir ← master), master ICD/tindakan/alergi/GCS pada SOAP (pelayanan ← master), antrean
   pasien apotek ← pelayanan, sumber batch stok apotek ← gudang.

## Terblokir
- Eksekusi pertama (test, fmt, clippy, matriks ketat, performa) menunggu pemilik — catatan #012.
- Cetak PDF (faktur kasir, antrian online, permintaan, faktur pembelian, resep) membutuhkan
  keputusan kemampuan PDF di framework Rust; rute cetak menjawab "belum tersedia".
- Ekspor Excel laporan tertunda (pola `load=0|1`).
- R-16, keputusan Gerbang 2 (#008), commit git pertama tetap menunggu pemilik.
- Audit bundle pelayanan (aksi+handler+test; migrasi `10008` sudah ada) — lanjutan.
- Pengembalian stok saat batal-final kunjungan menunggu keputusan kontrak tambahan
  (`kembalikan` pada `GerbangKunjungan` atau panggilan langsung apotek dari pendaftaran).
- Data seeder tabel master baru (ICD, GCS, alergi, sarana, radiologi, kategori tindakan,
  tindakan, group lab) menyusul modul `master`.

## Lanjutan
- Eksekusi pertama oleh pemilik; selisih angka kueri performa diluruskan saat itu.
- Titik ragu yang layak dicek saat eksekusi: dua `#[singleton]` dalam satu berkas
  `penyedia.rs` (bila makro menuntut satu per modul, pecah dua berkas);
  `assert_json` subset vs exact-match pada test penilaian; URL WS BPJS satu env
  `BPJS_VCLAIM_URL` untuk semua layanan; exit-code gagal untuk command konsol bila
  framework menyediakan.
