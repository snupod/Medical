# Catatan #023 — Lengkapi yang dilewati #022: panel domain, odontogram, resep, pemilih pendaftaran surat

- **Dibuka**: 2026-12-13
- **Status**: `Berjalan` (semua agen + integrasi + verifikasi selesai; uji peramban pemilik pending)
- **Tugas terkait**: F5-06 di `TUGAS.md` (baru)
- **Konteks**: tindak lanjut #022 atas instruksi pemilik ("sengaja dilewati ini kerjakan agar semua berjalan, gunakan agen"). Empat agen paralel: backend (prop `pendaftaran_id` + endpoint obat tersedia), panel domain frontend, odontogram+resep, pemilih pendaftaran surat.

## Tujuan

1. Panel CPPT, Penilaian, Triase, Operasi, Obstetri berfungsi dari halaman pemeriksaan (API backend sudah ada).
2. Odontogram SOAP dokter bisa diisi dari UI dan terkirim sebagai `tooth_elements`.
3. Resep SOAP bisa dicari dari stok apotek (`GET /api/apotek/obat-tersedia` baru).
4. Terbitkan surat memakai pemilih pendaftaran dari data papan, bukan input ID angka.

## Yang dikerjakan

Dikerjakan empat agen paralel, lalu diintegrasikan sesi ini:

- **Backend** (agen A): prop `pendaftaran_id` pada tiga halaman pemeriksaan pelayanan (lookup `Pendaftaran` per `nomor_register`, pola `surat.rs`); endpoint baru `GET /api/apotek/obat-tersedia?search=&limit=` (agregasi `StokApotek` per obat, bentuk `{success, data:[{kode_obat, nama_obat, qty, satuan}]}`).
- **Panel domain** (agen B): komponen baru `components/PanelDomain.tsx` — PanelCppt (linimasa, baru, final, verifikasi, koreksi), PanelPenilaian (daftar + catat, komponen JSON tervalidasi klien), PanelTriase (di SO perawat), PanelOperasi (jadwal → mulai/selesai/batal pada operasi terakhir di sesi), PanelObstetri (periksa, persalinan, kelahiran berantai id persalinan); terpasang di SOAP dokter (CPPT+Penilaian+Operasi), SOAP bidan (CPPT+Penilaian+Obstetri), SO perawat (Triase). Semua menunggu prop `pendaftaran_id`; null → pesan, tanpa panggilan API.
- **Odontogram + resep** (agen C): section odontogram di FormSoap dokter (grid FDI 32 gigi, diagnosis/procedure per gigi, `tooth_elements` JSON terkirim; bidan tetap null) dan combobox resep dari `/api/apotek/obat-tersedia` (debounce, teks bebas tetap boleh). Integrasi sesi ini: key kamus `odontogram/gigi/namaDiagnosis/prosedur/namaProsedur` ditambah dan label inline FormSoap diganti key itu; prop `existing_odontogram_data` disambungkan di wrapper SOAP dokter.
- **Surat** (agen D): input ID angka diganti pemilih pendaftaran — tanggal + muat data papan `GET /api/pendaftaran/data?tanggal=` (bentuk `BarisPapan` diperiksa dari backend: `id`, `nomor_register`, `pasien.nama/no_rm`), debounce + anti-balasan-basi.

## Hasil verifikasi

- `cargo check` — lolos (agen backend; perubahan `medis_kasir` #022 juga terverifikasi sesi sebelumnya).
- `cargo test --test batas_modul` — 13 lolos (prop `pendaftaran_id` tidak melanggar batas modul).
- `cargo test --test pelayanan` — 81 lolos / 0 gagal.
- Frontend: `npm run types:check` lolos penuh; `npm run check:fix`/`check` lolos (108 berkas, tanpa galat/warning — warning `rentangGigi` agen panel berasal dari FormSoap versi antara dan sudah bersih pada kondisi akhir); `npm run build` lolos.
- HTTP live: `GET /api/apotek/obat-tersedia` tanpa login → 302 (rute terdaftar di belakang auth). Uji terautentikasi/peramban atas panel-panel baru belum dilakukan — menunggu uji pemilik seperti F5-05.

## Lanjutan

- Uji manual pemilik atas semua panel; setelah lolos tutup F5-05/F5-06.
