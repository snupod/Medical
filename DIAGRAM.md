# Diagram Arsitektur medisarva-v2

SIMRS (sistem informasi manajemen rumah sakit) — penulisan ulang Laravel PHP
lama (`medisarva/`, read-only) ke Laravel Rust. Modular monolith:
17 modul bisnis + kernel Rust murni + adaptor framework.

Sumber kebenaran diagram ini: `src/modul.rs` (`DAFTAR` — urutan = arah
dependensi, `tabel` = kepemilikan tabel, `proses` = proses terdaftar) dan
`TUGAS.md`. Bukan ringkasan LLM.

Skala terukur (2026-12-14): 919 berkas ter-track git, 268 berkas `.rs`
(`src/`, ±51 ribu baris), 168 berkas TS/TSX frontend, 221 migrasi,
128 proses terdaftar (127 `Selesai`, 1 `Uji`: `master_data_medis`),
±273 tabel milik modul + 6 tabel framework, 447 rute HTTP (Postman PE-02).

## 1. Konteks sistem

```mermaid
flowchart LR
    U[Pengguna klinik<br/>dokter · perawat · bidan · kasir · admin] --> FE
    PUB[Publik: pendaftaran online<br/>anjungan mandiri] --> FE
    FE[Frontend Inertia + React + TS + Tailwind<br/>resources/js/ · 168 berkas] -->|HTTP sesi + CSRF<br/>/api sesi juga dijaga CSRF, R-03| BE
    EXT[BPJS VClaim/PCare · Satu Sehat<br/>Kemenkes · INA-CBG] <-->|bridging, kredensial di server, R-02| BE
    BE[Backend Laravel Rust 0.3<br/>MariaDB · Redis] --> DB[(MariaDB<br/>±279 tabel)]
    BE --> RD[(Redis<br/>cache · kunci atomik · throttle)]
    BE --> ST[Disk storage/<br/>logo · TTD persetujuan · PDF]
    GUD[Endpoint gudang utama<br/>kunci API Bearer, R-05] --> BE
```

## 2. Peta modul dan arah dependensi

Urutan di `DAFTAR` = urutan dependensi. Modul hanya boleh mengimpor modul
yang **lebih awal** (lebih dasar). Aliran sebaliknya hanya lewat event atau
kontrak kernel. Dijaga `cargo test --test batas_modul` (13 test).

```mermaid
flowchart TD
    A1[akses<br/>11 proses · 11 tabel] --> A2[pengaturan<br/>6 · 8]
    A2 --> A3[master<br/>4 · ±67]
    A3 --> A4[pasien<br/>6 · 2]
    A4 --> A5[sdm_payroll<br/>9 · 19]
    A5 --> A6[gudang<br/>12 · 29]
    A6 --> A7[akuntansi<br/>1 · 3]
    A7 --> A8[pendaftaran<br/>6 · 9]
    A8 --> A9[rawat_inap<br/>5 · 8]
    A9 --> A10[pelayanan<br/>16 · 40]
    A10 --> A11[penunjang<br/>9 · 13]
    A11 --> A12[apotek<br/>7 · 14]
    A12 --> A13[layanan_khusus<br/>10 · 11]
    A13 --> A14[program_kesehatan<br/>7 · 11]
    A14 --> A15[kasir<br/>8 · 12]
    A15 --> A16[bridging<br/>8 · 10]
    A16 --> A17[laporan<br/>3 · 3]
```

Tiap modul hanya membaca/mengubah tabel miliknya sendiri. 6 tabel lama
sengaja tidak ditulis ulang (`TABEL_TIDAK_DIBUAT_ULANG` di `modul.rs`):
`broadcast_events`, `gudang_keluars`, `gudang_keluars_items`, `kipis`,
`lis_hasil_masuk_log`, `lis_vendors`.

## 3. Lapisan internal tiap modul

```mermaid
flowchart TD
    subgraph MOD[Modul src/modules/&lt;nama&gt;/ — API publik hanya lewat mod.rs]
        H[handlers/ + routes di mod.rs<br/>HTTP tipis: urai → panggil aksi → respons]
        AC[actions.rs<br/>kasus pakai · HasilProses kernel]
        MO[models/<br/>ORM framework · eager load · tanpa N+1]
        DO[domain/<br/>Rust MURNI: aturan bisnis<br/>hanya std + jiff + kernel]
        H --> AC --> DO
        AC --> MO
    end
    K[kernel/ MURNI, tanpa framework<br/>kontrak · izin · galat · hasil · waktu jiff · pelaku audit]
    DO --> K
    AD[adaptor/ satu-satunya jembatan ke framework<br/>jam · kunci cache · implementasi kontrak]
    K -.-> AD
    AD --> FW[laravel-rust 0.3]
```

Kontrak lintas modul (`src/kernel/kontrak/`): `PenyediaPosker`
(akses ← sdm_payroll), `PenyediaModul`, `KunciAtomik`,
`PerekamRekonsiliasi` (rawat_inap ← pelayanan), `GerbangKunjungan`
(pendaftaran ← apotek). Penyedia mendaftar via
`#[singleton(as = dyn Kontrak)]`; dijaga `batas_framework`
(kernel/`domain/` dilarang menyebut `laravel`).

## 4. Alur klinis end-to-end

```mermaid
flowchart TD
    P[pasien: registrasi + nomor RM<br/>verifikasi · riwayat · TTD persetujuan] --> D[pendaftaran: simpan kunjungan<br/>nomor register + antrean terkunci per poli+tanggal]
    D --> ANTRI[monitor antrean / anjungan / online]
    ANTRI --> Y[pelayanan: mesin status kunjungan<br/>perawat SO → dokter/bidan SOAP]
    Y --> IS[ICD · tindakan · diet · odontogram · resep]
    Y --> CPPT[CPPT · penilaian · triase IGD · bedah · obstetri<br/>visite · surat · audit bundle]
    IS --> LAB[penunjang: lab / radiologi / gizi]
    IS --> APO[apotek: resep → gerbang keselamatan 8 aturan<br/>→ faktur prabayar · potong stok FEFO]
    LAB --> FIN[pendaftaran_finalisasi<br/>gerbang keselamatan kunjungan]
    APO --> FIN
    FIN --> TAG[kasir: tagihan per kunjungan final<br/>billing gabungan rawat inap · deposit · VA · piutang]
    TAG --> BAYAR[kasir_bayar → tutup kas harian]
    TAG --> SEP[bridging: SEP/VClaim → INA-CBG grouping<br/>→ berkas klaim JKN · Satu Sehat · Kemenkes]
    FIN --> LAP[laporan: SIRS RL1–RL5 · indikator BOR/ALOS/TOI/BTO]
```

Jalur samping: `pelayanan_rujukan` → event `RujukanPelayananDikirim` →
pendengar `bridging` → PCare. Perubahan tahap antrean → event
`AntrianPelayananDiperbarui` → PCare. Rawat inap: admisi ↔ tempat tidur ↔
mutasi ↔ tarif kamar, rekonsiliasi obat tiga titik via kontrak.

## 5. Rute dan frontend

`src/routes/web.rs` merangkai `routes()` tiap modul (akses, master, pasien,
sdm_payroll, gudang, akuntansi, pendaftaran, rawat_inap, pelayanan,
penunjang, apotek, layanan_khusus, program_kesehatan, kasir, bridging,
laporan) + alias `/up`. Frontend: halaman Inertia per modul di
`resources/js/pages/` (Fase 5, F5-01…F5-10 masih `Berjalan`, uji peramban
pemilik pending). Prop bersama Inertia (`akses`): `auth`, `fasilitas`,
`web_setting`, `flash` — kredensial BPJS **tidak** dibagikan (R-02).

## 6. Inventaris modul (dari `src/modul.rs`)

| # | Modul | Proses | Tabel | Isi inti |
|---|---|---|---|---|
| 1 | akses | 11 | 11 | login, RBAC posker→peran→izin, CSRF, kontrak Inertia, kunci API gudang |
| 2 | pengaturan | 6 | 8 | identitas, toggle layanan luar, kredensial, gudang utama, logo |
| 3 | master | 4 | ±67 | data umum, asuransi+bank, poli, data medis (Uji) |
| 4 | pasien | 6 | 2 | registrasi, verifikasi, riwayat, wilayah, TTD |
| 5 | sdm_payroll | 9 | 19 | pegawai, dokter+jadwal, perawat, lisensi, payroll PPh 21, residensi, penelitian |
| 6 | gudang | 12 | 29 | barang, harga, pembelian, FEFO/BHP, opname, aset, permintaan antar klinik |
| 7 | akuntansi | 1 | 3 | jurnal umum seimbang + bagan akun |
| 8 | pendaftaran | 6 | 9 | kunjungan, papan, monitor, finalisasi, anjungan, online |
| 9 | rawat_inap | 5 | 8 | admisi, tempat tidur, mutasi, tarif kamar, rekonsiliasi |
| 10 | pelayanan | 16 | 40 | status, SO, SOAP dokter/bidan, CPPT, triase, bedah, obstetri, surat, rujukan, visite, audit |
| 11 | penunjang | 9 | 13 | lab order/status/hasil/parameter, radiologi, gizi |
| 12 | apotek | 7 | 14 | resep, gerbang keselamatan, faktur FEFO, stok, depo, monitor |
| 13 | layanan_khusus | 10 | 11 | ICU/HD, CSSD, bank darah, jenazah, ambulans, laundry, radioterapi, visum, transplantasi |
| 14 | program_kesehatan | 7 | 11 | KIA, KB, imunisasi, kesling, surveilans, SPM, PIS-PK |
| 15 | kasir | 8 | 12 | daftar, bayar, tagihan, billing, piutang, deposit, VA, tutup |
| 16 | bridging | 8 | 10 | SEP, VClaim HMAC, jejak, kunjungan, Satu Sehat, Kemenkes, INA-CBG, klaim |
| 17 | laporan | 3 | 3 | SIRS RL1–5, indikator hunian, katalog RL |

## 7. Kenapa GitDiagram tidak menyeluruh di proyek ini

GitDiagram (`gitdiagram.com`) membangkitkan diagram arsitektur dengan LLM
dari ringkasan repo — cocok untuk repo kecil/umum, tapi di sini:

1. **Skala**: 919 berkas tracked, ±51 ribu baris Rust di `src/` saja,
   221 migrasi — jauh melewati konteks ringkasnya; modul kecil
   (akuntansi 1 proses, laporan 3 proses) tenggelam atau hilang.
2. **Struktur Rust tak lazim**: lapisan `domain/models/actions/handlers`
   di dalam tiap modul, `kernel` murni tanpa framework, `adaptor` tipis —
   LLM generik menggambarkannya sebagai folder biasa, invariant
   `batas_modul`/`batas_framework` tak terlihat.
3. **Arah dependensi adalah aturan ditegakkan test**, bukan konvensi
   folder: urutan `DAFTAR` di `modul.rs`, kepemilikan tabel per modul,
   aliran balik hanya lewat event/kontrak. Tak ada di kode yang terbaca
   sebagai "gambar" oleh pembangkit diagram umum.
4. **Repo lokal vs publik**: GitDiagram bekerja dari URL GitHub;
   `medisarva-v2` belum tentu terpublikasi penuh (push pertama
   `v0.1.0-alpha.1` ke `snupod/Medical` per #017), dan versi terbarunya
   adalah kondisi kerja lokal.
5. **Frontend Fase 5 masih berjalan** — diagram LLM cenderung memakai
   struktur lama/generik, bukan halaman Inertia yang baru ditulis.

Diagram di berkas ini diturunkan dari `modul.rs` + `TUGAS.md`, jadi
selalu bisa diaudit ulang terhadap kode.
