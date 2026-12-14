# Catatan #022 — UI alur pelayanan dan penunjang (semua halaman)

- **Dibuka**: 2026-12-13
- **Status**: `Berjalan` (kode + build selesai; uji peramban pemilik pending)
- **Tugas terkait**: F5-05 di `TUGAS.md` (baru)
- **Konteks**: lanjutan UI baru (#018–#021). Pemilik meminta lanjut ke halaman alur pelayanan, alur pelayanan penunjang, dan alur pelayanan pendukung — dipilih scope semua pelayanan sekaligus. Backend `pelayanan` dan `penunjang` sudah `Selesai`; halaman Inertia-nya belum ada (file penunjang existing masih stub kosong).

## Tujuan

1. Halaman pelayanan: dasbor kunjungan, SO perawat (daftar + pemeriksaan), SOAP dokter (daftar + pemeriksaan + konfirmasi berkas), SOAP bidan (daftar + pemeriksaan), permintaan penunjang, rujukan, visite, surat medis, audit bundle.
2. Halaman penunjang: laboratorium (daftar, order baru, detail+hasil, parameter, master parameter+rentang), radiologi (daftar, order baru, detail+baca), gizi (pesanan makan), prog gizi (penimbangan balita + acuan).
3. Menu sidebar grup Pelayanan diperluas dan grup Penunjang baru, kamus dwibahasa, tanpa dependensi baru.

## Keputusan dan alasan

| Keputusan | Alasan |
|---|---|
| Form SOAP memakai kirim data objek Inertia (array sejajar tindakan/diet/ICD + `resep_data` JSON) | Bentuk `soap::Masukan` memang larik sejajar; UI lama mengirim bentuk yang sama |
| Resep dibuat minimal (nama obat + jumlah + instruksi/signa teks) | Pemilih obat apotek lama bergantung stok realtime; backend menerima `resep_data` JSON apa adanya |
| Odontogram tidak dibuat UI-nya sesi ini | Backend menerima `tooth_elements` opsional; gigi lama tetap tampil sebagai data tersimpan lewat prop bila ada |
| Triase, CPPT, penilaian, operasi, obstetri belum dipanelkan | Di backend v2 kelimanya API-only (tanpa rute halaman) dan berporos `pendaftaran_id` yang tidak tersedia pada prop halaman pemeriksaan; butuh keputusan rute halaman/panel sesi berikut |
| Prop `tindakan` master ditambah field `kode` | `daftar_tindakan` belum menyertakan `kode` padahal `tindakan_kode` SOAP membutuhkannya (perbaikan aditif satu field) |

## Yang dikerjakan

- Komponen bersama `resources/js/components/Pelayanan.tsx` (kartu pasien, daftar kunjungan berpaginasi + pencarian, lencana status, tombol pemeriksaan menurut `tindakan_button`, tanda vital + GCS + alergi) dan `FormSoap.tsx` (SOAP dokter/bidan: vital, teks S/A/E/P, HTT, diet, tindakan sejajar, ICD-10/9, resep JSON).
- Halaman pelayanan: dasbor (panggil dokter, linimasa CPPT, batal), SO perawat daftar+pemeriksaan, SOAP dokter daftar+pemeriksaan+konfirmasi berkas, SOAP bidan daftar+pemeriksaan, permintaan (radiologi multi-pemeriksaan + daftar cetak-data), rujukan (buat/revisi, spesialis→subspesialis tersaring), visite (saring tanggal/dokter, catat, selesai/batal), surat (daftar + terbit mengikuti detail wajib per jenis), audit bundle (saring paket, catat hasil, tambah paket/butir).
- Halaman penunjang menggantikan stub: laboratorium (daftar+saring, order baru dengan group_lab dan parameter per item, detail+input hasil+final, halaman parameter read-only, master parameter+rentang dengan verifikasi), radiologi (daftar+terlambat, order baru, detail+verifikasi+baca+batal), gizi (pesanan), prog gizi (penimbangan dengan cari pasien + acuan).
- Menu: grup Pelayanan diperluas (Dasbor, SO Perawat, SOAP Dokter, SOAP Bidan, Visite, Surat, Audit) dan grup Penunjang baru (Laboratorium, Radiologi, Gizi, Gizi Balita) dengan izin rutenya masing-masing; semua ikut pencarian Ctrl+K.
- Backend: satu perbaikan aditif — prop `tindakan` master kini menyertakan `kode` (`medis_kasir.rs`) karena `tindakan_kode` SOAP membutuhkannya.
- Path radiologi/master-parameter adalah `/pelayanan-penunjang/radiologi` dan `/pelayanan-penunjang/laboratorium-master` (prefix grup backend menempel) — semua tautan frontend disesuaikan; terbukti oleh test existing dan smoke HTTP (302, bukan 404).

## Hasil verifikasi

- `npm run types:check` — lolos (setelah perbaikan kedalaman import lab create/show dan key kamus yang kurang).
- `npm run check:fix`/`check` — lolos (92 berkas).
- `npm run build` — lolos; ke-23 komponen halaman terkonfirmasi ada di `public/build/manifest.json`.
- `cargo check` — lolos (termasuk perubahan `medis_kasir.rs`, diverifikasi dengan sentuh ulang berkas).
- HTTP live tanpa login: semua rute halaman baru menjawab 302 ke `/login` (dasbor, SO, SOAP, visite, surat, audit, lab, radiologi, master lab, gizi, prog gizi). Uji terautentikasi/peramban belum dilakukan sesi ini.
- Test Rust tidak dijalankan ulang: backend tidak berubah selain field prop aditif di atas.

## Lanjutan

- Uji manual pemilik: alur daftar → perawat → dokter/bidan → permintaan/rujukan, order lab/radiologi, visite, surat, audit.
