# Catatan #015 — Clippy nol semua target (pemulihan gerbang CI)

- **Dibuka**: 2026-12-11
- **Status**: `Selesai`
- **Tugas terkait**: gerbang CI `.github/workflows/ci.yml` (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`); melanjutkan pekerjaan Agen F (41 pelanggaran tersisa versi F) sebagai sesi pengganti

## Kondisi awal (clippy 2026-12-11 sesi ini)

- Lib: 34 fungsi `too_many_lines` (>50) + 2 warning di `pendaftaran/monitor.rs`
  (`needless_return`/`Ok` di :243, referensi mubazir di :692).
- Tests `--all-targets`: 23 fungsi `too_many_lines` + warning mekanis lain
  (unused import/variable di `tests/performa/*`, `format!` borrowing, clone slice,
  tipe kompleks, `MutexGuard` lintas await).
- `cargo fmt --check` tidak bersih (`monitor.rs`).

## Keputusan

- Ruang lingkup atas persetujuan pemilik sesi ini: **semua target nol warning**,
  bukan hanya lib.
- Lib (`src/`): refactor sungguhan — ekstrak helper ≤50 baris, perilaku tidak berubah.
  Tanpa `#[allow(clippy::too_many_lines)]` baru di `src/`, tanpa menaikkan ambang.
- Tests: fungsi panjang diberi `#[allow(clippy::too_many_lines)]` mengikuti pola
  yang sudah dipakai luas di `tests/` (50+ lokasi); warning mekanis diperbaiki nyata
  (bukan allow), kecuali bila terbukti mustahil tanpa mengubah perilaku — dicatat di sini.
- Cadangan sebelum edit massal: zip `src,tests,Cargo.toml,clippy.toml,rustfmt.toml`
  di `%TEMP%\opencode\medisarva-backup-20261211-1155.zip`.

## Yang dikerjakan

Dikerjakan paralel per kelompok berkas (7 agen), verifikasi terpusat di pemilik sesi:

- **`src/` 34 fungsi `too_many_lines` direfaktor sungguhan** (ekstraksi helper privat
  seberkas, perilaku & urutan query identik): routes 7 berkas handlers dipecah per
  kelompok sub-resource (blok rute verbatim; fungsi `routes` utama kini 6–13 baris);
  gudang (`api_gudang` ×2, `gudang_stok`, `pembelian` ×3, `permintaan` ×2);
  kasir (`bayar` ×2, `dana`, `tagihan`), laporan `kirim`, bridging `satusehat::kirim`;
  pelayanan (`audit`, `rujukan`, `soap`, `soap_dokter`); pendaftaran (`actions` ×2,
  `online` ×2); penunjang (`gizi`, `lab::detail`, `parameter`, `radiologi` ×2).
- 2 warning `monitor.rs` (:243 `Ok`/`?` mubazir, :692 referensi mubazir) diperbaiki bedah.
- **`tests/` 23 fungsi** diberi `#[allow(clippy::too_many_lines)]` mengikuti pola mapan
  (50+ lokasi lama); warning mekanis diperbaiki nyata: 2 unused import dibuang,
  `_app` ×11, akumulator `n` mati ×3 dihapus, `slice::from_ref` ×3, `format!` inline ×6,
  operasi tak berefek ×1, alias tipe kompleks (`TitikTerekam`), dan
  `duplicate_mod` ×4 diperbaiki sungguhan (satu `pub(crate) mod dukungan` kanonik per
  berkas dukungan; `kasir_apotek_sisa`/`bridging_sisa` beralih ke `use crate::…`).
- 3 warning baru akibat ekstraksi diperbaiki di titik lahirnya (`needless_question_mark`
  di `soap_dokter`, `redundant_closure` ×2 di `radiologi`); `await_holding_lock` di
  `rekonsiliasi.rs` ditutup dengan blok lingkup (guard lepas sebelum await pertama,
  semantik kunci selama assert tetap).
- Berkas berubah vs cadangan pra-edit: 27 di `src/` + 32 di `tests/` (hash dibandingkan).

## Hasil verifikasi

- `cargo fmt` + `cargo fmt --check`: **bersih (exit 0)**.
- `cargo clippy --all-targets -- -D warnings`: **hijau (exit 0)** — gerbang CI tercapai.
- `cargo test --lib`: 5 lolos, **2 gagal pre-existing**
  (`gudang::domain::uji::angka_dari_membuang_simbol`,
  `harga_dasar_mengikuti_metode_hna`). Terbukti bukan akibat sesi ini:
  `src/modules/gudang/domain.rs` identik byte-per-byte dengan cadangan pra-edit
  dan tidak disentuh refactor mana pun. Domain gudang Fase 4 memang ditulis tanpa
  eksekusi (#011) — perbaikan masuk tahap test berikutnya.
- Tidak ada `#[allow(clippy::too_many_lines)]` baru di `src/` (grep: nihil);
  ambang `clippy.toml` tetap 50. Semua target test terkompilasi (clippy --all-targets).
- Suite test lengkap (`cargo test`) tidak dijalankan di sesi ini: itu tahap
  berikutnya (test debug + pemeriksa statis), sesuai rencana F→G pemilik.

## Lanjutan

- Tahap berikutnya (Agen G versi rencana F): test debug + pemeriksa statis lain.
