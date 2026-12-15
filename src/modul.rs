use crate::kernel::proses::Proses;

/// Tabel milik framework (dibuat migrasi bawaannya), bukan milik modul mana pun.
pub const TABEL_FRAMEWORK: &[&str] = &["cache", "cache_locks", "failed_jobs", "job_batches", "jobs", "sessions"];

/// Tabel aplikasi lama yang sengaja tidak ditulis ulang, beserta alasannya.
pub const TABEL_TIDAK_DIBUAT_ULANG: &[(&str, &str)] = &[
    ("broadcast_events", "milik Reverb, alat pengembangan yang tidak dipakai"),
    (
        "gudang_keluars",
        "domain gudang satu tabel lama; sudah didrop/digantikan skema gudang baru (#011)",
    ),
    (
        "gudang_keluar_items",
        "butir gudang_keluars lama; sudah didrop/digantikan skema gudang baru (#011)",
    ),
    ("kipis", "tabel mati yang tak dipakai (#011)"),
    ("lis_hasil_masuk_log", "tanpa rute hidup; tak ditulis ulang (#011)"),
    ("lis_vendors", "tanpa rute hidup; tak ditulis ulang (#011)"),
    (
        "odontogram_details",
        "kembar odontogram; detail tersimpan pada odontogram (#030, R-08)",
    ),
    (
        "odontograms",
        "nama jamak lawas; yang dibuat ulang odontogram (#030, R-08)",
    ),
    (
        "pelayanan_rujukans",
        "sudah didrop aplikasi lama; yang hidup pelayanan_rujukan (#030, R-08)",
    ),
    (
        "radiologis",
        "kembar radiologi_jenis/radiologi_pemeriksaans; tak dibuat ulang (#030, R-08)",
    ),
    (
        "rujukans",
        "sudah didrop aplikasi lama; yang hidup pelayanan_rujukan (#030, R-08)",
    ),
];

/// Satu modul bisnis.
pub struct Modul {
    /// Nama modul, sama dengan nama direktorinya di `src/modules/`.
    pub nama: &'static str,
    /// Tabel yang hanya boleh dibaca dan diubah lewat API publik modul ini.
    pub tabel: &'static [&'static str],
    /// Proses yang wajib diuji di seluruh kategori.
    pub proses: &'static [Proses],
}

/// Seluruh modul, diurutkan dari yang paling dasar. Modul hanya boleh memanggil modul yang lebih
/// dasar (berada lebih awal di daftar ini); aliran sebaliknya lewat event dan listener.
pub const DAFTAR: &[Modul] = &[
    Modul {
        nama: "akses",
        tabel: &[
            "model_has_permissions",
            "model_has_roles",
            "password_reset_tokens",
            "permissions",
            "personal_access_tokens",
            "posker_role",
            "poskers",
            "role_has_permissions",
            "roles",
            "user_permissions",
            "users",
        ],
        proses: &[
            Proses {
                id: "akses_seeder_peran",
                nama: "Muat data awal: izin dan peran",
            },
            Proses {
                id: "akses_izin_pengguna",
                nama: "Muat izin pengguna sekali per permintaan",
            },
            Proses {
                id: "akses_login",
                nama: "Masuk dengan email atau username, keluar, dan batasi percobaan gagal",
            },
            Proses {
                id: "akses_lupa_sandi",
                nama: "Kirim tautan pengaturan ulang sandi",
            },
            Proses {
                id: "akses_atur_ulang_sandi",
                nama: "Atur ulang sandi lewat tautan",
            },
            Proses {
                id: "akses_konfirmasi_sandi",
                nama: "Konfirmasi sandi sebelum aksi sensitif",
            },
            Proses {
                id: "akses_verifikasi_email",
                nama: "Verifikasi email lewat tautan bertanda tangan",
            },
            Proses {
                id: "akses_otorisasi",
                nama: "Batasi permintaan menurut izin dan modul aktif",
            },
            Proses {
                id: "akses_kontrak_inertia",
                nama: "Bagikan data yang dibutuhkan setiap halaman",
            },
            Proses {
                id: "akses_csrf",
                nama: "Lindungi permintaan yang mengubah keadaan dengan token CSRF",
            },
            Proses {
                id: "akses_kunci_api_gudang",
                nama: "Lindungi endpoint gudang utama dengan kunci API",
            },
        ],
    },
    Modul {
        nama: "pengaturan",
        tabel: &[
            "external_databases",
            "modul",
            "nomor_dokumens",
            "set_bpjs",
            "set_sehats",
            "setting_fasilitas",
            "setting_fasilitas_modul",
            "web_settings",
        ],
        proses: &[
            Proses {
                id: "pengaturan_seeder_fasilitas",
                nama: "Muat data awal: daftar modul dan fasilitas aktif",
            },
            Proses {
                id: "pengaturan_identitas",
                nama: "Simpan dan baca identitas aplikasi",
            },
            Proses {
                id: "pengaturan_toggle",
                nama: "Alihkan penanda layanan luar beserta ikutannya",
            },
            Proses {
                id: "pengaturan_kredensial",
                nama: "Kelola kredensial BPJS dan Satu Sehat",
            },
            Proses {
                id: "pengaturan_gudang_utama",
                nama: "Pilih database gudang utama yang aktif",
            },
            Proses {
                id: "pengaturan_gambar_profil",
                nama: "Simpan dan sajikan logo aplikasi",
            },
        ],
    },
    Modul {
        nama: "master",
        tabel: &[
            "agamas",
            "alergis",
            "asuransis",
            "bahasas",
            "bangsas",
            "banks",
            "gcs_eyes",
            "gcs_kesadarans",
            "gcs_motoriks",
            "gcs_verbals",
            "goldars",
            "htt_pemeriksaans",
            "htt_subpemeriksaans",
            "icd10_rules",
            "icd10s",
            "icd9s",
            "indonesia_cities",
            "indonesia_districts",
            "indonesia_provinces",
            "indonesia_villages",
            "instruksi_obats",
            "jenis_diets",
            "kategori_tindakans",
            "kelamins",
            "laboratorium_bidangs",
            "laboratorium_sub_bidangs",
            "makanans",
            "master_depo_layanan_farmasis",
            "master_frekuensi_aturan_reseps",
            "master_frekuensi_aturan_reseps_kategoris",
            "master_group_labs",
            "master_group_pemeriksaans",
            "master_group_tindakan_labs",
            "master_icd_o_morfologis",
            "master_icd_o_topografis",
            "master_jenis_peserta_penjamins",
            "master_jenis_wilayahs",
            "master_margin_penjamin_farmasis",
            "master_negaras",
            "master_paket_detils",
            "master_paket_distribusis",
            "master_pakets",
            "master_penjamin_ruangans",
            "master_ppks",
            "master_ppn_penjualans",
            "master_rekenings",
            "master_snomed_cts",
            "master_tarif_administrasis",
            "master_tarif_farmasi_kelass",
            "master_tarif_o2s",
            "master_tarif_ruangs",
            "master_tarif_tindakans",
            "master_tempat_lahirs",
            "pekerjaans",
            "pendidikans",
            "penggunaan_obats",
            "penjamins",
            "pernikahans",
            "polis",
            "radiologi_jenis",
            "radiologi_pemeriksaans",
            "saranas",
            "spesialis",
            "subspesialis",
            "sukus",
            "tindakans",
        ],
        proses: &[
            Proses {
                id: "master_data_umum",
                nama: "Kelola data umum: daftar, tambah, ubah, hapus",
            },
            Proses {
                id: "master_asuransi",
                nama: "Kelola asuransi dan relasi banknya",
            },
            Proses {
                id: "master_poli",
                nama: "Kelola poli layanan medis berpaginasi",
            },
            Proses {
                id: "master_data_medis",
                nama: "Kelola data medis datamaster: daftar, tambah, ubah, hapus",
            },
        ],
    },
    Modul {
        nama: "pasien",
        tabel: &["pasien_histories", "pasiens"],
        proses: &[
            Proses {
                id: "pasien_daftar",
                nama: "Baca daftar pasien dengan saringan, statistik, dan data induknya",
            },
            Proses {
                id: "pasien_registrasi",
                nama: "Daftarkan pasien baru dengan nomor rekam medis",
            },
            Proses {
                id: "pasien_verifikasi",
                nama: "Lengkapi data pasien dan tentukan status verifikasinya",
            },
            Proses {
                id: "pasien_riwayat",
                nama: "Catat dan baca riwayat pasien",
            },
            Proses {
                id: "pasien_wilayah",
                nama: "Sajikan dropdown wilayah berantai",
            },
            Proses {
                id: "pasien_persetujuan",
                nama: "Kelola tanda tangan persetujuan umum pasien",
            },
        ],
    },
    Modul {
        nama: "sdm_payroll",
        tabel: &[
            "absensis",
            "cutis",
            "dokter_jadwals",
            "dokter_pelatihans",
            "dokter_pendidikans",
            "dokter_subspesialis",
            "dokters",
            "jabatan_sdms",
            "payroll_periodes",
            "pegajian_gajis",
            "perawat_jadwals",
            "perawat_pelatihans",
            "perawat_pendidikans",
            "perawats",
            "penelitians",
            "residensi_jadwals",
            "residensi_logbooks",
            "sdm_lisensis",
            "staff",
        ],
        proses: &[
            Proses {
                id: "sdm_pegawai",
                nama: "Kelola pegawai: daftar, tambah, ubah, hapus",
            },
            Proses {
                id: "sdm_dokter_data",
                nama: "Kelola dokter: daftar, tambah, ubah, hapus, verifikasi",
            },
            Proses {
                id: "sdm_dokter_jadwal",
                nama: "Kelola jadwal praktik dokter",
            },
            Proses {
                id: "sdm_perawat",
                nama: "Kelola perawat: daftar, tambah, ubah, hapus, verifikasi",
            },
            Proses {
                id: "sdm_lisensi",
                nama: "Catat lisensi tenaga medis dan peringatkan yang berakhir",
            },
            Proses {
                id: "sdm_dokter_subspesialis",
                nama: "Petakan dokter ke subspesialis",
            },
            Proses {
                id: "sdm_payroll",
                nama: "Kelola gaji, kehadiran, dan cuti pegawai",
            },
            Proses {
                id: "sdm_residensi",
                nama: "Jadwalkan residen dan sahkan logbooknya",
            },
            Proses {
                id: "sdm_penelitian",
                nama: "Kelola penelitian dan alur statusnya",
            },
        ],
    },
    Modul {
        nama: "gudang",
        tabel: &[
            "akun_aset_inventaris",
            "akun_aset_opnames",
            "akun_aset_pindahs",
            "daftar_barang",
            "daftar_harga_jual_kliniks",
            "daftar_harga_juals",
            "data_barang_keluar",
            "gudang_barangs",
            "gudang_mutasi_stoks",
            "gudang_stok_opnames",
            "gudang_stoks",
            "kategori_barang",
            "pembelian_inventaris_details",
            "pembelian_obat_details",
            "pembelians",
            "pengeluaran_barang",
            "pengeluaran_barang_items",
            "permintaan_barang_details",
            "permintaan_barang_konfirmasi",
            "permintaan_barangs",
            "satuan_barang",
            "setting__harga__juals",
            "setting_harga_jual_utamas",
            "stok_barangs",
            "stok_inventaris",
            "stok_inventaris_klinik",
            "stok_obat_klinik",
            "stok_penyesuaians",
            "suppliers",
        ],
        proses: &[
            Proses {
                id: "gudang_master_umum",
                nama: "Kelola satuan, kategori, dan supplier barang",
            },
            Proses {
                id: "gudang_master_barang",
                nama: "Kelola daftar barang dan kode otomatisnya",
            },
            Proses {
                id: "gudang_master_harga",
                nama: "Kelola pengaturan dan daftar harga jual klinik dan utama",
            },
            Proses {
                id: "gudang_pembelian",
                nama: "Catat pembelian beserta stok dan harga jual hasilnya",
            },
            Proses {
                id: "gudang_stok_penyesuaian",
                nama: "Sesuaikan stok empat tabel stok (opname dan koreksi manual)",
            },
            Proses {
                id: "gudang_permintaan_kirim",
                nama: "Kirim, terima, dan tolak permintaan barang antar klinik",
            },
            Proses {
                id: "gudang_permintaan_proses",
                nama: "Proses permintaan di gudang utama beserta buku barang keluar",
            },
            Proses {
                id: "gudang_pengeluaran",
                nama: "Catat retur dan pengeluaran tak terduga barang",
            },
            Proses {
                id: "gudang_barang_bhp",
                nama: "Kelola barang gudang dan keluarkan BHP dengan FEFO",
            },
            Proses {
                id: "gudang_opname_akhir",
                nama: "Kelola stok opname: buat, finalkan, dan batalkan",
            },
            Proses {
                id: "gudang_aset",
                nama: "Kelola aset, pindah lokasi, dan opname fisiknya",
            },
            Proses {
                id: "gudang_api_utama",
                nama: "Layani endpoint kunci API gudang utama dan klinik",
            },
        ],
    },
    Modul {
        nama: "akuntansi",
        tabel: &["akun_coas", "jurnal_umum_details", "jurnal_umums"],
        proses: &[Proses {
            id: "akuntansi_jurnal",
            nama: "Kelola jurnal umum seimbang dengan bagan akun",
        }],
    },
    Modul {
        nama: "pendaftaran",
        tabel: &[
            "anjungan_aksis",
            "anjungan_settingan_kv",
            "antrian__pasiens",
            "loket_assignments",
            "lokets",
            "monitor_loket_poli",
            "monitor_lokets",
            "pendaftaran_statuses",
            "pendaftarans",
        ],
        proses: &[
            Proses {
                id: "pendaftaran_simpan",
                nama: "Simpan kunjungan dengan nomor register dan nomor antrean terkunci per poli+tanggal",
            },
            Proses {
                id: "pendaftaran_papan",
                nama: "Papan kunjungan harian: data, tandai hadir, ubah dokter, batal",
            },
            Proses {
                id: "pendaftaran_monitor",
                nama: "Monitor antrean: kelola loket tampilan, papan per kategori, panggil dan panggil ulang",
            },
            Proses {
                id: "pendaftaran_finalisasi",
                nama: "Finalisasi kunjungan: periksa, final, batal final (gerbang keselamatan)",
            },
            Proses {
                id: "pendaftaran_anjungan",
                nama: "Kiosk anjungan mandiri: check-in, panggil, batal, selesai, setting",
            },
            Proses {
                id: "pendaftaran_online",
                nama: "Pendaftaran online publik: ambil antrean dan daftarkan pasien",
            },
        ],
    },
    Modul {
        nama: "rawat_inap",
        tabel: &[
            "mutasi_ruangs",
            "rawat_inap_admisis",
            "rawat_inap_kamars",
            "rawat_inap_permintaan_tempat_tidurs",
            "rawat_inap_rencanas",
            "rawat_inap_ruangans",
            "rawat_inap_tempat_tidurs",
            "tarif_kamars",
        ],
        proses: &[
            Proses {
                id: "rawat_inap_admisi",
                nama: "Admisi dan pemulangan rawat inap (tempati dan bebaskan tempat tidur)",
            },
            Proses {
                id: "rawat_inap_tempat_tidur",
                nama: "Papan tempat tidur kosong, kohirkan permintaan, dan pelepasan",
            },
            Proses {
                id: "rawat_inap_mutasi",
                nama: "Catat perpindahan kamar dan baca daftarnya",
            },
            Proses {
                id: "rawat_inap_tarif_kamar",
                nama: "Tarif kamar per pasangan ruang-kelas, idempoten",
            },
            Proses {
                id: "rawat_inap_rekonsiliasi",
                nama: "Layar rekonsiliasi obat tiga titik lewat kontrak penyedianya",
            },
        ],
    },
    Modul {
        nama: "pelayanan",
        tabel: &[
            "audit_bundle_hasils",
            "audit_bundle_items",
            "audit_bundles",
            "cppts",
            "kelahirans",
            "obstetri_pemeriksaans",
            "odontogram",
            "operasis",
            "pelayanan_penilaians",
            "pelayanan_permintaans",
            "pelayanan_permintaans_files",
            "pelayanan_rekonsiliasi_obats",
            "pelayanan_rujukan",
            "pelayanan_rujukan_detail",
            "pelayanan_so_perawats",
            "pelayanan_soap_bidan_diets",
            "pelayanan_soap_bidan_icds",
            "pelayanan_soap_bidan_obats",
            "pelayanan_soap_bidan_tindakans",
            "pelayanan_soap_bidans",
            "pelayanan_soap_dokter_diets",
            "pelayanan_soap_dokter_icds",
            "pelayanan_soap_dokter_obats",
            "pelayanan_soap_dokter_tindakans",
            "pelayanan_soap_dokters",
            "pelayanan_soap_konfirmasi",
            "pelayanan_soap_konfirmasi_files",
            "pelayanan_statuses",
            "pelayanans",
            "permintaan_cetak",
            "persalinans",
            "protokol_intervensi_baeps",
            "surats",
            "triases",
            "visites",
        ],
        proses: &[
            Proses {
                id: "pelayanan_status",
                nama: "Mesin status kunjungan: daftar, perawat, dokter, bidan",
            },
            Proses {
                id: "pelayanan_dasbor",
                nama: "Dasbor kunjungan: daftar, panggilan dokter, batal, linimasa CPPT",
            },
            Proses {
                id: "pelayanan_so_perawat",
                nama: "Pemeriksaan perawat: daftar, simpan idempoten, perbarui, hadir",
            },
            Proses {
                id: "pelayanan_soap_dokter",
                nama: "Pemeriksaan dokter: SOAP, resep, tindakan, ICD, diet, odontogram, selesai, konfirmasi",
            },
            Proses {
                id: "pelayanan_soap_bidan",
                nama: "Pemeriksaan bidan (cermin dokter, poli KIA) dan selesai yang menandai pendaftaran",
            },
            Proses {
                id: "pelayanan_rujukan",
                nama: "Rujukan dokter dan bidan: header + revisi baris detail baru",
            },
            Proses {
                id: "pelayanan_permintaan",
                nama: "Permintaan radiologi/lab/surat/SKDP dan data cetaknya",
            },
            Proses {
                id: "pelayanan_visite",
                nama: "Visite dokter: catat, selesai, batal",
            },
            Proses {
                id: "pelayanan_surat",
                nama: "Terbitkan dan baca surat medis dengan nomor terkunci per jenis",
            },
            Proses {
                id: "pelayanan_rekonsiliasi",
                nama: "Rekonsiliasi obat tiga titik idempoten dengan gerbang kelengkapannya",
            },
            Proses {
                id: "pelayanan_penilaian",
                nama: "Penilaian keperawatan: skor Morse dan skala lain dihitung server",
            },
            Proses {
                id: "pelayanan_cppt",
                nama: "CPPT: simpan, finalkan, verifikasi DPJP, koreksi berantai, linimasa",
            },
            Proses {
                id: "pelayanan_triase",
                nama: "Triase IGD: GCS dan kesadaran server, tingkat wajib didukung tanda vital",
            },
            Proses {
                id: "pelayanan_bedah",
                nama: "Bedah: jadwalkan, mulai, selesaikan dengan durasi server, batalkan",
            },
            Proses {
                id: "pelayanan_obstetri",
                nama: "Obstetri: pemeriksaan, persalinan, dan kelahiran beserta RL 4b-nya",
            },
            Proses {
                id: "pelayanan_audit",
                nama: "Audit bundle keselamatan pasien: kelola paket dan butir, catat hasil dengan skor server",
            },
        ],
    },
    Modul {
        nama: "penunjang",
        tabel: &[
            "gizi_acuans",
            "gizi_menu_makans",
            "gizi_penimbangans",
            "gizi_pesan_makans",
            "lab_hasils",
            "lab_order_counters",
            "lab_order_items",
            "lab_orders",
            "lab_parameters",
            "lab_rentang_rujukans",
            "radiologi_hasils",
            "radiologi_order_items",
            "radiologi_orders",
        ],
        proses: &[
            Proses {
                id: "penunjang_lab_order",
                nama: "Buat order laboratorium dengan nomor unik dan parameter diminta",
            },
            Proses {
                id: "penunjang_lab_status",
                nama: "Alih status order laboratorium menurut alurnya",
            },
            Proses {
                id: "penunjang_lab_hasil",
                nama: "Simpan hasil dengan bendera server dan finalkan",
            },
            Proses {
                id: "penunjang_lab_parameter",
                nama: "Kelola master parameter dan rentang rujukannya",
            },
            Proses {
                id: "penunjang_radiologi_order",
                nama: "Buat draf order radiologi dan verifikasinya",
            },
            Proses {
                id: "penunjang_radiologi_baca",
                nama: "Catat bacaan radiolog dan tutup order",
            },
            Proses {
                id: "penunjang_radiologi_batal",
                nama: "Batalkan order radiologi yang belum dibaca",
            },
            Proses {
                id: "penunjang_gizi_pesan",
                nama: "Catat pesanan makan pasien dan lengkapi menunya",
            },
            Proses {
                id: "penunjang_gizi_timbang",
                nama: "Catat penimbangan balita dan hitung status gizinya",
            },
        ],
    },
    Modul {
        nama: "apotek",
        tabel: &[
            "apotek_audit_bypass",
            "apotek_prebayars",
            "apotek_resep_items",
            "apotek_reseps",
            "apotek_restriksi_dimensis",
            "apotek_restriksi_hari",
            "apotek_restriksi_variabel",
            "apotek_stok_mutasi",
            "apoteks",
            "depo_farmasis",
            "depo_stoks",
            "status_monitor_apoteks",
            "stok_apoteks",
            "stok_terbukas",
        ],
        proses: &[
            Proses {
                id: "apotek_resep",
                nama: "Tulis resep draf beserta itemnya, daftar, dan detail",
            },
            Proses {
                id: "apotek_gerbang_keselamatan",
                nama: "Verifikasi resep lewat delapan aturan gerbang keselamatan beserta bypass teraudit",
            },
            Proses {
                id: "apotek_pengembalian",
                nama: "Batalkan resep dan kembalikan stok dari ledger",
            },
            Proses {
                id: "apotek_faktur_prabayar",
                nama: "Terbitkan faktur apotek, baris prabayar, dan potong stok FEFO",
            },
            Proses {
                id: "apotek_stok",
                nama: "Kelola stok apotek per batch dan stok terbuka",
            },
            Proses {
                id: "apotek_monitor",
                nama: "Atur pasien aktif monitor dan tampilkan salinan resepnya",
            },
            Proses {
                id: "apotek_depo",
                nama: "Kelola depo farmasi, stok depo, dan distribusinya",
            },
        ],
    },
    Modul {
        nama: "layanan_khusus",
        tabel: &[
            "ambulances",
            "bank_darahs",
            "cssd_pakets",
            "hd_jadwals",
            "icu_penilaians",
            "jenazahs",
            "laundries",
            "layanan_khususes",
            "radioterapi_jadwals",
            "transplantasi_antrians",
            "visum_forensiks",
        ],
        proses: &[
            Proses {
                id: "layanan_khusus_ruang",
                nama: "Kelola master ruang ICU, HCU, NICU, dan HD",
            },
            Proses {
                id: "layanan_khusus_cssd",
                nama: "Kelola alur paket CSSD",
            },
            Proses {
                id: "layanan_khusus_bank_darah",
                nama: "Kelola stok kantong bank darah",
            },
            Proses {
                id: "layanan_khusus_jenazah",
                nama: "Kelola penitipan dan serah terima jenazah",
            },
            Proses {
                id: "layanan_khusus_ambulance",
                nama: "Kelola armada ambulans",
            },
            Proses {
                id: "layanan_khusus_laundry",
                nama: "Kelola linen laundry",
            },
            Proses {
                id: "layanan_khusus_icu_hd",
                nama: "Catat penilaian ICU dan jadwal hemodialisis",
            },
            Proses {
                id: "layanan_khusus_radioterapi",
                nama: "Kelola fraksi radioterapi berurutan",
            },
            Proses {
                id: "layanan_khusus_visum",
                nama: "Susun dan finalkan surat visum",
            },
            Proses {
                id: "layanan_khusus_transplantasi",
                nama: "Kelola antrean transplantasi dengan pencocokan FIFO",
            },
        ],
    },
    Modul {
        nama: "program_kesehatan",
        tabel: &[
            "imunisasi_jadwals",
            "imunisasi_riwayats",
            "kb_pesertas",
            "kesling_pemeriksaans",
            "kia_kunjungans",
            "kia_registers",
            "pis_pk_indikators",
            "pis_pk_keluargas",
            "spm_capaians",
            "stp_laporans",
            "stp_penyakits",
        ],
        proses: &[
            Proses {
                id: "program_kesehatan_kia",
                nama: "Kelola register ibu beserta kunjungannya",
            },
            Proses {
                id: "program_kesehatan_kb",
                nama: "Kelola peserta KB beserta kontrol ulangnya",
            },
            Proses {
                id: "program_kesehatan_imunisasi",
                nama: "Catat riwayat imunisasi dan jadwal IDAI",
            },
            Proses {
                id: "program_kesehatan_kesling",
                nama: "Catat pemeriksaan kesehatan lingkungan",
            },
            Proses {
                id: "program_kesehatan_surveilans",
                nama: "Kelola master penyakit, laporan mingguan, dan peringatan KLB",
            },
            Proses {
                id: "program_kesehatan_spm",
                nama: "Catat capaian SPM idempoten dan persentasenya",
            },
            Proses {
                id: "program_kesehatan_pispk",
                nama: "Kelola keluarga PIS-PK, dua belas indikator IKS, dan hitung IKS",
            },
        ],
    },
    Modul {
        nama: "kasir",
        tabel: &[
            "billing_gabungans",
            "kasir_details",
            "kasir_tutups",
            "kasirs",
            "pembayaran_deposits",
            "pembayaran_diskons",
            "pembayaran_piutang_angsurans",
            "pembayaran_piutangs",
            "pembayaran_tagihan_komponens",
            "pembayaran_tagihan_pendaftarans",
            "pembayaran_tagihans",
            "pembayaran_virtual_accounts",
        ],
        proses: &[
            Proses {
                id: "kasir_daftar",
                nama: "Baca daftar transaksi kasir, rincian faktur, dan halaman pembayarannya",
            },
            Proses {
                id: "kasir_bayar",
                nama: "Catat pembayaran faktur: subtotal dari rincian, kembalian server, kunci atomik",
            },
            Proses {
                id: "kasir_tagihan",
                nama: "Tagihan: buat per kunjungan final, rakit komponen, diskon, kunci pembulatan",
            },
            Proses {
                id: "kasir_billing",
                nama: "Billing gabungan rawat inap: gabung periode, tarif kamar, kunci",
            },
            Proses {
                id: "kasir_piutang",
                nama: "Piutang pasien: buat, angsur sampai lunas, batal",
            },
            Proses {
                id: "kasir_deposit",
                nama: "Deposit pasien: setor, tarik, bayar tagihan",
            },
            Proses {
                id: "kasir_va",
                nama: "Virtual account: terbit, terbayar, kedaluwarsa, batal",
            },
            Proses {
                id: "kasir_tutup",
                nama: "Tutup kas harian: rekap tunai/non-tunai, selisih, buka kembali",
            },
        ],
    },
    Modul {
        nama: "bridging",
        tabel: &[
            "berkas_klaims",
            "bpjs_klaims",
            "bpjs_seps",
            "bridging_kesehatans",
            "bridging_logs",
            "bridging_token_kuncis",
            "inacbg_groupings",
            "inacbg_tarifs",
            "kemkes_laporan_antreans",
            "kemkes_sinkrons",
        ],
        proses: &[
            Proses {
                id: "bridging_sep",
                nama: "Kelola SEP: daftar, terbit, ubah, hapus lunak, kirim ke VClaim",
            },
            Proses {
                id: "bridging_vclaim",
                nama: "Cari peserta dan rujukan VClaim dengan transport bertanda tangan",
            },
            Proses {
                id: "bridging_jejak",
                nama: "Catat dan baca jejak setiap panggilan bridging",
            },
            Proses {
                id: "bridging_kunjungan",
                nama: "Panel kunjungan: status SEP dan Satu Sehat per kunjungan beserta sinkronnya",
            },
            Proses {
                id: "bridging_satusehat",
                nama: "Token Satu Sehat berkedaluwarsa dan antrean sinkronisasi pasien",
            },
            Proses {
                id: "bridging_kemkes_laporan",
                nama: "Antrean laporan Kemenkes: susun periode dan kirim",
            },
            Proses {
                id: "bridging_inacbg",
                nama: "Grouping INA-CBG per tagihan terkunci dan muat katalog tarif",
            },
            Proses {
                id: "bridging_klaim",
                nama: "Berkas klaim JKN bulanan: himpun, dikirim, diterima",
            },
        ],
    },
    Modul {
        nama: "laporan",
        tabel: &["laporan_sirs", "rl_golongan_penyakits", "sirs_indikators"],
        proses: &[
            Proses {
                id: "laporan_sirs",
                nama: "Susun dan antrekan kirim laporan SIRS (RL1–RL5)",
            },
            Proses {
                id: "laporan_indikator",
                nama: "Hitung indikator hunian harian (BOR, ALOS, TOI, BTO)",
            },
            Proses {
                id: "laporan_katalog_rl",
                nama: "Sajikan katalog RL golongan sebab penyakit dan pencocokan ICD-10 murni",
            },
        ],
    },
];

/// Seluruh proses terdaftar, seurutan dengan [`DAFTAR`].
pub fn semua_proses() -> impl Iterator<Item = &'static Proses> + use<> {
    DAFTAR.iter().flat_map(|modul| modul.proses.iter())
}
