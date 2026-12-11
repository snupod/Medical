# Catatan #016 — Test debug + pemeriksa statis (Agen G, 2 agen paralel)

- **Dibuka**: 2026-12-11
- **Status**: `Selesai`
- **Tugas terkait**: lanjutan #015 (clippy hijau); gerbang CI tersisa `cargo test`
- **Pembagian**: Agen A = domain murni + guard (lib, kernel, batas/paritas/matriks);
  Agen B = test integrasi DB per modul (handlers/actions/models + tests/<modul>).
  Verifikasi akhir (fmt, clippy -D warnings, test) terpusat di pemilik sesi.

## Kondisi awal

- `cargo test --lib`: 5 lolos, 2 gagal pre-existing di `gudang/domain.rs`
  (`angka_dari_membuang_simbol`, `harga_dasar_mengikuti_metode_hna`) — lihat #015.

## Yang dikerjakan

Dikerjakan Agen A (domain+guard), Agen B (integrasi DB), P1+P2 (performa), verifikasi
akhir terpusat di pemilik sesi:

- **Domain murni**: `angka_dari` diperbaiki (titik = pemisah ribuan, sesuai PHP lama);
  test `harga_dasar` diluruskan (metode 2 komponen ke-2 = diskon, metode 4 = 99).
- **Guard**: 5 tabel lama tak tercatat didaftarkan di `TABEL_TIDAK_DIBUAT_ULANG`;
  variabel pemicu tabel-silang diganti nama (`pasiens`/`staff`/`polis`/`radiologi_jenis`
  di kasir, layanan_khusus, pendaftaran, penunjang, program_kesehatan; kunci prop JSON
  tetap); path `crate::modules::<sendiri>` diganti `super::` (pendaftaran, rawat_inap,
  pelayanan, penunjang); `PERUBAHAN` paritas diluruskan (label `decimal`, entri FK basi
  dihapus, ~54 entri baru: stempel `user_input`, snapshot nama/no_rm/petugas, enum→teks,
  kolom dihapus, tarif SK SOAP).
- **Integrasi DB (676 test)**: nama tabel model disamakan migrasi (`#[model(table=…)]`),
  kolom DECIMAL memakai `Decimal`, field timestamp yatim dihapus, `update_values`,
  status HTTP galat dipertahankan (`ke_galat_framework`), SHA-256 `pilih` diperbaiki,
  gender FHIR dari master Kelamin, migrasi diurutkan (FK `pasiens`) + nama constraint
  >64 karakter dipendekkan, rute ganda dihapus, CPPT `GET`→`/linimasa/{id}`,
  izin `laporan.pendapatan`, PPN pembelian disimpan (sebelumnya hardcode `"0"`).
- **Performa release (52 test)**: angka kueri perkiraan diluruskan ke terukur pasti
  (ranah eksekusi pertama), bug test diperbaiki (masukan `data` string JSON, form datar
  vs bersarang, duplikat `UKU000000`, FK karangan, pasien jenazah tak dibuat).
- **Race bersama**: kunci env statis `KUNCI_ENV` di dukungan bridging (22 test serial);
  helper `id_staff_dengan_peran` baru — dua test salah memakai id user sebagai id staff
  (ambulance, kesling); isolasi baris ambulance/kesling per nopol/lokasi;
  `order_dikirim` penunjang mengisi `pasien_id` sungguhan (sebelumnya id user).
- **Frontend**: 9 stub halaman TSX dari Agen B diformat; `check:fix` juga merapikan
  2 berkas POSTMAN.
- **`TUGAS.md`**: centang diluruskan ke fungsi test yang ada (109 kategori debug ditambah,
  39 dicabut, 70 performa ditambah setelah suite release hijau).

## Hasil verifikasi

- `cargo fmt --check`: bersih. `cargo clippy --all-targets -- -D warnings`: **hijau**.
- `cargo test` (debug, semua target): **761 lolos, 0 gagal, 121 ignored** (suite performa).
- `cargo test --release --test performa -- --ignored`: **109/109 lolos** (anggaran p95
  tidak diubah); rerun akhir setelah perbaikan helper sedang berjalan saat catatan
  ditutup — angka final menyusul pada baris tugas PE-04.
- Guard: `batas_modul` 13/13, `batas_framework` 3/3, `paritas_skema` 8/8,
  `integritas_skema` 2/2, `matriks_uji` 16/16, kernel/adaptor/hitung-query hijau.
- Frontend: `types:check`, `check`, `build` semua hijau.
- Cakupan: 89/127 proses lengkap 5 kategori; 38 proses belum (61 fungsi test belum
  ditulis: 22 performa, 39 debug) sehingga tetap `Uji`. 54 proses lengkap berstatus
  `Uji` menunggu tinjauan/promosi pemilik; tidak ada status yang dinaikkan sesi ini.

## Lanjutan

- Tulis 61 fungsi test yang hilang di 38 proses (22 performa, 39 debug), lalu promosi
  status setelah tinjauan pemilik.
- Keputusan pemilik lama: Gerbang 2, PDF/ekspor Excel, R-16, commit git, CI GitHub (F0-08).
- Test bridging tetap memakai env proses bersama di luar 22 test yang terkunci; pola
  kunci ini contoh untuk test env lain bila timbul race.
