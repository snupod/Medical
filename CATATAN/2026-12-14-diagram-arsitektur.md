# Catatan #028 — Diagram arsitektur medisarva-v2

- **Dibuka**: 2026-12-14
- **Status**: `Selesai` (dokumen; tanpa perubahan kode)
- **Tugas terkait**: tidak ada entri `TUGAS.md` baru — di luar daftar proses

## Tujuan

Pemilik mencoba GitDiagram (pembangkit diagram LLM dari URL GitHub) untuk
memvisualkan medisarva-v2, hasilnya tidak menyeluruh.

## Yang dikerjakan

- Selidiki sebabnya: GitDiagram meringkas repo dengan LLM; proyek ini
  919 berkas tracked, 268 `.rs` (±51 ribu baris di `src/`), 221 migrasi,
  128 proses — melewati ringkasannya; invariant kunci (lapisan
  domain/kernel/adaptor, urutan dependensi `DAFTAR`, kepemilikan tabel,
  event/kontrak aliran balik) bukan struktur folder generik.
- Tulis `DIAGRAM.md` di akar proyek: 5 diagram Mermaid (konteks sistem,
  peta dependensi 17 modul, lapisan internal modul, alur klinis
  end-to-end, rute/frontend) + tabel inventaris modul. Semua angka
  diambil dari `src/modul.rs` dan `TUGAS.md`, bukan tebakan.

## Hasil verifikasi

- Skala terukur lewat shell: 919 tracked, 268 `.rs`, ±51.287 baris `src/`,
  168 berkas TS/TSX, 221 migrasi, 17 direktori modul.
- Struktur lapisan diverifikasi dari `src/modules/akses/mod.rs`,
  `src/modules/pelayanan/` (domain.rs, events.rs, handlers.rs, models/),
  `src/kernel/kontrak/` (modul, posker, kunci), `src/routes/web.rs`.

## Keputusan

- Diagram disimpan sebagai Markdown+Mermaid di repo (render di GitHub),
  bukan HTML terpisah — nol dependensi baru, selalu bisa diaudit.

## Lanjutan

- Bila peta modul berubah besar, perbarui `DIAGRAM.md` dari `modul.rs`.
- `TUGAS.md` tidak diubah sesi ini.
