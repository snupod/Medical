# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.

---

# Aturan proyek medisarva-v2

Proyek ini adalah penulisan ulang backend dan database SIMRS `medisarva` (Laravel PHP) ke Laravel Rust. `medisarva/` di akar workspace hanya rujukan perilaku dan **tidak boleh diubah sama sekali**. Frontend React lama tidak disalin dan tidak diubah.

## Kemajuan wajib dicatat
- `TUGAS.md` adalah daftar tugas resmi: status tiap proses dan daftar revisi program lama. `CATATAN/` berisi satu catatan per pengerjaan.
- Awal sesi: baca `TUGAS.md` dan catatan terakhir, buka catatan baru, tandai proses yang dikerjakan sebagai `Berjalan`.
- Sebelum berhenti: tutup catatan (yang dikerjakan, hasil verifikasi lolos/gagal/warning, keputusan dan alasan, yang terblokir, lanjutan) dan perbarui `TUGAS.md`.
- Status `Selesai` hanya bila 5 kategori test lulus, performa sesuai anggaran, dan tinjauan selesai.

## Modular monolith
- Tata letak pada bagian "Project Layout" di atas adalah konvensi bawaan framework. Di proyek ini lokasinya berada di dalam modul.
- Peta modul ada di `src/modul.rs` (`DAFTAR`): urutannya adalah arah dependensi, `tabel` adalah tabel yang dimiliki, dan `proses` adalah proses yang terdaftar.
- Kode bisnis hidup di `src/modules/<modul>/`; API publiknya hanya lewat `mod.rs`. Kode lintas modul yang tipis hidup di `src/kernel/`.
- Tiap modul hanya membaca dan mengubah tabel miliknya. Modul lain diakses lewat API publik atau event dan listener, bukan lewat import jalur internal atau SQL langsung ke tabelnya.
- Modul hanya boleh mengimpor modul yang lebih dasar, yaitu yang lebih awal di `DAFTAR`. Aliran sebaliknya lewat event dan listener atau lewat kontrak di kernel. Contoh: `akses` menerima kontrak `PenyediaPosker` dari `sdm_payroll`.
- Arah dependensi satu jalur: modul → kernel → framework. Kernel tidak mengimpor modul.
- Kontrak lintas modul adalah trait murni di `src/kernel/kontrak/`. Modul penyedia mendaftarkannya di samping kodenya dengan `#[singleton(as = dyn Kontrak)]`; pemakai mengambilnya lewat `Inject<dyn Kontrak>` atau `laravel::resolve::<dyn Kontrak>()`. Di test kontrak diganti dengan tiruan lewat `app.swap_as`.
- `cargo test --test batas_modul` menggagalkan build bila tabel migrasi tidak punya pemilik, tabel diklaim dua modul, modul mengimpor modul yang lebih lanjut, atau kode modul menyebut tabel modul lain.
- Fitur aplikasi lama di `App\Enums\ModulKlinik` bukan modul kode: nilainya tetap sama sebagai kunci tabel `modul`, dan tiap fitur ditempatkan pada modul yang memiliki tabelnya.

## Skema dan pemuatan data
- Skema tidak harus identik dengan aplikasi lama. Boleh berbeda supaya lebih rapi, asal perbedaannya kecil: nama kolom jelas, tipe data tepat (tanggal sebagai tanggal, id sebagai kunci asing), dan urutan kolom masuk akal (`id`, kolom data, kolom kunci asing, lalu `created_at` dan `updated_at` paling akhir).
- Setiap perbedaan dari skema lama wajib tercatat di `PERUBAHAN` pada `tests/paritas_skema.rs` beserta alasannya. `cargo test --test paritas_skema` gagal bila ada perbedaan yang tidak tercatat atau catatan yang sudah tidak berlaku.
- Letak data: satu data hanya disimpan di satu tempat, pada modul pemiliknya. Tabel atau kolom tanpa keperluan tidak dibuat.
- Pemuatan data: relasi selalu di-eager load; daftar selalu dibatasi (paginasi atau `limit`) dan diurutkan deterministik; kolom yang dipakai untuk menyaring atau mengurutkan harus punya indeks; data yang jarang berubah (pengaturan, modul aktif, izin pengguna) dimuat sekali per permintaan atau lewat cache, bukan di-query ulang di tiap pemeriksaan; seeder memakai sisipan massal, bukan satu baris per kueri.
- Seeder hidup di modul pemilik datanya (`src/modules/<modul>/seeder.rs`) dan aman dijalankan ulang. `database/seeders/mod.rs` hanya merangkai urutannya di seeder bawaan `database`.
- Jenis fasilitas instalasi dibaca dari `KODE_FASILITAS` lewat `config::fasilitas::Fasilitas`; kode yang tak dikenal menggagalkan penyalaan aplikasi.

## Logika inti Rust murni
- Logika bisnis ditulis sebagai struct dan module Rust murni, terpisah dari handler HTTP dan dari tipe framework, supaya kebal terhadap perubahan API framework.
- Tiap modul berlapis: `domain/` (Rust murni: entitas, aturan, perhitungan, dan perubahan keadaan; hanya bergantung pada std, crate `jiff`, dan kernel), `models/` (pemetaan ORM framework), `actions.rs` (kasus pakai: memuat lewat model, memanggil `domain/`, menyimpan; mengembalikan `HasilProses` kernel), serta `handlers/` dan `routes.rs` (HTTP: mengurai masukan, memanggil aksi, membentuk respons).
- Handler tidak berisi aturan bisnis. Ia hanya menerjemahkan HTTP menjadi panggilan aksi, dan hasilnya menjadi respons.
- `src/kernel/` seluruhnya Rust murni dan tidak menyebut framework. Tipe waktu memakai crate `jiff` langsung, karena `laravel::time` hanyalah ekspor ulang `jiff`. Waktu "sekarang", kunci, dan penyimpanan diserahkan sebagai masukan atau lewat kontrak (trait) di kernel.
- `src/adaptor/` satu-satunya tempat yang menghubungkan kernel dengan framework (jam dan implementasi kontrak), dan harus tetap tipis.
- `cargo test --test batas_framework` menggagalkan build bila kernel atau `domain/` modul menyebut `laravel`.
- Logika di kernel dan di `domain/` diuji dengan test murni, tanpa aplikasi dan tanpa database.

## Tiap proses diuji
- Proses didaftarkan pada `proses` di modulnya (`src/modul.rs`) dan dicatat pada bagian "Daftar proses per modul" di `TUGAS.md`.
- Nama fungsi test baku untuk proses `<id>`: `alur_<id>`, `sukses_<id>`, `gagal_<id>_<sebab>`, `peringatan_<id>_<kasus>`, `performa_<id>`.
- Test proses modul di `tests/<modul>/<proses>.rs`, dimuat dari `tests/<modul>/main.rs`; satu berkas per proses.
- Proses yang memang tidak punya jalur peringatan tetap diuji dengan `peringatan_<id>_tanpa_peringatan`.
- `cargo test --test matriks_uji` menggagalkan build bila proses `Selesai` kurang kategori, atau centang di `TUGAS.md` tidak sesuai test yang ada. Di tiap Gerbang jalankan dengan `MATRIKS_UJI_HARUS_SELESAI=1` supaya proses yang belum `Selesai` juga dilaporkan.
- Test `performa_<id>` hidup di `tests/performa/` dengan `#[ignore]` dan dijalankan terpisah di mode release: `cargo test --release --test performa -- --ignored --nocapture`.
- Jumlah kueri diukur dengan `app::testing::hitung_query` dan wajib dinyatakan pasti, bukan hanya "jumlahnya sama". Pakai `app::testing::performa::kueri_konstan` untuk membandingkan 5 dan 50 baris, dan `periksa` untuk memeriksa latensi terhadap anggaran.
- Test tidak boleh mengandaikan nomor id hasil auto-increment (misalnya `id = 1`): salinan database test dipakai ulang dan pencacahnya berlanjut antar-test, sehingga test seperti itu lolos tepat setelah kompilasi ulang lalu gagal. Baca id dari database atau dari respons.
- `tabel_silang` pada `batas_modul` mengabaikan teks dalam tanda kutip, kecuali isi `table = "…"` pada `#[model(..)]` yang tetap dijaga: nama field form (mis. `pendidikans[0][jenjang]`), kunci prop JSON (mis. `spesialis`), dan pesan pengguna mengikuti kontrak frontend lama dan boleh sama dengan nama tabel modul lain, padahal bukan rujukan ke tabelnya. Rujukan tabel lintas modul tetap tertangkap lewat identifikasi kode dan jalur `db::table` milik modul lain yang disebut sebagai identifikasi.sehingga test seperti itu lolos tepat setelah kompilasi ulang lalu gagal. Baca id dari database atau dari respons.

## Kebersihan kode
- Satu nilai = satu definisi (enum, konst, atau kontrak). Tidak ada nilai yang ditulis berulang.
- Tidak ada fungsi mati dan tidak ada kode contoh yang tidak terpakai.
- Perilaku bersama memakai satu kontrak di kernel atau di modul pemiliknya; tidak dibangun ulang di tiap modul.
- Tanpa N+1: selalu eager loading, dan hitungan query diuji konstan.
- Fungsi secukupnya: handler tipis, logika multi-langkah di fungsi aksi, tanpa fungsi pembungkus.
- Sebelum menulis modul: tinjau kode lamanya, catat temuan di `TUGAS.md`, dan buat test untuk tiap revisi.
- `cargo clippy --all-targets -- -D warnings` wajib hijau.

## Versi dan tag Git (setiap push ke GitLab/GitHub)
Setiap push ke GitLab/GitHub wajib menyertakan penulisan versi dan tag menurut aturan berikut.

- Format utama: Semantic Versioning `MAJOR.MINOR.PATCH`.
  - **MAJOR** (`1.x.x`): perubahan besar yang tidak kompatibel dengan versi sebelumnya (breaking changes), perombakan arsitektur, atau perubahan tampilan/fitur inti secara menyeluruh.
  - **MINOR** (`x.4.x`): penambahan fitur baru yang masih kompatibel dengan versi sebelumnya (backwards-compatible).
  - **PATCH** (`x.x.2`): perbaikan bug, penambalan keamanan (security patch), atau optimasi minor tanpa menambah fitur baru.
- Tahap pengembangan sebelum rilis stabil: tanda hubung setelah nomor patch.
  - `1.0.0-alpha.1` — tahap awal pengujian internal, fitur belum lengkap.
  - `1.0.0-beta.2` — fitur sudah lengkap, pengujian oleh pengguna terbatas.
  - `1.0.0-rc.1` — kandidat rilis final bila tidak ditemukan bug fatal.
  - Build metadata (opsional): `1.0.0+20261211` atau `1.0.0+build.45` (nomor build CI/CD, tanda `+`).
- Mulai dari `0.1.0` selama aplikasi masih dalam tahap pengembangan awal (initial development) hingga siap rilis publik di `1.0.0`. Saat push pertama proyek ini, mulai dari `0.1.0-alpha.1` (tag: `v0.1.0-alpha.1`).
- Awalan `v` hanya untuk penamaan tag di Git atau judul rilis (contoh: `v1.2.0`); tulis angkanya saja (`1.2.0`) di dalam berkas konfigurasi seperti `package.json` atau `composer.json`.
- Reset angka di sebelah kanan ke 0 setiap kali angka di sebelah kirinya naik: `1.2.5` → `1.3.0`, `1.3.0` → `2.0.0`.
