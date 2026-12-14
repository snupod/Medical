# Catatan #027 — Halaman mandiri operasi, persalinan (obstetri), dan triase IGD

- **Dibuka**: 2026-12-14
- **Status**: `Berjalan` (backend + frontend + integrasi selesai; uji peramban pemilik pending)
- **Tugas terkait**: F5-10 di `TUGAS.md` (baru)
- **Konteks**: tindak lanjut #023/#026. Panel operasi dan obstetri sebelumnya hanya tertanam di halaman SOAP dan bekerja pada entitas terakhir dalam sesi; menu Triase IGD dan Persalinan (ditambahkan sesi paralel) menunjuk halaman yang belum ada. Sesi ini membangun halaman mandirinya: backend menambah daftar + rute halaman, frontend memakai ulang PanelOperasi/PanelObstetri/PanelTriase.

## Tujuan

1. `/pelayanan/operasi`: daftar operasi, jadwalkan dari pemilih pendaftaran, mulai/selesai/batal per baris.
2. `/obstetri/persalinan`: daftar pemeriksaan kehamilan, persalinan, kelahiran; form panel obstetri per pendaftaran terpilih.
3. `/igd/triase`: daftar triase IGD + panel triase per pendaftaran terpilih.

## Yang dikerjakan

Dikerjakan dua agen paralel, diintegrasikan sesi ini:

- **Backend** (agen A): `bedah::daftar()` + `obstetri::daftar_periksa()`/`daftar_persalinan()` (persalinan dengan kelahirans terkelompok); rute halaman baru `GET /pelayanan/operasi` (`pelayanan.view`), `GET /obstetri/persalinan` (`obstetri.persalinan`), `GET /igd/triase` (`pelayanan.view`) — ketiganya menyertakan `pendaftarans` (50 terbaru) untuk pemilih. Rute `/igd/triase` dan `/obstetri/persalinan` sebelumnya sudah terdaftar sesi paralel dengan render/prop lain; handler lama diperbarui ke kontrak baru ini (registrasi rute dan izin tidak berubah, POST lama utuh).
- **Frontend** (agen B): tiga halaman mandiri memakai ulang panel domain — operasi (daftar + aksi mulai/selesai/batal per baris atas `PanelOperasi` per pendaftaran terpilih), persalinan (tabel periksa, persalinan, kelahiran + `PanelObstetri`), triase IGD (tabel daftar + `PanelTriase`).
- **Sesi ini**: menu Operasi ditambahkan ke grup Pelayanan (di samping Triase IGD + Persalinan dari sesi paralel); key kamus `operator` ditambahkan dan dipakai halaman operasi.

## Hasil verifikasi

- Backend: `cargo check` lolos; `cargo test --test batas_modul` 13 lolos; `cargo test --test pelayanan` filter `bedah` (4), `obstetri` (4), `triase` (4) lolos.
- Frontend: bundle `npm run build` lolos; `types:check`/`check` bersih pada berkas sesi ini — 6 galat tersisa semuanya di `akuntansi/jurnal/index.tsx` milik sesi paralel (#024, key kamus `coa/seimbang/belumSeimbang/diposting/draf` + nama `router`), bukan sesi ini.
- HTTP live (server direstart ke binari terbaru sesi ini): `/up` 200; `/pelayanan/operasi`, `/obstetri/persalinan`, `/igd/triase` menjawab 302 ke login. Uji terautentikasi/peramban menunggu pemilik.
