# Catatan #007 — Fase 3: pilot modul `master` dan `pengaturan`

- **Dibuka**: 2026-12-09 15:05
- **Terakhir diperbarui**: 2026-12-09 17:10
- **Status**: `Selesai`
- **Tugas terkait**: Fase 3 di `TUGAS.md`

## Tujuan
Membuktikan pola modul modular monolith pada dua modul percontohan — `pengaturan` (halaman pengaturan aplikasi dan kredensial layanan luar) dan `master` (data induk) — berhenti di **Gerbang 2**. Yang dibuktikan: skema baru, domain murni, aksi, handler tipis, dan 5 kategori test per proses.

## Cakupan pilot
- **pengaturan** (`Selesai`, 5 proses): `pengaturan_identitas` (identitas aplikasi lewat `/api/web-settings/update`), `pengaturan_toggle` (tiga penanda layanan luar lewat `/toggle` dan `/toggle-states`), `pengaturan_kredensial` (`show`, `set-bpjs`, `set-satusehat`), `pengaturan_gudang_utama` (`set-active-gudang`, `reset-active-gudang`), `pengaturan_gambar_profil` (unggah logo pada `update`, disajikan di `/setting/*`). `nomor_dokumens` bukan proses pengaturan: di aplikasi lama tabelnya diisi layanan penomoran yang dipakai modul lain (piutang, surat, tagihan, deposit, VA); aksi penomoran ditambahkan ke modul ini saat pemakainya dikerjakan (Fase 4).
- **master** (`Selesai`, 3 proses): `master_data_umum` — CRUD **sebelas tabel data umum** dalam dua pola: satu kolom `nama` (9 tabel), dan pola khusus `goldars` (nama+rhesus, keunikan kombinasi di store dan update) serta `pendidikans` (nama+`singkatan`/`level` opsional, tanpa cek unik) — keduanya mengikuti controller lamanya; `master_asuransi` — 16 kolom + relasi opsional `bank_id` (FK `null_on_delete`), tanggal kini kolom `date` (`PERUBAHAN`), keunikan nama di store saja; `master_poli` — daftar berpaginasi 10/halaman dengan pencarian `?search=` (`laravel::db::any` atas nama/kode/jenis), `kode` unik di database. Sinkronisasi poli dari PCare menyusul bersama modul `bridging`; `lokets` ternyata milik modul `pendaftaran` (pemeriksa batas menangkapnya).

## Yang dikerjakan
- **Survei kode lama** (temuan dicatat sebagai revisi R-15 dan aturan di bawah): `Web_Setting_Controller.php` (288 baris: update, updateToggle, getToggleStates, show, set_satusehat, set_bpjs, setActiveGudangUtama, resetActiveGudangUtama), `Agama_Controller.php` (pola CRUD data umum: validasi nama unik tanpa membedakan huruf besar-kecil, kapitalisasi `ucfirst`, redirect-back dengan flash `success`), migrasi 11 tabel data umum (kolom di atas).
- **Rute `/api/*` stateful** (`src/routes/api.rs`): didaftarkan pada **grup `web`**, bukan grup `api`, sehingga sesi dan CSRF berjalan di sana — padanan `statefulApi` aplikasi lama dan menegakkan R-03. Endpoint server-to-server nanti memakai grup `api` sejati atau `kunci_api_gudang`.
- **Modul `pengaturan`** dilengkapi tiga lapisan untuk lima proses:
  - `domain.rs` (murni): `Toggle` (`dari_kode`, `memutus_database_eksternal`) — satu definisi untuk peta kode frontend lama dan aturan ikutannya.
  - `actions.rs`: `simpan_identitas`, `keadaan_toggle`, `alihkan_toggle`, `baca_kredensial`, `simpan_bpjs`, `simpan_sehat`, `pilih_gudang_utama`, `atur_ulang_gudang_utama`, `simpan_gambar_profil` — izin diperiksa di aksi (`settings.view`/`settings.update`).
  - `handlers.rs`: delapan handler tipis + `routes(route)`; balasan JSON mengikuti bentuk lama (`success`, `message`, `data`); nama field kredensial BPJS tetap kapital di permintaan dan respons (kontrak frontend lama), kolom database huruf kecil (`PERUBAHAN`).
- **Disk `setting`** (`src/config/filesystems.rs`): logo disimpan di `storage/app/setting` dengan mount `/setting` dan `.public()`, sehingga URL `/setting/{berkas}` sama seperti `public_path('setting')` lama; nama berkas `profil-{ULID}.{ext}` (unik, `laravel::str::Ulid`); berkas lama dihapus saat diganti.
- **Modul `master`** dibuat: 11 migrasi (2026_12_09_03xxx), `domain.rs` (`seragamkan`), `data_umum.rs` (trait `DataUmum` + empat handler generik + `rute_data_umum!`), `models/data_umum.rs` (sembilan model + `data_umum_impl!`); rute `/datamaster/umum/*` dijaga `Authenticate` + `can(master_data.view)`.
- **Delapan proses terdaftar** (5 pengaturan + 3 master), kelima kategorinya lengkap: `tests/pengaturan/*` (5 berkas × 5 test) dan `tests/master/*` (3 berkas × 5 test); performa di `tests/performa/` (7 test pengaturan dan 4 test master).

## Hasil verifikasi
| Pemeriksaan | Hasil |
|---|---|
| `cargo fmt`, clippy `-D warnings` | Lolos |
| `cargo test` (debug, tanpa berhenti di kegagalan pertama) | **199 lulus, 0 gagal**, 27 diabaikan (suite performa) |
| Matriks uji ketat (`MATRIKS_UJI_HARUS_SELESAI=1`) | **Hijau**: 20 proses terdaftar, 226 fungsi test |
| Suite performa release | **27/27 lulus**: identitas 4 kueri p95 8,1 ms; alih tombol 6 kueri p95 9,0 ms; baca kredensial 6 kueri p95 11,3 ms; pilih gudang 4 kueri p95 9,4 ms; unggah logo 7 kueri p95 22,9 ms; tambah data umum 4 kueri p95 8,4 ms; halaman daftar data umum 6 kueri p95 14,6 ms; tambah asuransi 4 kueri p95 8,6 ms; tambah poli 3 kueri p95 7,3 ms |
| `tests/paritas_skema.rs` | 28 tabel, 13 perubahan tercatat (`pekerjaans.name` → `nama`), 286 kolom diperiksa |

## Keputusan dan alasan
| Keputusan | Alasan |
|---|---|
| Endpoint `/api/web-settings/*` dijadwalkan lewat `routing.web`, bukan `routing.api` | SPA Inertia mengautentikasinya dengan sesi; di grup `web` sesi dan CSRF sama-sama berjalan (R-03), tanpa mengulang pemasangan middleware |
| Pembaruan baris model memakai `update_values`, bukan `update!` | Waktu itu `update!` dianggap batal menulis (lihat "Temuan"); **koreksi 2026-12-09 (catatan #009)**: penyebabnya pola ubah-field-model-dulu, bukan framework. Kode pilot dibiarkan karena sudah teruji |
| Tombol alih dibatasi tiga kode yang punya kolomnya; lainnya 422 (R-15) | Tombol keempat pada aplikasi lama selalu 500 karena tidak ada di peta field |
| Baris `web_settings` yang baru dibuat dianggap mati sebelumnya pada aturan ikutan gudang utama | Padanan `null == 0` implementasi lama: menyalakan gudang utama saat pengaturan belum pernah diisi tetap memutus database eksternal |
| Unggah gambar profil berbagi endpoint `/update` dengan identitas teks; namanya proses tersendiri | Kontrak frontend lama: satu permintaan multipart membawa teks dan berkas sekaligus; dua proses diuji pada endpoint yang sama |
| Nama berkas logo `profil-{ULID}.{ext}` di disk `setting` (mount `/setting`, `.public()`) | Unik tanpa bergantung detik (dua unggahan sedetik yang sama pernah bertabrakan); URL `/setting/{berkas}` tetap sama dengan `public_path('setting')` lama |
| Field kredensial BPJS tetap kapital di permintaan/respons (`KPFK`, `CONSID`, dst.), kolom database huruf kecil | Kontrak frontend lama dijaga; perbedaan kolom sudah tercatat di `PERUBAHAN` |

## Temuan
- **Koreksi (2026-12-09, diuji ulang di catatan #009)**: dugaan bahwa `update!` 0.3.0 tidak menulis bila nilainya ekspresi **keliru**. Uji ulang: `update!(g { rhesus: nilai })` dengan variabel lokal tersimpan, builder `g.update().rhesus(nilai)` tersimpan. Yang tidak tersimpan hanya `g.rhesus = x; update!(g { rhesus: g.rhesus })` — perilaku terdokumentasi ("bila tidak ada nilai yang berubah, kueri dilewati"), karena field di memori sudah sama. Aturan bagi proyek: **jangan mengubah field model sebelum `update!`/builder**. Tidak ada isu untuk dilaporkan ke laravel/rust.
- `matriks_uji` menuntut kesesuaian dua arah: test performa yang sudah ada menuntut centang di `TUGAS.md`.
- `assert_unauthorized` adalah jawaban tamu untuk endpoint JSON; redirect hanya untuk permintaan halaman.
- Perbandingan `bool` di `const fn` menolak dikompilasi (PartialEq bukan const) — pakai `matches!` atau fungsi biasa.
- `scalar()` pada kueri `db::query!` mengembalikan `Option<T>`; hitungan `COUNT(*)` tetap dibaca dengan `expect("hitungan selalu ada")`. Kolom NULL dibaca `scalar::<Option<String>>()` lalu `flatten()` — anotasi `Option<String>` tunggal gagal dekode NULL.
- Kolom yang mungkin kosong wajib `.nullable()` pada migrasi (padanan `nullable` aplikasi lama); `string()` bawaannya NOT NULL dan menolak insert null dengan 500.
- Auto-increment database uji tidak di-reset antar run (salinan skema membawa counter), jadi asersi id baris jangan mengunci angka eksak — cukup isi kolomnya.
- `Attachment::fake_image` menghasilkan PNG sah sehingga aturan `image` menerimanya; `Attachment::fake` (nol byte) ditolak `image` — berguna untuk test galat.
- Berkas yang di-mount publik disajikan framework di path mount-nya (`/setting/{berkas}`), sehingga kontrak URL frontend lama tidak perlu rute manual.
- Pemeriksa batas modul menolak **impor modul ke dirinya sendiri** (`use crate::modules::master::...` di kode modul `master`) — jalur internal wajib `super::`; dua pelanggaran tertangkap dan diperbaiki.
- Pemeriksa batas juga menangkap perbedaan pemilik tabel: `lokets` ternyata milik `pendaftaran` di peta, bukan `master` — halaman datamaster lama memang mengelola tabel milik modul lain; di v2, kelola lewat API modul pemiliknya nanti.
- `Vec<(i64, String)>` terserialisasi menjadi array pasangan, bukan objek `{id, nama}` — prop daftar dibangun dari struct bertanda `Serialize` agar bentuknya sesuai frontend.
- Asumsi "13 tabel satu kolom" ternyata meleset untuk `goldars` (+`rhesus`), `pendidikans` (+`singkatan`, `level`), `pekerjaans` (kolom `name`), `lokets` (+`poli_id`, milik pendaftaran) — paritas skema menangkapnya; proses generik memakai 9 tabel satu kolom.

## Terblokir
- Tidak ada.

## Lanjutan
- Laporan Gerbang 2: catatan #008 (`2026-12-09-gerbang-2.md`); keputusan yang menunggu pemilik tercatat di sana.
- Sinkronisasi poli dari PCare menyusul bersama modul `bridging`.
- Saat modul lain menulis tabel pengaturan (penomoran dokumen, Fase 4): aksi penomoran ditambahkan ke modul `pengaturan`.
