/**
 * bangun.cjs — membangun koleksi Postman medisarva-v2 dari peta rute di src/routes dan
 * src/modules. Jalankan `node bangun.cjs`; hasilnya medisarva-v2.postman_collection.json
 * di folder ini. Perbarui daftar rute di bawah setiap kali rute modul berubah.
 */
const fs = require('fs');
const path = require('path');

const BASE = '{{base_url}}';

// Satu permintaan: [method, path, deskripsi, opsi].
// Opsi: { kunci: kirim Bearer {{gudang_api_key}}; murni: tanpa X-Inertia; body: JSON mentah }.
const R = (method, path, description, o = {}) => ({ method, path, description, o });

// Folder: nama, deskripsi, isi (permintaan atau folder lagi).
const F = (name, description, item) => ({ name, description, item });

function itemOf(r) {
    const halaman = r.method === 'GET' && !r.path.startsWith('/api') && !r.o.murni;
    let header = halaman ? [{ key: 'X-Inertia', value: 'true' }] : [];
    if (r.o.kunci) header = header.concat([{ key: 'Authorization', value: 'Bearer {{gudang_api_key}}' }]);
    const request = {
        method: r.method,
        header,
        url: `${BASE}${r.path}`,
        description: r.description,
    };
    if (r.o.body) {
        request.header = header.concat([{ key: 'Content-Type', value: 'application/json' }]);
        request.body = { mode: 'raw', raw: r.o.body, options: { raw: { language: 'json' } } };
    }
    return { name: `${r.method} ${r.path}`, request };
}

function rakit(entries) {
    return entries.map((e) => (e.item ? { name: e.name, description: e.description, item: rakit(e.item) } : itemOf(e)));
}

// ---------------------------------------------------------------------------
// 01 · Autentikasi
// ---------------------------------------------------------------------------
const autentikasi = F(
    '01 · Autentikasi',
    'Login, logout, sandi, dan verifikasi email (modul `akses`). Semua memakai sesi cookie. ' +
        'POST /login memakai field `login` (email ATAU username) dan `password`; throttle 5 percobaan gagal per menit per identitas+IP.',
    [
        R(
            'GET',
            '/sanctum/csrf-cookie',
            'Segarkan cookie XSRF-TOKEN. Jalankan ini lebih dulu (atau GET /login) sebelum request lain; skrip tingkat koleksi otomatis mengirim header X-XSRF-TOKEN dari cookie.',
            { murni: true },
        ),
        R('GET', '/dashboard', 'Dasbor sementara setelah login (tujuan redirect intended).'),
        R('GET', '/login', 'Halaman login (tamu).'),
        R(
            'POST',
            '/login',
            'Masuk dengan email atau username. Sukses menyetel cookie sesi dan redirect ke /dashboard.',
            { body: '{\n  "login": "{{username}}",\n  "password": "{{password}}"\n}' },
        ),
        R('GET', '/forgot-password', 'Halaman lupa sandi (tamu).'),
        R(
            'POST',
            '/forgot-password',
            'Kirim tautan atur ulang sandi. Balasan selalu netral; tunda 60 detik antar permintaan alamat sama.',
        ),
        R('GET', '/reset-password/{token}', 'Halaman atur ulang sandi dari tautan surel (tamu).'),
        R('POST', '/reset-password', 'Atur ulang sandi lewat tautan (token, email, sandi baru, konfirmasi).'),
        R('GET', '/verify-email', 'Halaman verifikasi email (harus login).'),
        R('POST', '/email/verification-notification', 'Kirim ulang tautan verifikasi; throttle 6/menit.'),
        R('GET', '/verify-email/{id}/{hash}', 'Verifikasi email lewat tautan bertanda tangan; throttle.'),
        R('GET', '/confirm-password', 'Halaman konfirmasi sandi (harus login).'),
        R('POST', '/confirm-password', 'Konfirmasi sandi sebelum aksi sensitif; throttle.'),
        R('POST', '/logout', 'Keluar dan hapus sesi.'),
    ],
);

// ---------------------------------------------------------------------------
// 02 · Pengaturan
// ---------------------------------------------------------------------------
const pengaturan = F(
    '02 · Pengaturan',
    'Identitas aplikasi, tombol alih layanan luar, kredensial BPJS/Satu Sehat, dan gudang utama. ' +
        'Seluruhnya di /api/web-settings, diautentikasi sesi + CSRF (R-03), terdaftar pada grup web.',
    [
        R(
            'POST',
            '/api/web-settings/update',
            'Perbarui identitas aplikasi (nama, kode klinik, grup klinik, dan seterusnya).',
        ),
        R(
            'POST',
            '/api/web-settings/toggle',
            'Alihkan penanda layanan luar beserta ikutannya. Field `toggle_type`; hanya tiga nilai yang diterima — nilai lain dijawab 422 (R-15).',
        ),
        R('GET', '/api/web-settings/toggle-states', 'Baca keadaan penanda layanan luar.'),
        R('GET', '/api/web-settings/show', 'Baca kredensial BPJS dan Satu Sehat.'),
        R('POST', '/api/web-settings/set-bpjs', 'Simpan kredensial BPJS.'),
        R('POST', '/api/web-settings/set-satusehat', 'Simpan kredensial Satu Sehat.'),
        R('POST', '/api/web-settings/set-active-gudang', 'Pilih database gudang utama yang aktif.'),
        R('POST', '/api/web-settings/reset-active-gudang', 'Atur ulang pilihan gudang utama aktif.'),
    ],
);

// ---------------------------------------------------------------------------
// 03 · Master
// ---------------------------------------------------------------------------
const master = F(
    '03 · Master',
    'Data induk (modul `master`): data umum, asuransi, dan poli. Seluruhnya diautentikasi sesi; ' +
        'pengubahan butuh izin master_data terkait.',
    [
        F('Data umum (/datamaster/umum)', 'CRUD data umum satu kolom: golongan darah dan pendidikan.', [
            R('GET', '/datamaster/umum/golongan-darah', 'Daftar golongan darah.'),
            R('POST', '/datamaster/umum/golongan-darah', 'Tambah golongan darah.'),
            R('PUT', '/datamaster/umum/golongan-darah/{id}', 'Ubah golongan darah.'),
            R('DELETE', '/datamaster/umum/golongan-darah/{id}', 'Hapus golongan darah.'),
            R('GET', '/datamaster/umum/pendidikan', 'Daftar pendidikan.'),
            R('POST', '/datamaster/umum/pendidikan', 'Tambah pendidikan.'),
            R('PUT', '/datamaster/umum/pendidikan/{id}', 'Ubah pendidikan.'),
            R('DELETE', '/datamaster/umum/pendidikan/{id}', 'Hapus pendidikan.'),
        ]),
        F('Asuransi (/datamaster/umum/asuransi)', 'CRUD asuransi beserta relasi banknya.', [
            R('GET', '/datamaster/umum/asuransi', 'Daftar asuransi.'),
            R('POST', '/datamaster/umum/asuransi', 'Tambah asuransi.'),
            R('PUT', '/datamaster/umum/asuransi/{id}', 'Ubah asuransi.'),
            R('DELETE', '/datamaster/umum/asuransi/{id}', 'Hapus asuransi.'),
        ]),
        F('Poli (/datamaster/medis/poli)', 'CRUD poli layanan medis berpaginasi.', [
            R('GET', '/datamaster/medis/poli', 'Daftar poli (berpaginasi, dengan pencarian).'),
            R('POST', '/datamaster/medis/poli', 'Tambah poli.'),
            R('PUT', '/datamaster/medis/poli/{id}', 'Ubah poli.'),
            R('DELETE', '/datamaster/medis/poli/{id}', 'Hapus poli.'),
        ]),
    ],
);

// ---------------------------------------------------------------------------
// 04 · Pasien
// ---------------------------------------------------------------------------
const pasien = F(
    '04 · Pasien',
    'Data pasien (modul `pasien`): daftar, registrasi, verifikasi, riwayat, wilayah, dan persetujuan. ' +
        'Diautentikasi sesi; izin mengikuti rute lama.',
    [
        R('GET', '/pasien', 'Halaman daftar pasien: saringan, statistik langsung, dan data induk (revisi R-19).'),
        R(
            'GET',
            '/pasien/singkron',
            'Segarkan halaman dengan pesan yang sama; cache tidak lagi menyimpan statistik (R-19).',
        ),
        R('GET', '/pasien/riwayat/{no_rm}', 'Halaman riwayat pasien; maksimum 500 entri terbaru (R-22).'),
        R('GET', '/pasien/kabupaten/{id}', 'Dropdown kabupaten untuk wilayah berantai.'),
        R('GET', '/pasien/kecamatan/{id}', 'Dropdown kecamatan untuk wilayah berantai.'),
        R('GET', '/pasien/desa/{id}', 'Dropdown desa untuk wilayah berantai.'),
        R(
            'POST',
            '/pasien/store',
            'Daftarkan pasien baru; nomor rekam medis dibuat dalam kunci atomik (R-20), pasien sudah ada hanya memperbarui data form (R-21).',
        ),
        R(
            'POST',
            '/pasien/verifikasi',
            'Lengkapi data pasien dan tetapkan status verifikasi. Foto profil gambar ≤ 2 MB, nama berkas dari server (R-23).',
        ),
        R('POST', '/api/pasien/get-patient-data-pdf', 'Data persetujuan untuk PDF tanda tangan (izin pasien.view).'),
        R('POST', '/api/pasien/save-pdf-to-server', 'Simpan PDF tanda tangan persetujuan (izin pasien.update).'),
        R('POST', '/api/pasien/update-gen-const', 'Tandai persetujuan umum (gen_const) pasien (izin pasien.update).'),
    ],
);

// ---------------------------------------------------------------------------
// 05 · SDM & Payroll
// ---------------------------------------------------------------------------
const sdm = F(
    '05 · SDM & Payroll',
    'Pegawai, jadwal, kehadiran, cuti, penggajian, residensi, dan penelitian (modul `sdm_payroll`). ' +
        'Diautentikasi sesi; izin sdm.* per kelompok.',
    [
        F('Halaman (izin sdm.view)', 'Halaman Inertia modul SDM.', [
            R('GET', '/sdm/staff', 'Halaman staff.'),
            R('GET', '/sdm/dokter', 'Halaman dokter.'),
            R('GET', '/sdm/perawat', 'Halaman perawat.'),
            R('GET', '/sdm/lisensi', 'Halaman lisensi tenaga medis.'),
            R('GET', '/sdm/payroll', 'Halaman payroll (izin sdm.view saja, seperti lama).'),
        ]),
        F('Staff', 'Kelola staff (izin sdm.staff). Akun pengguna dan baris pegawai dibuat satu transaksi.', [
            R('POST', '/sdm/staff', 'Tambah staff (sandi awal tanggal lahir).'),
            R('POST', '/sdm/staff/{id}', 'Ubah staff; sandi tidak diatur ulang saat ubah (R-25).'),
            R('DELETE', '/sdm/staff/{id}', 'Hapus staff.'),
        ]),
        F('Dokter', 'Kelola dokter dan jadwal praktik (izin sdm.dokter).', [
            R('POST', '/sdm/dokter', 'Tambah dokter.'),
            R('POST', '/sdm/dokter/{id}', 'Ubah dokter.'),
            R('DELETE', '/sdm/dokter/{id}', 'Hapus dokter.'),
            R('POST', '/sdm/dokter/verifikasi', 'Verifikasi dokter.'),
            R('POST', '/sdm/dokter/jadwal', 'Simpan jadwal praktik dalam satu transaksi (R-29).'),
            R('DELETE', '/sdm/dokter/jadwal', 'Hapus jadwal praktik.'),
        ]),
        F('Perawat', 'Kelola perawat (izin sdm.perawat).', [
            R('POST', '/sdm/perawat', 'Tambah perawat; tautan akun ikut tersimpan (R-25).'),
            R('POST', '/sdm/perawat/{id}', 'Ubah perawat.'),
            R('DELETE', '/sdm/perawat/{id}', 'Hapus perawat.'),
            R(
                'POST',
                '/sdm/perawat/verifikasi',
                'Verifikasi perawat (langsung status 2, mengikuti perilaku lama — R-30).',
            ),
        ]),
        F('Lisensi', 'Lisensi tenaga medis (izin sdm.lisensi).', [
            R('POST', '/sdm/lisensi', 'Catat lisensi; nomor yang bentrok ditolak pada field `nomor` (R-31).'),
        ]),
        F('Payroll', 'Pegajian gaji, kehadiran, cuti, rekonsiliasi, dan penutupan periode (izin sdm.payroll).', [
            R(
                'POST',
                '/sdm/payroll',
                'Simpan pegajian gaji; periode terkunci (harga_lock) ditolak pada field periode_id (R-33).',
            ),
            R('POST', '/sdm/payroll/absensi', 'Catat absensi; pelanggaran aturan tetap 500 dengan pesan lama (R-33).'),
            R('POST', '/sdm/payroll/cuti', 'Ajukan cuti.'),
            R('POST', '/sdm/payroll/cuti/{id}/verifikasi', 'Verifikasi cuti.'),
            R('POST', '/sdm/payroll/rekonsiliasi', 'Rekonsiliasi pegajian.'),
            R('POST', '/sdm/payroll/{id}/tutup', 'Tutup periode payroll.'),
        ]),
        F(
            'Pemetaan subspesialis',
            'Pemetaan dokter ke subspesialis; URL di /datamaster/medis tapi milik modul sdm_payroll (R-32).',
            [
                R('GET', '/datamaster/medis/subspesialis-mapping', 'Halaman pemetaan (izin master_data.view).'),
                R('POST', '/datamaster/medis/subspesialis-mapping/pasang', 'Pasang pemetaan (izin master_data.medis).'),
                R('DELETE', '/datamaster/medis/subspesialis-mapping/lepas', 'Lepas pemetaan (izin master_data.medis).'),
            ],
        ),
        F('Residensi', 'Jadwal residen dan logbook (modul residensi aktif).', [
            R('GET', '/residensi', 'Halaman residensi (izin residensi.view).'),
            R('POST', '/residensi', 'Simpan jadwal residen (izin residensi.create); jadwal bentrok tidak menulis.'),
            R('POST', '/residensi/logbook/{id}/verifikasi', 'Sahkan logbook (izin residensi.verifikasi).'),
        ]),
        F('Penelitian', 'Usulan penelitian dan alur statusnya (modul penelitian aktif).', [
            R('GET', '/penelitian', 'Halaman penelitian (izin penelitian.view).'),
            R('POST', '/penelitian', 'Simpan usulan (izin penelitian.create).'),
            R('POST', '/penelitian/{id}/status', 'Ubah status usulan (izin penelitian.create).'),
        ]),
    ],
);

// ---------------------------------------------------------------------------
// 06 · Gudang
// ---------------------------------------------------------------------------
const gudangHalaman = [
    R('GET', '/gudang/stok-barang', 'Halaman stok barang.'),
    R('GET', '/gudang/stok-inventaris', 'Halaman stok inventaris.'),
    R('GET', '/gudang/stok-obat-klinik', 'Halaman stok obat klinik.'),
    R('GET', '/gudang/stok-inventaris-klinik', 'Halaman stok inventaris klinik.'),
    R('GET', '/gudang/permintaan-barang', 'Halaman permintaan barang.'),
    R('GET', '/gudang/daftar-permintaan-barang', 'Halaman daftar permintaan barang.'),
    R('GET', '/gudang/data-barang-keluar', 'Halaman data barang keluar.'),
    R('GET', '/gudang/pengeluaran-barang', 'Halaman pengeluaran barang.'),
    R('GET', '/gudang/barang', 'Halaman barang gudang.'),
    R('GET', '/gudang/barang/{id}/mutasi', 'Halaman mutasi satu barang.'),
    R('GET', '/gudang/opname', 'Halaman stok opname.'),
    R('GET', '/gudang/opname/{id}', 'Detail stok opname.'),
];
const gudang = F(
    '06 · Gudang',
    'Gudang dan klinik (modul `gudang`): stok empat tabel, permintaan antar klinik, pembelian, ' +
        'pengeluaran, opname, aset, dan endpoint kunci API gudang utama. Halaman dan API sesi dijaga ' +
        'modul gudang aktif; endpoint kunci API dijaga `akses::kunci_api_gudang` (R-05). Status `Uji` di TUGAS.md.',
    [
        F('Halaman (izin lihat)', 'Halaman Inertia gudang; cukup izin lihat.', gudangHalaman),
        F('Penyesuaian stok (izin gudang.opname)', 'Koreksi empat tabel stok.', [
            R('POST', '/gudang/stok-barang/penyesuaian', 'Penyesuaian stok barang.'),
            R('POST', '/gudang/stok-inventaris/penyesuaian', 'Penyesuaian stok inventaris.'),
            R('POST', '/gudang/stok-obat-klinik/penyesuaian', 'Penyesuaian stok obat klinik.'),
            R('POST', '/gudang/stok-inventaris-klinik/penyesuaian', 'Penyesuaian stok inventaris klinik.'),
        ]),
        F('Permintaan (izin gudang.permintaan)', 'Permintaan barang antar klinik.', [
            R('POST', '/gudang/permintaan-barang', 'Simpan permintaan barang.'),
            R('POST', '/gudang/daftar-permintaan-barang/konfirmasi', 'Konfirmasi daftar permintaan.'),
            R(
                'GET',
                '/gudang/permintaan-barang/{kode}/cetak',
                'Halaman cetak faktur pengiriman A4 landscape (window.print; #030).',
            ),
            R('GET', '/api/gudang/aliran', 'Aliran SSE notifikasi permintaan barang gudang (stream abadi; #030).', {
                murni: true,
            }),
        ]),
        F('Pengeluaran (izin gudang.pengiriman)', 'Retur dan pengeluaran barang.', [
            R('POST', '/gudang/pengeluaran-barang', 'Simpan pengeluaran barang.'),
            R('POST', '/gudang/barang/keluarkan', 'Keluarkan BHP dari gudang dengan FEFO.'),
        ]),
        F('Stok opname (izin gudang.opname_final)', 'Buat, finalkan, dan batalkan opname.', [
            R('POST', '/gudang/opname', 'Buat stok opname.'),
            R('POST', '/gudang/opname/{id}/final', 'Finalkan opname.'),
            R('POST', '/gudang/opname/{id}/batal', 'Batalkan opname.'),
        ]),
        F('Barang gudang (izin gudang.barang)', 'Daftar barang dan kode otomatisnya.', [
            R('POST', '/gudang/barang', 'Tambah barang gudang.'),
            R('PUT', '/gudang/barang/{id}', 'Ubah barang gudang.'),
        ]),
        F('Pembelian (izin gudang.penerimaan untuk simpan)', 'Halaman dan penyimpanan pembelian.', [
            R('GET', '/pembelian', 'Halaman pembelian.'),
            R('POST', '/pembelian/add', 'Simpan pembelian beserta stok dan harga jual hasilnya.'),
            R(
                'GET',
                '/pembelian/{nomor_faktur}/cetak',
                'Halaman cetak faktur pembelian A4 portrait (window.print; #030).',
            ),
        ]),
        F(
            'Datamaster gudang (izin master_data.view / barang)',
            'Satuan, kategori, supplier, harga jual, dan daftar barang.',
            [
                R('GET', '/datamaster/gudang/satuan-barang', 'Daftar satuan.'),
                R('POST', '/datamaster/gudang/satuan-barang', 'Tambah satuan.'),
                R('PUT', '/datamaster/gudang/satuan-barang/{id}', 'Ubah satuan.'),
                R('DELETE', '/datamaster/gudang/satuan-barang/{id}', 'Hapus satuan.'),
                R('GET', '/datamaster/gudang/kategori-barang', 'Daftar kategori.'),
                R('POST', '/datamaster/gudang/kategori-barang', 'Tambah kategori.'),
                R('PUT', '/datamaster/gudang/kategori-barang/{id}', 'Ubah kategori.'),
                R('DELETE', '/datamaster/gudang/kategori-barang/{id}', 'Hapus kategori.'),
                R('GET', '/datamaster/gudang/supplier', 'Daftar supplier.'),
                R('POST', '/datamaster/gudang/supplier', 'Tambah supplier.'),
                R('PUT', '/datamaster/gudang/supplier/{id}', 'Ubah supplier.'),
                R('DELETE', '/datamaster/gudang/supplier/{id}', 'Hapus supplier.'),
                R('GET', '/datamaster/gudang/daftar-harga-jual', 'Daftar harga jual utama.'),
                R('POST', '/datamaster/gudang/daftar-harga-jual', 'Simpan harga jual utama.'),
                R('PUT', '/datamaster/gudang/daftar-harga-jual/{id}', 'Ubah harga jual utama.'),
                R('DELETE', '/datamaster/gudang/daftar-harga-jual/{id}', 'Hapus harga jual utama.'),
                R('GET', '/datamaster/gudang/daftar-harga-jual-klinik', 'Daftar harga jual klinik.'),
                R('POST', '/datamaster/gudang/daftar-harga-jual-klinik', 'Simpan harga jual klinik.'),
                R('PUT', '/datamaster/gudang/daftar-harga-jual-klinik/{id}', 'Ubah harga jual klinik.'),
                R('DELETE', '/datamaster/gudang/daftar-harga-jual-klinik/{id}', 'Hapus harga jual klinik.'),
                R('PUT', '/datamaster/gudang/setting-harga-jual-utama/{id}', 'Ubah pengaturan harga jual utama.'),
                R('DELETE', '/datamaster/gudang/setting-harga-jual-utama/{id}', 'Hapus pengaturan harga jual utama.'),
                R('GET', '/datamaster/gudang/daftar-barang', 'Daftar barang.'),
                R('POST', '/datamaster/gudang/daftar-barang', 'Tambah barang.'),
                R('PUT', '/datamaster/gudang/daftar-barang/{id}', 'Ubah barang.'),
                R('DELETE', '/datamaster/gudang/daftar-barang/{id}', 'Hapus barang.'),
            ],
        ),
        F('Aset', 'Aset, pindah lokasi, dan opname fisik (izin inventory.*).', [
            R('GET', '/aset', 'Halaman aset.'),
            R('POST', '/aset', 'Simpan aset (izin inventory.penerimaan).'),
            R('POST', '/aset/{id}/pindah', 'Pindah lokasi aset (izin inventory.opname).'),
            R('POST', '/aset/{id}/opname', 'Opname fisik aset (izin inventory.opname).'),
        ]),
        F(
            'API JSON (sesi)',
            'Endpoint JSON yang dipakai halaman gudang; diautentikasi sesi + CSRF, izin per kelompok seperti halamannya.',
            [
                R('GET', '/api/barang/list', 'Daftar barang untuk dropdown.'),
                R('GET', '/api/setting-harga-jual/get-settings', 'Pengaturan harga jual.'),
                R('GET', '/api/permintaan-barang/get-last-kode', 'Kode permintaan terakhir.'),
                R('GET', '/api/permintaan-barang/get-detail/{kode}', 'Rincian konfirmasi permintaan.'),
                R('GET', '/api/permintaan-barang/{kode}', 'Rincian permintaan.'),
                R('GET', '/api/daftar-permintaan-barang/get-detail/{kode}', 'Rincian daftar permintaan.'),
                R('GET', '/api/daftar-permintaan-barang/get-harga-dasar/{kode}', 'Harga dasar barang.'),
                R('GET', '/api/daftar-permintaan-barang/get-stok/{kode}', 'Stok barang permintaan.'),
                R('GET', '/api/pembelians', 'Daftar pembelian JSON.'),
                R('GET', '/api/pembelian-details', 'Daftar rincian pembelian JSON.'),
                R('POST', '/api/setting-harga-jual', 'Simpan harga jual klinik (izin master_data.barang).'),
                R('POST', '/api/setting-harga-jual-utama', 'Simpan harga jual utama (izin master_data.barang).'),
                R(
                    'POST',
                    '/api/setting-harga-jual/sync-from-utama',
                    'Sinkron harga dari utama (izin master_data.barang).',
                ),
                R('POST', '/api/pembelian/generate-faktur', 'Nomor faktur berikutnya (izin gudang.penerimaan).'),
                R(
                    'POST',
                    '/api/pembelian/generate-inventaris',
                    'Nomor inventaris berikutnya (izin gudang.penerimaan).',
                ),
                R(
                    'POST',
                    '/api/pengeluaran-barang/generate-kode',
                    'Kode pengeluaran berikutnya (izin gudang.pengiriman).',
                ),
                R(
                    'POST',
                    '/api/permintaan-barang/terima-item',
                    'Terima satu item permintaan (izin gudang.permintaan).',
                ),
                R('POST', '/api/permintaan-barang/tolak-item', 'Tolak satu item permintaan (izin gudang.permintaan).'),
                R(
                    'POST',
                    '/api/permintaan-barang/terima-data',
                    'Terima seluruh data permintaan (izin gudang.permintaan).',
                ),
                R(
                    'POST',
                    '/api/permintaan-barang/tolak-data',
                    'Tolak seluruh data permintaan (izin gudang.permintaan).',
                ),
                R(
                    'POST',
                    '/api/permintaan-barang/tolak-data/{id}',
                    'Tolak satu data permintaan (izin gudang.permintaan).',
                ),
                R(
                    'POST',
                    '/api/daftar-permintaan-barang/proses-permintaan',
                    'Proses permintaan di gudang utama (izin gudang.permintaan).',
                ),
                R(
                    'POST',
                    '/api/daftar-permintaan-barang/konfirmasi',
                    'Konfirmasi permintaan lewat API (izin gudang.permintaan).',
                ),
            ],
        ),
        F(
            'API kunci gudang (server-ke-server)',
            'Dijaga `akses::kunci_api_gudang` (R-05): kunci `GUDANG_API_KEY` lewat header Authorization: Bearer (atau X-Gudang-API-Key / X-API-Key), perbandingan waktu-konstan; 500 bila kunci belum dikonfigurasi, 401 bila salah. Tanpa sesi, tanpa CSRF.',
            [
                R('GET', '/api/gudang-utama/stok/{kode}', 'Stok satu barang di gudang utama.', { kunci: true }),
                R('GET', '/api/gudang-utama/info-barang/{kode}', 'Info barang di gudang utama.', { kunci: true }),
                R('GET', '/api/gudang-utama/harga-jual', 'Harga jual gudang utama.', { kunci: true }),
                R('GET', '/api/gudang-utama/daftar-barang', 'Daftar barang gudang utama.', { kunci: true }),
                R('POST', '/api/gudang-utama/sync-stok', 'Sinkron stok dari klinik.', { kunci: true }),
                R('POST', '/api/gudang-utama/update-stok', 'Perbarui stok gudang utama.', { kunci: true }),
                R('POST', '/api/gudang-utama/permintaan-barang', 'Buat permintaan barang ke gudang utama.', {
                    kunci: true,
                }),
                R('POST', '/api/gudang-utama/update-status-permintaan', 'Perbarui status permintaan.', { kunci: true }),
                R('POST', '/api/gudang-klinik/konfirmasi-permintaan', 'Konfirmasi permintaan di sisi klinik.', {
                    kunci: true,
                }),
                R('POST', '/api/gudang-klinik/proses-permintaan-klinik', 'Proses permintaan di sisi klinik (201).', {
                    kunci: true,
                }),
            ],
        ),
    ],
);

// ---------------------------------------------------------------------------
// 07 · Akuntansi
// ---------------------------------------------------------------------------
const akuntansi = F('07 · Akuntansi', 'Jurnal umum dan bagan akun (modul `akuntansi`). Status `Uji` di TUGAS.md.', [
    R('GET', '/akuntansi/jurnal', 'Halaman jurnal umum.'),
    R('POST', '/akuntansi/jurnal', 'Simpan jurnal; harus seimbang menurut bagan akun.'),
]);

// ---------------------------------------------------------------------------
// 08 · Pendaftaran & Antrean
// ---------------------------------------------------------------------------
const pendaftaran = F(
    '08 · Pendaftaran & Antrean',
    'Kunjungan, loket, antrean monitor, anjungan mandiri, dan pendaftaran online (modul `pendaftaran`). ' +
        'Nomor antrean dikunci per poli+tanggal. Status `Uji` di TUGAS.md.',
    [
        F('Halaman', 'Halaman Inertia pendaftaran dan kelola loket.', [
            R('GET', '/pendaftaran', 'Halaman pendaftaran (izin pendaftaran.view).'),
            R('GET', '/loket', 'Halaman kelola loket monitor (izin master_data.umum).'),
            R('POST', '/loket', 'Tambah loket (izin master_data.umum).'),
            R('PUT', '/loket/{id}', 'Ubah loket (izin master_data.umum).'),
            R('DELETE', '/loket/{id}', 'Nonaktifkan loket (izin master_data.umum).'),
        ]),
        F('API pendaftaran (sesi)', 'Papan kunjungan, simpan, hadir, ubah dokter, batal, dan finalisasi.', [
            R('GET', '/api/pendaftaran/data', 'Data papan kunjungan harian.'),
            R(
                'POST',
                '/api/pendaftaran',
                'Simpan kunjungan baru dengan nomor register dan antrean terkunci per poli+tanggal.',
            ),
            R('POST', '/api/pendaftaran/hadir', 'Tandai pasien hadir.'),
            R('POST', '/api/pendaftaran/dokter/update', 'Ubah dokter kunjungan.'),
            R('POST', '/api/pendaftaran/batal', 'Batalkan kunjungan (event PendaftaranDibatalkan).'),
            R(
                'GET',
                '/api/pendaftaran/{pendaftaran}/periksa-final',
                'Pemeriksaan sebelum finalisasi (izin pelayanan.kunjungan_final).',
            ),
            R('POST', '/api/pendaftaran/{pendaftaran}/final', 'Finalisasi kunjungan (izin pelayanan.kunjungan_final).'),
            R(
                'POST',
                '/api/pendaftaran/{pendaftaran}/batal-final',
                'Batal final — gerbang keselamatan (izin pelayanan.kunjungan_batal_final).',
            ),
        ]),
        F('Data induk form (/api/master)', 'Dropdown untuk form pendaftaran; diautentikasi sesi.', [
            R('GET', '/api/master/pasien', 'Daftar pasien.'),
            R('GET', '/api/master/poli', 'Daftar poli.'),
            R('GET', '/api/master/penjamin', 'Daftar penjamin.'),
            R('GET', '/api/master/hari', 'Daftar hari praktik.'),
            R('GET', '/api/master/pasien/search', 'Cari pasien.'),
            R('POST', '/api/master/dokter/by-poli', 'Dokter yang praktik pada poli (dan hari).'),
        ]),
        F('Antrean monitor', 'Papan data antrean dan layar tampilan; panggil/panggil ulang per izin.', [
            R('GET', '/api/antrian/data', 'Data antrean (sesi).'),
            R('GET', '/api/antrian/stats', 'Statistik antrean (sesi).'),
            R('POST', '/api/antrian/panggil', 'Panggil antrean (izin pendaftaran.view).'),
            R(
                'POST',
                '/api/antrian/panggil-ulang',
                'Panggil ulang lewat cache force_announce_antrian (izin pendaftaran.view).',
            ),
            R('POST', '/api/antrian/reset-daily', 'Reset harian antrean (izin pendaftaran.update).'),
            R(
                'GET',
                '/monitor/{kategori}',
                'Layar tampilan monitor per kategori — publik tanpa login (murni halaman).',
            ),
        ]),
        F('Anjungan mandiri', 'Kiosk check-in dan panggilan (izin pasien.view; setting izin settings.update).', [
            R('GET', '/anjungan', 'Halaman anjungan.'),
            R('POST', '/anjungan', 'Simpan kunjungan dari anjungan.'),
            R('POST', '/anjungan/checkin', 'Check-in pasien.'),
            R('POST', '/anjungan/berikutnya', 'Panggil antrean berikutnya.'),
            R('GET', '/anjungan/{id}/posisi', 'Posisi antrean satu kunjungan.'),
            R('POST', '/anjungan/{id}/panggil', 'Panggil kunjungan.'),
            R('POST', '/anjungan/{id}/batal', 'Batalkan kunjungan.'),
            R('POST', '/anjungan/{id}/selesai', 'Selesaikan kunjungan.'),
            R('POST', '/anjungan/setting', 'Atur setting anjungan (izin settings.update).'),
        ]),
        F('Pendaftaran online (publik)', 'Tanpa login, batas laju 30 permintaan/menit seperti lama.', [
            R('GET', '/pendaftaran-online', 'Halaman pendaftaran online.'),
            R(
                'POST',
                '/pendaftaran-online/ambil-antrian',
                'Ambil nomor antrean. Cetak nomor antrean kini via halaman cetak (#030).',
            ),
            R('POST', '/pendaftaran-online/add', 'Daftarkan pasien baru dari online.'),
            R(
                'GET',
                '/pendaftaran-online/cetak-antrian?nomor_antrian={nomor}&poli_nama={poli}&tanggal={tanggal}',
                'Halaman cetak nomor antrean 80x100mm (publik; parameter seperti lama; #030).',
            ),
        ]),
    ],
);

// ---------------------------------------------------------------------------
// 09 · Rawat Inap
// ---------------------------------------------------------------------------
const rawatInap = F(
    '09 · Rawat Inap',
    'Admisi, tempat tidur, mutasi, rekonsiliasi obat, dan tarif kamar (modul `rawat_inap`). ' +
        'Seluruhnya di belakang modul aktif rawat_inap. Status `Uji` di TUGAS.md.',
    [
        F('Tempat tidur', 'Papan tempat tidur kosong dan penugasan atomik.', [
            R('GET', '/rawat-inap/tempat-tidur', 'Papan tempat tidur (izin rawat_inap.view).'),
            R(
                'POST',
                '/rawat-inap/tempat-tidur/kohirkan',
                'Kohirkan permintaan tempat tidur (izin rawat_inap.planning).',
            ),
            R('POST', '/rawat-inap/tempat-tidur/lepas', 'Lepaskan tempat tidur (izin rawat_inap.mutasi).'),
        ]),
        F('Admisi', 'Admisi dan pemulangan.', [
            R('GET', '/rawat-inap/admisi', 'Halaman admisi (izin rawat_inap.view).'),
            R('POST', '/rawat-inap/admisi', 'Simpan admisi — menempati tempat tidur (izin rawat_inap.admisi).'),
            R(
                'POST',
                '/rawat-inap/admisi/{admisi}/pulang',
                'Pulangkan pasien — membebaskan tempat tidur (izin rawat_inap.admisi).',
            ),
            R('POST', '/rawat-inap/admisi/{admisi}/batal-pulang', 'Batalkan pemulangan (izin rawat_inap.admisi).'),
        ]),
        F('Rekonsiliasi obat', 'Layar rekonsiliasi tiga titik (izin rawat_inap.rekonsiliasi).', [
            R('GET', '/rawat-inap/rekonsiliasi', 'Baca rekonsiliasi.'),
            R('POST', '/rawat-inap/rekonsiliasi', 'Simpan rekonsiliasi.'),
        ]),
        F('Mutasi', 'Perpindahan kamar.', [
            R('GET', '/rawat-inap/mutasi', 'Daftar mutasi (izin rawat_inap.view).'),
            R('POST', '/rawat-inap/mutasi', 'Catat mutasi kamar (izin rawat_inap.mutasi).'),
        ]),
        F('Rencana klinis', 'Pembuatan rencana klinis oleh dokter (izin rawat_inap.planning; #030).', [
            R(
                'POST',
                '/rawat-inap/rencana',
                'Simpan rencana klinis: pasien diturunkan dari pendaftaran, status selalu proses.',
            ),
        ]),
        F('Tarif kamar', 'Tarif per pasangan ruang-kelas, idempoten.', [
            R('GET', '/rawat-inap/tarif-kamar', 'Daftar tarif (izin rawat_inap.view).'),
            R('POST', '/rawat-inap/tarif-kamar', 'Simpan tarif (izin rawat_inap.kamar).'),
            R('PUT', '/rawat-inap/tarif-kamar/{id}', 'Ubah tarif (izin rawat_inap.kamar).'),
            R('DELETE', '/rawat-inap/tarif-kamar/{id}', 'Hapus tarif (izin rawat_inap.kamar).'),
        ]),
    ],
);

// ---------------------------------------------------------------------------
// 10 · Pelayanan
// ---------------------------------------------------------------------------
const pelayanan = F(
    '10 · Pelayanan',
    'Alur kunjungan (modul `pelayanan`): SO perawat, SOAP dokter/bidan, rujukan, permintaan, ' +
        'linimasa CPPT, dan visite. Status `Uji` di TUGAS.md.',
    [
        F('Halaman & form (izin pelayanan.view)', 'Dasbor dan halaman pemeriksaan.', [
            R('GET', '/pelayanan', 'Dasbor kunjungan.'),
            R('GET', '/pelayanan/so-perawat', 'Daftar pemeriksaan perawat.'),
            R('GET', '/pelayanan/so-perawat/{norawat}', 'Form pemeriksaan perawat.'),
            R('GET', '/pelayanan/so-perawat/edit/{norawat}', 'Form ubah pemeriksaan perawat.'),
            R('POST', '/pelayanan/so-perawat', 'Simpan pemeriksaan perawat (idempoten).'),
            R('PUT', '/pelayanan/so-perawat/{norawat}', 'Perbarui pemeriksaan perawat.'),
            R('GET', '/pelayanan/soap-dokter', 'Daftar SOAP dokter.'),
            R('GET', '/pelayanan/soap-dokter/{norawat}', 'Form SOAP dokter.'),
            R('GET', '/pelayanan/soap-dokter/edit/{norawat}', 'Form ubah SOAP dokter.'),
            R('GET', '/pelayanan/soap-dokter/konfirmasi/{norawat}', 'Halaman konfirmasi berkas.'),
            R('GET', '/pelayanan/soap-dokter/files/{norawat}', 'Berkas konfirmasi.'),
            R('POST', '/pelayanan/soap-dokter/konfirmasi/{norawat}', 'Simpan konfirmasi berkas.'),
            R('POST', '/pelayanan/soap-dokter', 'Simpan SOAP dokter.'),
            R('PUT', '/pelayanan/soap-dokter/{norawat}', 'Perbarui SOAP dokter.'),
            R('GET', '/pelayanan/soap-bidan', 'Daftar SOAP bidan.'),
            R('GET', '/pelayanan/soap-bidan/{norawat}', 'Form SOAP bidan.'),
            R('GET', '/pelayanan/soap-bidan/edit/{norawat}', 'Form ubah SOAP bidan.'),
            R('GET', '/pelayanan/soap-bidan/konfirmasi/{norawat}', 'Halaman konfirmasi berkas (bidan).'),
            R('GET', '/pelayanan/soap-bidan/files/{norawat}', 'Berkas konfirmasi (bidan).'),
            R('POST', '/pelayanan/soap-bidan/konfirmasi/{norawat}', 'Simpan konfirmasi berkas (bidan).'),
            R('POST', '/pelayanan/soap-bidan', 'Simpan SOAP bidan.'),
            R('PUT', '/pelayanan/soap-bidan/{norawat}', 'Perbarui SOAP bidan.'),
            R('GET', '/pelayanan/permintaan/{norawat}', 'Halaman permintaan penunjang/surat.'),
            R('POST', '/pelayanan/permintaan', 'Simpan permintaan.'),
            R('PUT', '/pelayanan/permintaan/{norawat}', 'Perbarui permintaan.'),
            R('GET', '/pelayanan/soap-dokter/rujukan/{norawat}', 'Halaman rujukan dokter.'),
            R('GET', '/pelayanan/soap-bidan/rujukan/{norawat}', 'Halaman rujukan bidan.'),
            R('GET', '/pelayanan/soap-dokter/permintaan/{norawat}', 'Halaman permintaan (jalur dokter).'),
            R('GET', '/pelayanan/soap-bidan/permintaan/{norawat}', 'Halaman permintaan (jalur bidan).'),
        ]),
        F('API pelayanan (sesi)', 'Hadir, selesai, linimasa CPPT, cetak, dan permintaan lewat API.', [
            R(
                'GET',
                '/api/pelayanan/hadir/{norawat}',
                'Tandai perawat hadir (izin pelayanan.so_perawat; memaksa status_perawat=3).',
            ),
            R(
                'GET',
                '/api/pelayanan/cppt/timeline/{nomor_rm}',
                'Linimasa CPPT dari pasien_histories (izin pelayanan.view).',
            ),
            R('GET', '/api/pelayanan/cetak-data/{norawat}', 'Data cetak kunjungan (izin pelayanan.view).'),
            R('POST', '/api/pelayanan/permintaan/store', 'Simpan permintaan lewat API (izin pelayanan.view).'),
            R('GET', '/api/pelayanan/hadir-dokter/{norawat}', 'Tandai dokter hadir (izin pelayanan.view).'),
            R(
                'POST',
                '/api/pelayanan/selesai-dokter/{norawat}',
                'Selesaikan pemeriksaan dokter (izin pelayanan.soap_dokter).',
            ),
            R('GET', '/api/pelayanan/hadir-bidan/{norawat}', 'Tandai bidan hadir (izin pelayanan.soap_bidan).'),
            R(
                'POST',
                '/api/pelayanan/selesai-bidan/{norawat}',
                'Selesaikan pemeriksaan bidan (izin pelayanan.soap_bidan).',
            ),
            R('POST', '/api/pelayanan/mark-printed/{id}', 'Tandai sudah dicetak (izin pelayanan.view).'),
            R('DELETE', '/api/pelayanan/delete-cetak/{id}', 'Hapus penanda cetak (izin pelayanan.view).'),
        ]),
        F('Rujukan & lain', 'Simpan/perbarui rujukan, batal kunjungan, dan subspesialis poli.', [
            R(
                'DELETE',
                '/pelayanan/api/batal/{norawat}',
                'Batalkan kunjungan dari pelayanan (izin pelayanan.kunjungan_batal_final).',
            ),
            R('POST', '/pelayanan/soap-dokter/rujukan', 'Simpan rujukan dokter (izin pelayanan.soap_dokter).'),
            R(
                'PUT',
                '/pelayanan/soap-dokter/rujukan/{norawat}',
                'Revisi baris detail rujukan dokter (izin pelayanan.soap_dokter).',
            ),
            R('POST', '/pelayanan/soap-bidan/rujukan', 'Simpan rujukan bidan (izin pelayanan.soap_bidan).'),
            R(
                'PUT',
                '/pelayanan/soap-bidan/rujukan/{norawat}',
                'Revisi baris detail rujukan bidan (izin pelayanan.soap_bidan).',
            ),
            R('GET', '/pelayanan/api/get-subspesialis/{id}', 'Subspesialis satu poli.'),
        ]),
        F('Visite', 'Visite dokter rawat inap (modul visite aktif).', [
            R('GET', '/visite', 'Daftar visite (izin visite.view).'),
            R('POST', '/visite', 'Catat visite (izin visite.catat).'),
            R('POST', '/visite/{id}/selesai', 'Selesaikan visite (izin visite.catat).'),
            R('POST', '/visite/{id}/batal', 'Batalkan visite (izin visite.catat).'),
        ]),
    ],
);

// ---------------------------------------------------------------------------
// 11 · Penunjang (Laboratorium, Radiologi, Gizi)
// ---------------------------------------------------------------------------
const penunjang = F(
    '11 · Penunjang (Lab, Radiologi, Gizi)',
    'Laboratorium, radiologi, pesanan makan, dan penimbangan balita (modul `penunjang`). ' +
        'Seluruh grup penunjang berada di belakang modul aktif laboratorium. Status `Uji` di TUGAS.md.',
    [
        F('Laboratorium', 'Order, hasil, dan finalisasi laboratorium.', [
            R('GET', '/pelayanan-penunjang/laboratorium', 'Daftar order lab (izin lab.hasil_view).'),
            R('GET', '/pelayanan-penunjang/laboratorium/{laboratorium}', 'Detail order lab (izin lab.hasil_view).'),
            R(
                'GET',
                '/pelayanan-penunjang/laboratorium-parameter',
                'Parameter diminta satu order (izin lab.hasil_view).',
            ),
            R('GET', '/pelayanan-penunjang/laboratorium/create', 'Form order lab (izin lab.order).'),
            R('POST', '/pelayanan-penunjang/laboratorium', 'Buat order lab dengan nomor unik (izin lab.order).'),
            R(
                'PUT',
                '/pelayanan-penunjang/laboratorium/{laboratorium}/status',
                'Alih status order menurut alur (izin lab.order; pelanggaran 422).',
            ),
            R(
                'POST',
                '/pelayanan-penunjang/laboratorium/{laboratorium}/item/{item}/hasil',
                'Simpan hasil satu parameter (izin lab.hasil_create).',
            ),
            R(
                'POST',
                '/pelayanan-penunjang/laboratorium/{laboratorium}/hasil/{hasil}/final',
                'Finalkan hasil (izin lab.hasil_final).',
            ),
        ]),
        F('Laboratorium master', 'Master parameter dan rentang rujukan.', [
            R('GET', '/pelayanan-penunjang/laboratorium-master', 'Halaman master parameter (izin lab.parameter_view).'),
            R(
                'POST',
                '/pelayanan-penunjang/laboratorium-master/parameter',
                'Simpan parameter (izin lab.parameter_manage).',
            ),
            R(
                'PUT',
                '/pelayanan-penunjang/laboratorium-master/parameter/{parameter}',
                'Ubah parameter (izin lab.parameter_manage).',
            ),
            R(
                'DELETE',
                '/pelayanan-penunjang/laboratorium-master/parameter/{parameter}',
                'Hapus parameter (izin lab.parameter_manage).',
            ),
            R(
                'POST',
                '/pelayanan-penunjang/laboratorium-master/rentang',
                'Simpan rentang rujukan (izin lab.parameter_manage).',
            ),
            R(
                'PUT',
                '/pelayanan-penunjang/laboratorium-master/rentang/{rentang}',
                'Ubah rentang rujukan (izin lab.parameter_manage).',
            ),
            R(
                'DELETE',
                '/pelayanan-penunjang/laboratorium-master/rentang/{rentang}',
                'Hapus rentang rujukan (izin lab.parameter_manage).',
            ),
            R(
                'POST',
                '/pelayanan-penunjang/laboratorium-master/rentang/{rentang}/verifikasi',
                'Verifikasi rentang (izin lab.rentang_verify).',
            ),
            R(
                'DELETE',
                '/pelayanan-penunjang/laboratorium-master/rentang/{rentang}/verifikasi',
                'Cabut verifikasi rentang (izin lab.rentang_verify).',
            ),
        ]),
        F('Radiologi', 'Order radiologi: draf, verifikasi, bacaan, dan pembatalan.', [
            R('GET', '/pelayanan-penunjang/radiologi', 'Daftar order radiologi (izin radiologi.hasil_view).'),
            R(
                'GET',
                '/pelayanan-penunjang/radiologi/{radiologi}',
                'Detail order radiologi (izin radiologi.hasil_view).',
            ),
            R('GET', '/pelayanan-penunjang/radiologi/create', 'Form order radiologi (izin radiologi.order).'),
            R('POST', '/pelayanan-penunjang/radiologi', 'Buat draf order (izin radiologi.order).'),
            R(
                'POST',
                '/pelayanan-penunjang/radiologi/{radiologi}/verifikasi',
                'Verifikasi order; status kehamilan wajib (izin radiologi.verifikasi).',
            ),
            R(
                'POST',
                '/pelayanan-penunjang/radiologi/{radiologi}/baca',
                'Catat bacaan radiolog (izin radiologi.baca).',
            ),
            R(
                'POST',
                '/pelayanan-penunjang/radiologi/{radiologi}/batal',
                'Batalkan order yang belum dibaca (izin radiologi.order_batal).',
            ),
        ]),
        F('Gizi', 'Pesanan makan pasien dan penimbangan balita.', [
            R('GET', '/gizi', 'Halaman pesanan makan (izin master_data.view).'),
            R('POST', '/gizi', 'Catat pesanan makan (izin master_data.view).'),
            R('GET', '/prog/gizi', 'Halaman penimbangan balita (modul gizi aktif, izin gizi.view).'),
            R('POST', '/prog/gizi', 'Catat penimbangan dan hitung status gizi (izin gizi.timbang).'),
            R('POST', '/prog/gizi/acuan', 'Simpan menu acuan (izin gizi.create).'),
        ]),
    ],
);

// ---------------------------------------------------------------------------
// 12 · Apotek & Depo
// ---------------------------------------------------------------------------
const apotek = F(
    '12 · Apotek & Depo',
    'Faktur prabayar, stok, resep, gerbang keselamatan, dan depo farmasi (modul `apotek`). ' +
        'Resep dan depo di belakang modul stok_apotek / depo_farmasi. Status `Uji` di TUGAS.md.',
    [
        F('Apotek', 'Halaman, faktur prabayar, dan stok terbuka BHP.', [
            R('GET', '/apotek', 'Halaman apotek.'),
            R('GET', '/apotek/pasien', 'Cari pasien.'),
            R('POST', '/apotek/add', 'Terbitkan faktur apotek; potongan stok menulis ledger apotek_stok_mutasi.'),
            R('GET', '/apotek/stok-bhp', 'Halaman stok terbuka BHP.'),
            R('POST', '/apotek/stok-terbuka', 'Simpan stok terbuka.'),
            R('PUT', '/apotek/stok-terbuka/{id}', 'Ubah stok terbuka.'),
            R('POST', '/apotek/stok-terbuka/{id}/isi-ulang', 'Isi ulang stok terbuka.'),
            R('DELETE', '/apotek/stok-terbuka/{id}', 'Hapus stok terbuka.'),
            R('GET', '/apotek/copy-resep-viewer', 'Salinan resep viewer.'),
            R('POST', '/apotek/set-active-patient', 'Atur pasien aktif monitor.'),
            R('GET', '/apotek/stok-apotek', 'Halaman stok apotek per batch (modul stok_apotek aktif).'),
            R('POST', '/apotek/stok-apotek', 'Simpan stok apotek (izin apotek.stok_create).'),
        ]),
        F('Resep', 'Resep draf dan gerbang keselamatan (modul stok_apotek aktif).', [
            R('GET', '/apotek/resep', 'Daftar resep (izin apotek.view).'),
            R('GET', '/apotek/resep/{id}', 'Detail resep (izin apotek.view).'),
            R('GET', '/apotek/resep/create', 'Form resep baru (izin apotek.resep_create).'),
            R('POST', '/apotek/resep', 'Simpan resep draf beserta itemnya (izin apotek.resep_create).'),
            R(
                'POST',
                '/apotek/resep/{id}/verifikasi',
                'Verifikasi lewat delapan aturan gerbang keselamatan; bypass teraudit ke apotek_audit_bypass (izin apotek.resep_verify).',
            ),
            R(
                'POST',
                '/apotek/resep/{id}/batal',
                'Batalkan resep dan kembalikan stok dari ledger (izin apotek.resep_batal).',
            ),
        ]),
        F('Depo farmasi', 'Depo, stok depo, dan distribusi (modul depo_farmasi aktif).', [
            R('GET', '/depo', 'Daftar depo (izin depo.view).'),
            R('POST', '/depo', 'Simpan depo (izin depo.kelola).'),
            R('POST', '/depo/{depo_id}/stok', 'Stok depo (izin depo.kelola).'),
            R('POST', '/depo/{depo_id}/distribusi', 'Distribusi depo (izin depo.distribusi).'),
        ]),
        F('API apotek (sesi)', 'Endpoint JSON untuk halaman apotek (R-03).', [
            R('POST', '/api/apotek/kodeFaktur', 'Kode faktur berikutnya.'),
            R('GET', '/api/apotek/BeliBebas', 'Daftar beli bebas.'),
            R('GET', '/api/apotek/KodeFakturBeliBebas', 'Kode faktur beli bebas.'),
            R('POST', '/api/apotek/kodeObat', 'Kode obat berikutnya.'),
            R('POST', '/api/apotek/hargaBebas', 'Harga bebas (handler sama dengan kodeObat).'),
            R('GET', '/api/apotek/print-resep', 'Data cetak resep pasien aktif (A5 via halaman cetak; #030).'),
            R('GET', '/apotek/resep/{id}/cetak', 'Halaman cetak copy resep A5 portrait (window.print; #030).'),
        ]),
    ],
);

// ---------------------------------------------------------------------------
// 13 · Layanan Khusus
// ---------------------------------------------------------------------------
const lk = (nama, path, tambahan = []) =>
    F(nama, `Modul layanan khusus untuk ${nama.toLowerCase()}; di belakang modul aktif terkait.`, [
        R('GET', `/${path}`, `Halaman ${nama.toLowerCase()} (izin lihat).`),
        R('POST', `/${path}`, `Simpan data ${nama.toLowerCase()} (izin kelola).`),
        R('POST', `/${path}/{id}`, `Ubah data ${nama.toLowerCase()} (izin kelola).`),
        R('DELETE', `/${path}/{id}`, `Hapus data ${nama.toLowerCase()} (izin kelola).`),
        ...tambahan,
    ]);

const layananKhusus = F(
    '13 · Layanan Khusus',
    'Ruang ICU/HCU/NICU/HD, CSSD, bank darah, jenazah, ambulans, laundry, radioterapi, visum, dan transplantasi (modul `layanan_khusus`). Status `Uji` di TUGAS.md.',
    [
        F('Ruang', 'Master ruang layanan khusus (modul layanan_khusus).', [
            R('GET', '/layanan-khusus', 'Halaman ruang (izin layanan_khusus.view).'),
            R('POST', '/layanan-khusus', 'Simpan ruang (izin layanan_khusus.kelola).'),
            R('POST', '/layanan-khusus/{id}', 'Ubah ruang (izin layanan_khusus.kelola).'),
            R('DELETE', '/layanan-khusus/{id}', 'Hapus ruang (izin layanan_khusus.kelola).'),
        ]),
        lk('CSSD', 'cssd'),
        F('Bank darah', 'Stok kantong bank darah (modul bank_darah).', [
            R('GET', '/bank-darah', 'Halaman bank darah (izin bank_darah.view).'),
            R('POST', '/bank-darah', 'Simpan kantong (izin bank_darah.kelola).'),
            R('POST', '/bank-darah/{id}', 'Ubah kantong (izin bank_darah.kelola).'),
            R('DELETE', '/bank-darah/{id}', 'Hapus kantong (izin bank_darah.kelola).'),
        ]),
        lk('Jenazah', 'jenazah', [
            R('POST', '/jenazah/{id}/keluar', 'Serah terima jenazah keluar (izin jenazah.kelola).'),
        ]),
        lk('Ambulance', 'ambulance'),
        lk('Laundry', 'laundry'),
        F('ICU', 'Penilaian ICU (modul layanan_khusus aktif).', [
            R('GET', '/icu', 'Halaman ICU.'),
            R('POST', '/icu', 'Simpan penilaian ICU.'),
        ]),
        F('Hemodialisis (HD)', 'Jadwal hemodialisis (modul layanan_khusus aktif).', [
            R('GET', '/hd', 'Halaman HD.'),
            R('POST', '/hd', 'Simpan jadwal HD.'),
            R('POST', '/hd/{id}/selesai', 'Selesaikan sesi HD.'),
            R('POST', '/hd/{id}/batal', 'Batalkan sesi HD.'),
        ]),
        F('Radioterapi', 'Fraksi radioterapi berurutan (modul radioterapi).', [
            R('GET', '/radioterapi', 'Halaman radioterapi (izin radioterapi.view).'),
            R('POST', '/radioterapi', 'Simpan fraksi (izin radioterapi.jadwal).'),
            R('POST', '/radioterapi/{id}/selesai', 'Selesaikan fraksi (izin radioterapi.jadwal).'),
            R('POST', '/radioterapi/{id}/batal', 'Batalkan fraksi (izin radioterapi.jadwal).'),
        ]),
        F('Forensik (visum)', 'Surat visum (modul forensik).', [
            R('GET', '/forensik', 'Halaman visum.'),
            R('POST', '/forensik', 'Susun visum; nomor surat duplikat ditolak dengan pesan jelas.'),
            R('POST', '/forensik/{id}/final', 'Finalkan visum.'),
        ]),
        F('Transplantasi', 'Antrean transplantasi (modul transplantasi).', [
            R('GET', '/transplantasi', 'Halaman transplantasi (izin transplantasi.view).'),
            R('POST', '/transplantasi', 'Simpan pendaftar antrean (izin transplantasi.create).'),
            R('POST', '/transplantasi/cocokkan', 'Pencocokan penerima–donor FIFO (izin transplantasi.create).'),
        ]),
    ],
);

// ---------------------------------------------------------------------------
// 14 · Program Kesehatan
// ---------------------------------------------------------------------------
const programKesehatan = F(
    '14 · Program Kesehatan',
    'KIA, KB, imunisasi, kesehatan lingkungan, surveilans, SPM, dan PIS-PK. Seluruhnya di /prog/* ' +
        'dan di belakang modul masing-masing. Status `Uji` di TUGAS.md.',
    [
        F('KIA', 'Register ibu dan kunjungannya (modul kia).', [
            R('GET', '/prog/kia', 'Halaman register ibu (izin kia.view).'),
            R('POST', '/prog/kia', 'Simpan ibu (izin kia.create).'),
            R('POST', '/prog/kia/{kia_id}/kunjungan', 'Simpan kunjungan ibu (izin kia.create).'),
        ]),
        F('KB', 'Peserta KB dan kontrol ulang (modul kb).', [
            R('GET', '/prog/kb', 'Halaman peserta KB (izin kb.view).'),
            R('POST', '/prog/kb', 'Simpan peserta (izin kb.create).'),
            R('POST', '/prog/kb/{kb_id}/kontrol', 'Simpan kontrol ulang (izin kb.create).'),
        ]),
        F('Imunisasi', 'Riwayat imunisasi dan jadwal IDAI (modul imunisasi).', [
            R('GET', '/prog/imunisasi', 'Halaman imunisasi.'),
            R('POST', '/prog/imunisasi', 'Catat imunisasi; keunikan dosis dijaga database.'),
            R('POST', '/prog/imunisasi/jadwal', 'Simpan jadwal IDAI.'),
        ]),
        F('Kesling', 'Pemeriksaan kesehatan lingkungan (modul kesling).', [
            R('GET', '/prog/kesling', 'Halaman kesling.'),
            R('POST', '/prog/kesling', 'Catat pemeriksaan kesling.'),
        ]),
        F('Surveilans', 'Master penyakit, laporan mingguan, dan peringatan KLB (modul surveilans).', [
            R('GET', '/prog/surveilans', 'Halaman surveilans (izin surveilans.view).'),
            R('GET', '/prog/surveilans/alert', 'Halaman peringatan KLB (izin surveilans.view).'),
            R('POST', '/prog/surveilans', 'Simpan laporan kasus (izin surveilans.create).'),
            R('POST', '/prog/surveilans/penyakit', 'Simpan master penyakit (izin surveilans.create).'),
            R('POST', '/prog/surveilans/lapor', 'Lapor kasus mingguan (izin surveilans.create).'),
        ]),
        F('SPM', 'Capaian SPM idempoten (modul spm).', [
            R('GET', '/prog/spm', 'Halaman SPM (izin spm.view).'),
            R('POST', '/prog/spm', 'Catat capaian SPM (izin spm.susun).'),
        ]),
        F('PIS-PK', 'Keluarga PIS-PK, indikator IKS, dan perhitungannya (modul pis_pk).', [
            R('GET', '/prog/pispk', 'Halaman PIS-PK.'),
            R('POST', '/prog/pispk', 'Simpan keluarga (bentuk pendek).'),
            R('POST', '/prog/pispk/keluarga', 'Simpan keluarga.'),
            R('POST', '/prog/pispk/indikator', 'Simpan dua belas indikator IKS.'),
            R('POST', '/prog/pispk/hitung', 'Hitung IKS.'),
        ]),
    ],
);

// ---------------------------------------------------------------------------
// 15 · Kasir
// ---------------------------------------------------------------------------
const kasir = F(
    '15 · Kasir',
    'Faktur, tagihan, billing rawat inap, piutang, deposit, virtual account, dan tutup kas (modul `kasir`). ' +
        'Status `Uji` di TUGAS.md.',
    [
        F('Kasir & tutup kas', 'Halaman kasir, pembayaran, dan tutup kas harian.', [
            R('GET', '/kasir', 'Halaman daftar transaksi kasir (izin kasir.view).'),
            R('GET', '/kasir/pembayaran/{kode_faktur}', 'Halaman pembayaran satu faktur (izin kasir.view).'),
            R(
                'POST',
                '/kasir/add',
                'Catat pembayaran: subtotal dari rincian, kembalian dihitung server (izin kasir.transaksi).',
            ),
            R('POST', '/api/kasir/previewData', 'Pratinjau data pembayaran (izin kasir.view).'),
            R('GET', '/kasir/{kode_faktur}/cetak', 'Halaman cetak bill kasir A5 landscape (window.print; #030).'),
            R('GET', '/kasir/tutup', 'Halaman tutup kas (izin kasir.tutup).'),
            R('POST', '/kasir/tutup', 'Simpan tutup kas: rekap tunai/non-tunai dan selisih (izin kasir.tutup).'),
            R('DELETE', '/kasir/tutup/{tanggal}', 'Buka kembali tutup kas tanggal terkait (izin kasir.tutup).'),
        ]),
        F('Tagihan', 'Tagihan per kunjungan final (modul kasir aktif).', [
            R('GET', '/pembayaran/tagihan', 'Halaman tagihan (izin tagihan.view).'),
            R('POST', '/pembayaran/tagihan', 'Buat tagihan per kunjungan final (izin tagihan.create).'),
            R('POST', '/pembayaran/tagihan/{tagihan}/rincian', 'Simpan rincian (izin tagihan.create).'),
            R('POST', '/pembayaran/tagihan/{tagihan}/diskon', 'Simpan diskon (izin tagihan.create).'),
            R('POST', '/pembayaran/tagihan/{tagihan}/kunci', 'Kunci tagihan dengan pembulatan (izin tagihan.create).'),
        ]),
        F('Billing rawat inap', 'Billing gabungan.', [
            R('GET', '/billing', 'Halaman billing (izin billing.view).'),
            R('POST', '/billing', 'Gabung periode dan tarif kamar (izin billing.gabung).'),
            R('POST', '/billing/{billing}/kunci', 'Kunci billing (izin billing.kunci).'),
        ]),
        F('Dana (piutang, deposit, VA)', 'Piutang pasien, deposit, dan virtual account.', [
            R('GET', '/dana', 'Halaman dana (izin kasir.view).'),
            R('POST', '/dana/piutang', 'Buat piutang (izin kasir.piutang_create).'),
            R('POST', '/dana/piutang/{piutang}/angsur', 'Angsur piutang sampai lunas (izin kasir.piutang_lunasi).'),
            R('POST', '/dana/piutang/{piutang}/batal', 'Batalkan piutang (izin kasir.piutang_lunasi).'),
            R('POST', '/dana/deposit/setor', 'Setor deposit pasien (izin kasir.deposit).'),
            R('POST', '/dana/deposit/tarik', 'Tarik deposit pasien (izin kasir.deposit).'),
            R('POST', '/dana/deposit/bayar-tagihan/{tagihan}', 'Bayar tagihan dengan deposit (izin kasir.deposit).'),
            R('POST', '/dana/va/terbit', 'Terbitkan virtual account (izin kasir.virtual_account).'),
            R('POST', '/dana/va/{virtual_account}/terbayar', 'Tandai VA terbayar (izin kasir.virtual_account).'),
            R('POST', '/dana/va/{virtual_account}/kadaluwarsa', 'Tandai VA kedaluwarsa (izin kasir.virtual_account).'),
            R('POST', '/dana/va/{virtual_account}/batal', 'Batalkan VA (izin kasir.virtual_account).'),
        ]),
    ],
);

// ---------------------------------------------------------------------------
// 16 · Bridging
// ---------------------------------------------------------------------------
const bridging = F(
    '16 · Bridging',
    'SEP BPJS (VClaim), Satu Sehat, laporan Kemenkes, INA-CBG, dan berkas klaim JKN (modul `bridging`). ' +
        'Transport VClaim bertanda tangan (HMAC-SHA256 murni). Status `Uji` di TUGAS.md.',
    [
        F('SEP', 'Surat Eligibilitas Peserta (modul sep aktif).', [
            R('GET', '/sep', 'Halaman SEP (izin sep.view).'),
            R('GET', '/sep/peserta/{kartu}', 'Cari peserta VClaim (izin sep.view).'),
            R('GET', '/sep/rujukan/{noRujukan}', 'Cari rujukan VClaim (izin sep.view).'),
            R('POST', '/sep', 'Terbitkan SEP (izin sep.terbit).'),
            R('PUT', '/sep/{sep}', 'Ubah SEP (izin sep.update).'),
            R('DELETE', '/sep/{sep}', 'Hapus lunak SEP (izin sep.hapus).'),
            R('POST', '/sep/{sep}/kirim', 'Kirim SEP ke VClaim (izin sep.kirim).'),
            R('PUT', '/sep/{sep}/bpjs', 'Perbarui data BPJS SEP (izin sep.kirim).'),
        ]),
        F('Satu Sehat & jejak', 'Token Satu Sehat, antrean sinkron pasien, laporan Kemenkes, dan jejak panggilan.', [
            R('GET', '/integrasi/satu-sehat', 'Halaman Satu Sehat (izin bridging_satusehat.view).'),
            R('POST', '/integrasi/satu-sehat/pasien', 'Antrekan sinkronisasi pasien (izin bridging_satusehat.view).'),
            R('GET', '/integrasi/jejak-bridging', 'Halaman jejak panggilan bridging (izin bridging_satusehat.view).'),
            R(
                'POST',
                '/integrasi/satu-sehat/antrean',
                'Susun antrean laporan Kemenkes per periode (izin bridging_satusehat.sinkronisasi).',
            ),
            R(
                'POST',
                '/integrasi/satu-sehat/antrean/{antrean}/kirim',
                'Kirim antrean laporan Kemenkes (izin bridging_satusehat.sinkronisasi).',
            ),
        ]),
        F('INA-CBG', 'Grouping dan katalog tarif.', [
            R('GET', '/inacbg/grouping', 'Halaman grouping (izin inacbg.view).'),
            R('POST', '/inacbg/grouping', 'Grouping INA-CBG per tagihan terkunci (izin inacbg.grouping).'),
            R('POST', '/inacbg/katalog', 'Muat katalog tarif (izin inacbg.katalog).'),
        ]),
        F('Berkas klaim', 'Berkas klaim JKN bulanan.', [
            R('GET', '/berkas-klaim', 'Halaman berkas klaim (izin berkas_klaim.view).'),
            R('POST', '/berkas-klaim/himpun', 'Himpun berkas bulanan (izin berkas_klaim.submit).'),
            R('POST', '/berkas-klaim/{berkas}/dikirim', 'Tandai dikirim (izin berkas_klaim.submit).'),
            R('POST', '/berkas-klaim/{berkas}/diterima', 'Tandai diterima (izin berkas_klaim.submit).'),
        ]),
    ],
);

// ---------------------------------------------------------------------------
// 17 · Laporan
// ---------------------------------------------------------------------------
const laporan = F(
    '17 · Laporan',
    'Antrean kirim laporan SIRS (RL1–RL5) dan indikator hunian (modul `laporan`). ' +
        'Ekspor per laporan sebagai CSV (BOM UTF-8, pemisah titik koma; #030).',
    [
        R('GET', '/sirs', 'Halaman laporan SIRS (izin sirs.view).'),
        R('POST', '/sirs', 'Susun laporan periode terpilih (izin sirs.susun).'),
        R('POST', '/sirs/hitung', 'Hitung ulang laporan (izin sirs.susun).'),
        R('POST', '/sirs/{laporan}/kirim', 'Antrekan kirim laporan (izin sirs.kirim).'),
        R('GET', '/sirs/{laporan}/ekspor', 'Unduh CSV satu laporan SIRS (izin sirs.view; #030).'),
    ],
);

// ---------------------------------------------------------------------------
// Rakit dan tulis koleksi.
// ---------------------------------------------------------------------------
const folders = [
    autentikasi,
    pengaturan,
    master,
    pasien,
    sdm,
    gudang,
    akuntansi,
    pendaftaran,
    rawatInap,
    pelayanan,
    penunjang,
    apotek,
    layananKhusus,
    programKesehatan,
    kasir,
    bridging,
    laporan,
];

const deskripsi = [
    'Koleksi Postman medisarva-v2 — penulisan ulang SIMRS medisarva ke Laravel Rust.',
    '',
    'SUMBER: dibangun dari kode sumber (src/routes/web.rs dan src/modules/*/handlers.rs) per 2026-12-10',
    'oleh POSTMAN/bangun.cjs. Jalankan ulang skrip itu bila rute berubah.',
    '',
    'CARA PAKAI:',
    '1. Pastikan variabel base_url (bawaan http://localhost:8000) sesuai server.',
    '2. Jalankan GET /sanctum/csrf-cookie (folder 01) untuk mendapat cookie XSRF-TOKEN.',
    '3. Isi variabel username dan password, lalu POST /login. Cookie sesi tersimpan otomatis.',
    '4. Request lain: skrip tingkat koleksi otomatis mengirim header X-XSRF-TOKEN dari cookie',
    '   dan header Accept: application/json. Halaman Inertia dikirim dengan X-Inertia: true',
    '   sehingga balasannya JSON prop, bukan HTML.',
    '5. Endpoint kunci gudang (folder 06 · Gudang → API kunci) memakai Bearer {{gudang_api_key}}',
    '   (isi dari GUDANG_API_KEY di .env).',
    '',
    'CATATAN:',
    '- Isi body belum diberikan (kecuali login) karena tiap endpoint punya struct Valid<T> sendiri;',
    '  lihat src/modules/<modul>/. Balasan 422 berisi daftar field yang wajib.',
    '- Modul pengaturan, master, pasien, dan sdm_payroll berstatus Selesai; modul gudang sampai',
    '  laporan berstatus Uji (ditulis lengkap, eksekusi test sedang berjalan) — lihat TUGAS.md.',
    '- Auth memakai sesi cookie (bukan token), mengikuti SPA Inertia aplikasi ini.',
].join('\n');

const koleksi = {
    info: {
        name: 'medisarva-v2',
        description: deskripsi,
        schema: 'https://schema.postman.com/json/collection/v2.1.0/collection.json',
    },
    item: rakit(folders),
    event: [
        {
            listen: 'prerequest',
            script: {
                type: 'text/javascript',
                exec: [
                    '// Kirim Accept JSON pada semua request.',
                    "pm.request.headers.upsert({ key: 'Accept', value: 'application/json' });",
                    '',
                    '// Kirim header CSRF dari cookie XSRF-TOKEN (dibutuhkan semua request yang mengubah',
                    '// keadaan; jalankan GET /sanctum/csrf-cookie atau GET /login lebih dulu).',
                    "const token = pm.cookies.get('XSRF-TOKEN');",
                    'if (token) {',
                    "  pm.request.headers.upsert({ key: 'X-XSRF-TOKEN', value: decodeURIComponent(token) });",
                    '}',
                ],
            },
        },
    ],
    variable: [
        { key: 'base_url', value: 'http://localhost:8000', type: 'string' },
        { key: 'username', value: '', type: 'string' },
        { key: 'password', value: '', type: 'string' },
        { key: 'gudang_api_key', value: '', type: 'string' },
    ],
};

// Hitung permintaan untuk laporan.
let jumlah = 0;
const hitung = (items) => items.forEach((i) => (i.item ? hitung(i.item) : jumlah++));
hitung(koleksi.item);

const target = path.join(__dirname, 'medisarva-v2.postman_collection.json');
fs.writeFileSync(target, JSON.stringify(koleksi, null, 2) + '\n', 'utf8');
console.log(`Koleksi ditulis: ${target}`);
console.log(`Jumlah permintaan: ${jumlah}`);
console.log(`Folder tingkat atas: ${koleksi.item.length}`);
