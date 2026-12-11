# Catatan #009 — Fase 4: modul `pasien`

- **Dibuka**: 2026-12-09 17:00
- **Terakhir diperbarui**: 2026-12-09 19:25
- **Status**: `Selesai`
- **Tugas terkait**: F4-01 dan F2-06 di `TUGAS.md`

## Tujuan
Modul pertama Fase 4: data pasien dan riwayatnya (`pasiens`, `pasien_histories`), mengikuti pola yang
dibuktikan pilot Fase 3. Modul ini pemakai pertama dua bagian F2-06 yang ditunda: `KunciAtomik` (nomor
rekam medis) dan stempel audit (`user_input`).

## Yang dikerjakan
- **Survei kode lama**: `PasienController.php` (1.597 baris), rute `pasien.*` di `routes/web.php` dan
  `/api/pasien/*` di `routes/api.php`, migrasi `pasiens` dan `pasien_histories`, halaman
  `module/pasien/*`, `ModalTandaTangan`, dan `CpptTimeline`.
- **Kernel dan adaptor**: `Pelaku` (stempel audit), kontrak `KunciAtomik` dengan fungsi bantu
  `dengan_kunci` (metode generik tidak bisa dipakai lewat `dyn Trait`, jadi nilai baliknya dibungkus
  `Box<dyn Any + Send>`), adaptor kunci di atas `cache::lock` framework, dan `waktu::awal_bulan`.
- **`master`**: empat tabel wilayah (`indonesia_*`) dan pembacaannya: daftar provinsi, tiga dropdown
  berantai, dan penerjemah kode wilayah dari masukan form.
- **`pasien`** (6 proses): dua migrasi, `domain.rs` (murni), model, aksi daftar dan pendaftaran,
  verifikasi (masukan `fills` + `Sometimes`), riwayat (`catat_riwayat` sebagai API publik untuk modul
  lain), persetujuan (data PDF, arsip PDF, penandaan), handler dan rute, event `PasienDidaftarkan`.
- **Test**: `tests/pasien/` (42 test: 37 test proses dan 5 test domain), `tests/adaptor_kunci.rs`
  (3), `tests/kernel_waktu.rs` (+1), `tests/performa/` (+6), `tests/paritas_skema.rs` diperbarui.
- **Perapihan**: pembantu test bersama di `src/testing/pegawai.rs` menggantikan dua berkas
  `dukungan.rs` yang kembar pada test `pengaturan` dan `master`.
- **Tinjauan ulang** terhadap aplikasi lama setelah test hijau (bagian dari syarat `Selesai`); hasilnya
  pada bagian Temuan.

## Hasil verifikasi
- `cargo fmt --check` bersih; `cargo clippy --all-targets -- -D warnings` bersih.
- `cargo test --no-fail-fast`: **245 lulus, 0 gagal**, 33 diabaikan (suite performa).
- Matriks ketat (`MATRIKS_UJI_HARUS_SELESAI=1 cargo test --test matriks_uji`): 26 proses terdaftar,
  278 fungsi test, seluruh proses `Selesai` dengan lima kategori.
- Suite performa release (`cargo test --release --test performa -- --ignored --nocapture`): **33 lulus**.
  Anggaran: baca p95 50 ms, tulis p95 150 ms.

| Proses | Kueri | p95 |
|---|---|---|
| `pasien_daftar` | 20 | 25,7 ms |
| `pasien_registrasi` | 6 | 16,1 ms |
| `pasien_verifikasi` | 17 | 31,4 ms |
| `pasien_riwayat` | 7 | 18,6 ms |
| `pasien_wilayah` | 2 | 5,3 ms |
| `pasien_persetujuan` | 5 | 11,6 ms |

- `tests/paritas_skema.rs`: 36 tabel, 33 perubahan tercatat, 394 kolom diperiksa (8 test).

## Keputusan dan alasan
1. **Sebelas kolom berisi id data induk menjadi kunci asing bernama jelas** (R-24). Lama menyimpan id
   sebagai teks atau bilangan tanpa kunci asing, sehingga id yang tidak ada tetap tersimpan. Dampaknya
   di Fase 5: pemindahan data harus mengubah teks menjadi id, dan baris yang id-nya tidak ditemukan
   menjadi kosong. Kunci JSON untuk frontend tetap bernama seperti lama (`seks`, `agama`, dan
   seterusnya) supaya frontend lama tidak berubah.
2. **`tanggal_lahir` menjadi `date`; `rt`, `rw`, `kode_pos` teks; `gen_const` boolean** (R-24). Alamat
   dengan nol di depan (RT 003) dahulu terpotong.
3. **Nomor rekam medis dibuat di dalam kunci atomik** (R-20). Kuncinya memakai store cache aplikasi;
   bila masih sibuk setelah 5 detik, permintaan dijawab 409 dengan pesan untuk mengulang, bukan galat
   kolom unik.
4. **Mendaftarkan ulang pasien yang sudah ada tidak lagi mengosongkan datanya** (R-21). Hanya data
   form pendaftaran yang berubah; status verifikasi mengikuti kelengkapan data.
5. **Dua endpoint mati tidak dipindahkan** (R-17): `POST /pasien/update` dan `POST /pasien/sinkron-bpjs`.
6. **Sinkronisasi antarklinik tidak dipindahkan** sampai pemilik memutuskan (R-16, usulan).
7. **Cache statistik dan data induk dihapus** (R-19). Alasan: angka pada halaman bisa tertinggal
   sampai tombol "Singkron Pasien" ditekan, dan "pasien bulan ini" dihitung tanpa tahun. Harganya
   20 kueri kecil per halaman (p95 25,7 ms). Tombol "Singkron Pasien" kini hanya menyegarkan halaman
   dengan pesan yang sama.
8. **Foto pasien**: hanya gambar sampai 2 MB, disimpan dengan nama unik di disk privat `pasien`, dan
   foto lama dihapus (R-23). Foto pasien tidak ditampilkan halaman mana pun di frontend lama (hanya
   foto dokter), jadi belum diperlukan rute penyaji foto.
9. **Riwayat dibatasi 500 entri terbaru** (R-22); aplikasi lama memuat semuanya.
10. **Nama kosong pada verifikasi ditolak**. Lama menerimanya dan menyimpan nama kosong.
11. **Nomor antrian lewat event** `PasienDidaftarkan` dan **riwayat lewat `catat_riwayat`**. Alasan:
    modul `pasien` tidak boleh bergantung pada `pendaftaran` atau `pelayanan`; keduanya yang memakai
    `pasien`.
12. **Penjamin kedua ikut tersimpan dan mengosongkan wilayah benar-benar menghapus kodenya** (R-18).

Perubahan perilaku yang perlu diketahui pemilik dan dapat dibatalkan: keputusan 1 sampai 4, 7 sampai
10, dan 12. Keputusan 5, 6, dan 11 hanya merapikan tanpa mengubah apa yang dipakai pengguna.

## Temuan
- **Dua endpoint mati**: `POST /pasien/update` dan `POST /pasien/sinkron-bpjs` tidak dipanggil halaman
  mana pun; form verifikasi selalu memakai `/pasien/verifikasi` (R-17).
- **Sinkronisasi antarklinik terputus**: pengirim menulis ke `/api/sync/pasien/upsert` yang tidak pernah
  didaftarkan, penerimanya (`syncApply`) tidak tersambung ke rute, dan `/api/pasien/shared` tidak
  dipanggil bagian mana pun (R-16).
- **Penjamin kedua tidak pernah tersimpan** lewat verifikasi (R-18).
- Empat relasi wilayah pada halaman daftar di-eager load tetapi tidak dibaca frontend; hanya
  `goldar_relation` yang dipakai.
- **Cacat pada kode baru, ditemukan saat tinjauan dan sudah diperbaiki**: penerjemah kode wilayah
  mencari `code = nilai OR id = nilai` dalam satu kueri tanpa urutan prioritas. Bila sebuah nilai angka
  menjadi kode satu baris sekaligus nomor id baris lain, hasilnya bisa salah baris. Aplikasi lama
  mengutamakan kode, baru nomor id; kini sama (`master::wilayah::kode`, test
  `sukses_pasien_wilayah_kode_didahulukan`).
- **Test yang mengandaikan nomor id 1 goyah**. Menurut dokumentasi framework, salinan database test
  dipakai ulang dan pencacah auto-increment berlanjut antar-test. Test pilot
  `peringatan_master_asuransi_tanpa_peringatan` lolos tepat setelah kompilasi ulang, lalu gagal empat
  kali berturut-turut pada run berikutnya. Sudah diperbaiki (membaca id dari database) dan aturannya
  ditambahkan ke `AGENTS.md`.
- **Angka kueri berbeda dari perkiraan** pada empat test performa. Izin `can(..)` menambah 2 kueri per
  permintaan dan validasi `exists` 1 kueri per field yang dikirim (9 pada verifikasi). Angka pastinya
  kini tercatat di `TUGAS.md`.
- **Form "pasien umum tanpa NIK"** mengirim `umum_tanpa_nik` (tidak dipakai backend), tidak mengirim
  `nik` dan `no_bpjs`, dan mengirim pilihan kosong sebagai teks kosong. Test baru memastikan form itu
  diterima (`sukses_pasien_registrasi_umum_tanpa_nik`).
- **Rute PDF sisi server tidak dipakai frontend**: `ModalTandaTangan` menerima prop `pdfUrl` tetapi
  tidak membacanya; PDF dibuat di browser dari `/api/pasien/get-patient-data-pdf`. Jadi rute
  `/pasien/surat-persetujuan-umum/{id}` belum diperlukan; pendekatan PDF tetap menunggu keputusan
  pemilik.
- **Middleware `verified` pada rute lama tidak berpengaruh**: model `User` tidak memakai
  `MustVerifyEmail`. Tidak dipindahkan; berlaku juga untuk rute modul lain.
- **Pengayaan BPJS (PCare) dan Satu Sehat** pada `store` dan fallback kode IHS pada `verifikasi`
  menyusul bersama modul `bridging`. Tanpa itu pendaftaran memakai data form saja.
- **Koreksi temuan `update!` di #007**: bukan cacat framework. Nilai dari variabel lokal tersimpan;
  yang tidak tersimpan hanya pola "ubah field model di memori, lalu `update!` dengan field itu sendiri"
  (tidak ada perubahan, kueri dilewati).
- **Test gambar profil (pilot) menulis 34 berkas nyata** ke `storage/app/setting/`. Sudah dipakai
  `storage::fake("setting")` dan berkasnya dihapus.
- **Docker Desktop sempat mati**, sehingga 173 test gagal dengan "connection refused". Dinyalakan
  lewat Explorer; kontena `Mariadb` dan `Redis` naik sendiri dan tidak diubah atau dihentikan.

## Terblokir
- Belum ada.

## Lanjutan
- F4-02: modul `sdm_payroll`.
- Bersama modul pemiliknya: nomor antrian pendaftaran (`pendaftaran`), pelengkap nama dokter dan
  klinik pada riwayat (`pelayanan`), pengayaan BPJS dan Satu Sehat (`bridging`).
- Menunggu pemilik: R-16, keputusan Gerbang 2 (#008), dan commit git pertama.
