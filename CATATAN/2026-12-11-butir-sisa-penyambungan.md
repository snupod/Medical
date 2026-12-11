# Catatan #014 — Butir sisa penyambungan Fase 4 (audit bundle, prop master, kesehatans, rujukan PCare)

- **Dibuka**: 2026-12-11
- **Status**: `Selesai`
- **Tugas terkait**: sisa butir 1–4 hasil inventaris pasca-penutupan #011

## Yang dikerjakan
Dua agen paralel (D: `pelayanan/**` + `master/medis*` + migrasi `10016`; E: `bridging/**` +
`console/**`), kontrak lintas-agen dikunci di prompt; wiring pemilik setelah laporan.
Tanpa cargo; semua `Uji`; angka kueri = perkiraan.

1. **Audit bundle** (D): proses `pelayanan_audit` — CRUD paket/butir, catat hasil dengan skor
   persen dihitung server (`saring_jawaban_audit` + `skor_audit` di `domain.rs`, butir asing
   diabaikan, `tidak_aplikabel` keluar pembagi, pembulatan round), halaman
   `/keamanan/audit-bundle`, gate `audit_keselamatan.view`/`create` (sudah terdaftar). Tabel
   migrasi `10008` tidak diubah. Perilaku lama: setiap POST hasil membuat baris baru (bukan
   idempoten) — dipertahankan.
2. **Konsol kesehatan** (E): `kesehatan::periksa()` menulis satu baris per komponen
   (database/cache/antrean/jejak-bridging; status `terhubung`/`terputus`, `latency_ms`,
   `pesan`, `diperiksa_pada`) ke `bridging_kesehatans` — tabel mati kini punya penulisnya.
3. **Rujukan PCare** (D+E): pelayanan mendefinisikan event `RujukanPelayananDikirim
   {nomor_register, tujuan}`; stub `kait::kirim_rujukan_pcare` diganti dispatch (galat hanya
   `report`); pendengar bridging mengirim `POST {BPJS_VCLAIM_URL}/{BPJS_PCARE_SERVICE}/
   kunjungan/v1` — payload persis `add_rujukan` lama; env baru `BPJS_PCARE_SERVICE` (kosong →
   jejak "belum dikonfigurasi").
4. **Prop master diet/HTT/penggunaan obat** (D): migrasi `10016` (`jenis_diets`, `makanans`,
   `htt_pemeriksaans`, `htt_subpemeriksaans`, `penggunaan_obats` — semuanya terbukti dipakai
   frontend lama SOAP dokter/bidan), model + `daftar_*` di `master/medis.rs` (HTT 2 kueri
   bersarang tanpa N+1), prop dipasang di SOAP dokter+bidan. Halaman SO perawat sengaja tanpa
   prop (frontend lama menghilangkan HTT di sana). Halaman CRUD master untuk tabel ini belum
   diporting (milik modul `master`, menyusul); seeder datanya juga menyusul.

## Wiring pemilik
Proses `pelayanan_audit` di `modul.rs`; `pub use` model medis di `master/models/mod.rs`;
entri `PERUBAHAN` (`bridging_kesehatans.kode_http` integer; `htt_subpemeriksaans` FK);
baris `TUGAS.md` (7 sel + 1 baris proses).

## Hasil verifikasi
Tidak dieksekusi (aturan tanpa cargo). Konsistensi statis diperiksa grep: kontrak event
D→E bersambung dengan nama persis, mod test terdaftar, tabel terklaim, gate ada.

## Menunggu keputusan pemilik
- Selisih tanda tangan PCare: lama HMAC base64 + `X-Authorization: Basic` + `text/plain`;
  v2 memakai `kirim_json` hex gaya VClaim. Bila PCare sungguhan menolak → transport PCare
  tersendiri (keputusan saat eksekusi pertama).
- Sisa keputusan lama: PDF, ekspor Excel, R-16, Gerbang 2, commit git, eksekusi pertama
  (catatan #012).

## Lanjutan
- Eksekusi pertama; titik ragu agen D (gate halaman SOAP di helper test, `with_events`,
  `has_count` prop larik atas) dan E (pola `client::fake`, `create!` Option) dicek saat itu.
- Halaman CRUD master untuk diet/HTT/penggunaan obat + seeder datanya.
