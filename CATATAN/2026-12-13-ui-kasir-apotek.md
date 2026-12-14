# Catatan #024 — UI kasir dan apotek (menu + semua halaman)

- **Dibuka**: 2026-12-13
- **Status**: `Berjalan` (kode menyusul; uji peramban pemilik pending)
- **Tugas terkait**: F5-07 di `TUGAS.md` (baru)
- **Konteks**: lanjutan UI baru (#018–#023). Pemilik meminta menu dan tampilan untuk kasir dan apotek. Backend `kasir` (8 proses) dan `apotek` (7 proses) sudah `Selesai`; rute halamannya terdaftar tetapi komponen Inertia-nya belum ada.

## Tujuan

1. Menu sidebar grup Kasir (Transaksi, Tagihan, Billing, Dana, Tutup Kas) dan grup Apotek (Apotek, Resep, Stok Apotek, Stok Terbuka BHP, Copy Resep, Depo) dengan izin rutenya masing-masing, ikut pencarian Ctrl+K.
2. Halaman kasir: daftar transaksi + saring, pembayaran satu faktur (rincian, tindakan tambahan, 3 kanal bayar), tutup kas, tagihan (buat/rincian/diskon/kunci), billing gabungan, dana (piutang, deposit, VA).
3. Halaman apotek: faktur/counter, resep (daftar, buat, detail+gerbang+batal), stok apotek, stok terbuka BHP, copy resep viewer, depo farmasi.
4. Kamus dwibahasa untuk label baru; tanpa dependensi baru; tanpa perubahan backend kecuali bila prop terbukti kurang.

## Keputusan dan alasan

| Keputusan | Alasan |
|---|---|
| Semua halaman ditulis mengikuti bentuk prop handler yang ada | Backend sudah `Selesai` dan teruji; UI hanya menerjemahkan prop + rute yang ada |
| Pembayaran kasir dan stok terbuka memakai `fetch` JSON (`api.ts`) | Endpointnya menjawab JSON (`/kasir/add`, `/kasir/previewData`, stok terbuka), bukan redirect Inertia |
| Form identitas faktur pembayaran diisi dari prop `pasien` backend (faktur kasir → faktur apotek → kunjungan `no_rawat` → master pasien), tetap bisa dikoreksi kasir | Sumber identitas faktur selalu ada di salah satu tabel itu; mengarang isian manual hanya memindahkan kesalahan ke kasir |
| Resep baru dan diskon dokter memakai pemilih dari prop backend (`pasiens`, `pendaftarans`, `dokters`) | Prop itu yang kurang dari handler lama; ditambah aditif di handlernya, bukan input ID angka di UI |
| Item resep/faktur dikelola sebagai baris dinamis di klien | Masukan backend memang larik item / JSON baris faktur |

## Yang dikerjakan

- Menu: grup Kasir (Transaksi `/kasir` `kasir.view`, Tagihan `/pembayaran/tagihan` `tagihan.view`, Billing `/billing` `billing.view`, Dana `/dana` `kasir.view`, Tutup Kas `/kasir/tutup` `kasir.tutup`) dan grup Apotek (Apotek `/apotek`, Resep `/apotek/resep` `apotek.view`, Stok Apotek `/apotek/stok-apotek`, Stok Terbuka BHP `/apotek/stok-bhp`, Copy Resep `/apotek/copy-resep-viewer`, Depo `/depo` `depo.view`) di `AppLayout`, ikut pencarian Ctrl+K; rute tanpa `can(..)` di backend diberi izin menu kosong seperti Dasbor.
- Halaman kasir: daftar transaksi berpaginasi + saring RM/tanggal; pembayaran (rincian tersimpan, identitas terisi dari prop `pasien`, tambah tindakan dari prop master `tindakanTambahan`, potongan/admin/materai, 3 kanal bayar, kembalian/kurang dihitung di klien untuk tampilan — server tetap menghitung ulang dan menolak yang kurang); tutup kas (rekap hari, form tutup, buka kembali, riwayat selisih); tagihan (buat dari kunjungan final, rincian per kategori, diskon per jenis dengan pemilih dokter untuk diskon dokter, kunci); billing gabungan (gabung per periode + ruang dari prop, kunci); dana (piutang + angsuran/batal, deposit setor/tarik + bayar tagihan per tagihan terkunci, VA terbit/terbayar/kadaluwarsa/batal).
- Halaman apotek: faktur counter (baris obat dinamis, ambil kode `RSP`/`BBS` dari API yang ada, submit ke `/apotek/add`), resep (daftar + saring status, buat draf dengan pemilih kunjungan/pasien/dokter dan item dinamis, detail dengan temuan gerbang — centang lewati hanya untuk temuan `bypassable` bila berizin, alasan bypass, batal beralasan, audit bypass), stok apotek (batch + stok klinik gudang, tambah batch), stok terbuka BHP (buka/ubah/isi ulang/hapus JSON), copy resep viewer (muat by `no_rawat`, simpan tanda tangan penerima), depo (daftar + stok per depo, tambah depo/stok, distribusi).
- Backend (aditif, hanya prop halaman): `kasir::pembayaran` kini mengirim prop `pasien` (identitas dari faktur kasir/faktur apotek/kunjungan/master pasien) dan `no_rawat` juga dari rincian; `kasir::halaman_tagihan` mengirim prop `dokters`; `apotek::resep_buat` mengirim prop `pasiens` dan `pendaftarans` sungguhan (50 kunjungan terbaru) menggantikan `[]` titik kait.
- Bersama: `components/Keuangan.tsx` (format rupiah, pembaca angka Decimal, kartu, lencana, panel), `kirimJsonMetode` di `api.ts` untuk PUT/DELETE JSON, kunci kamus dwibahasa baru. Tanpa dependensi baru.

## Hasil verifikasi

- `npm run types:check` — lolos.
- `npm run check:fix` lalu `npm run check` — lolos.
- `npm run build` — lolos; ke-14 komponen halaman baru terkonfirmasi ada di `public/build/manifest.json`.
- HTTP live tanpa login (server dev pemilik di `127.0.0.1:8000`): ke-14 rute halaman baru menjawab 302 ke `/login`. Uji terautentikasi/peramban belum dilakukan sesi ini.
- Perbaikan catatan sesi pertama (prop `pasien`/`pasiens`/`pendaftarans`/`dokters`): `cargo check` lolos (satu warning `unused_mut` dari edit sendiri diperbaiki); `rustfmt` pada dua berkas handler yang diubah bersih (sisa diff `cargo fmt --check` pada `pendaftaran/handlers.rs` milik sesi #023, tidak disentuh); `cargo clippy --all-targets -- -D warnings` exit 0; `cargo test --test kasir --test apotek` hijau (kasir 33 passed, exit 0); `cargo test --test batas_modul` 13 passed (pelanggaran awal: kata `dokters` sebagai nama variabel terbaca sebagai nama tabel modul SDM — diganti `daftar_dokter`); frontend `types:check`/`check`/`build` lolos ulang; smoke HTTP 302 untuk tiga halaman yang berubah prop. Server dev pemilik perlu restart agar prop baru terlayani; uji terautentikasi/peramban tetap pending.

## Lanjutan

- Uji manual pemilik: bayar faktur, tutup kas, tagihan→VA/deposit, faktur apotek→kasir, resep→verifikasi gerbang, stok terbuka, depo.
