use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use app::testing::paritas_skema::{Kolom, jenis_mariadb, kolom_lama, selisih};
use laravel::db;
use laravel::testing::prelude::*;

/// Perbedaan skema yang disengaja supaya lebih rapi. Setiap entri adalah `(tabel, kolom lama,
/// kolom baru)` dengan kolom ditulis `nama:jenis`; `-` berarti kolomnya dihapus atau ditambah,
/// bukan diganti. Alasannya ditulis di sini, dan daftar ini ikut dipakai saat memindahkan data
/// produksi nanti (Fase 5).
const PERUBAHAN: &[(&str, &str, &str)] = &[
    // Nama kolom ditulis kapital di aplikasi lama; diseragamkan menjadi huruf kecil.
    ("set_bpjs", "KPFK:teks", "kpfk:teks"),
    ("set_bpjs", "CONSID:teks", "consid:teks"),
    ("set_bpjs", "USERNAME:teks", "username:teks"),
    ("set_bpjs", "PASSWORD:teks", "password:teks"),
    ("set_bpjs", "SECRET_KEY:teks", "secret_key:teks"),
    ("set_bpjs", "USER_KEY:teks", "user_key:teks"),
    // Token akses layar monitor publik dibuat sistem dan bisa diputar dari Pengaturan;
    // tidak ada padanan di skema lama.
    ("web_settings", "-", "token_monitor:teks"),
    // Kolom `users` berisi id pengguna, dan tanggal lahir layak disimpan sebagai tanggal, bukan teks.
    ("staff", "users:integer", "user_id:integer"),
    ("staff", "tanggal_lahir:teks", "tanggal_lahir:date"),
    ("dokters", "users:integer", "user_id:integer"),
    ("dokters", "tanggal_lahir:teks", "tanggal_lahir:date"),
    ("perawats", "users:integer", "user_id:integer"),
    ("perawats", "tanggal_lahir:teks", "tanggal_lahir:date"),
    // Satu nama kolom untuk seluruh data umum: yang lama memakai `name`.
    ("pekerjaans", "name:teks", "nama:teks"),
    // Tanggal berlaku asuransi layak disimpan sebagai tanggal, bukan teks.
    ("asuransis", "tanggal_mulai:teks", "tanggal_mulai:date"),
    ("asuransis", "tanggal_akhir:teks", "tanggal_akhir:date"),
    // Tanggal lahir pasien layak disimpan sebagai tanggal, bukan teks.
    ("pasiens", "tanggal_lahir:teks", "tanggal_lahir:date"),
    // RT, RW, dan kode pos adalah kode, bukan jumlah: teks menjaga angka nol di depan (RT 003).
    ("pasiens", "rt:integer", "rt:teks"),
    ("pasiens", "rw:integer", "rw:teks"),
    ("pasiens", "kode_pos:integer", "kode_pos:teks"),
    // Tanda "sudah menandatangani persetujuan" (lama teks "1" atau kosong) kini benar/salah.
    ("pasiens", "gen_const:teks", "gen_const:boolean"),
    // Id data induk yang lama disimpan sebagai teks atau bilangan tanpa kunci asing, kini kunci
    // asing bernama jelas. `penjamin_*_nama` lama ternyata berisi id asuransi.
    ("pasiens", "seks:teks", "kelamin_id:integer"),
    ("pasiens", "goldar:integer", "goldar_id:integer"),
    ("pasiens", "agama:teks", "agama_id:integer"),
    ("pasiens", "pernikahan:teks", "pernikahan_id:integer"),
    ("pasiens", "pendidikan:teks", "pendidikan_id:integer"),
    ("pasiens", "pekerjaan:teks", "pekerjaan_id:integer"),
    ("pasiens", "suku:integer", "suku_id:integer"),
    ("pasiens", "bahasa:integer", "bahasa_id:integer"),
    ("pasiens", "bangsa:integer", "bangsa_id:integer"),
    ("pasiens", "penjamin_2_nama:teks", "penjamin_2_asuransi_id:integer"),
    ("pasiens", "penjamin_3_nama:teks", "penjamin_3_asuransi_id:integer"),
    // Stempel audit `user_input` (nama pengguna yang menyimpan). Di aplikasi lama kolom ini juga
    // ada, ditambahkan oleh migrasi yang mendaftar nama tabelnya dalam larik, sehingga pembaca
    // migrasi tidak mengikutkannya; dihitung sebagai kolom baru di sini.
    ("pasiens", "-", "user_input:teks"),
    ("pasien_histories", "-", "user_input:teks"),
    // Kolom dokumen `tableData` halaman lama diseragamkan menjadi `table_data`.
    (
        "pelayanan_so_perawats",
        "tableData:teks_panjang",
        "table_data:teks_panjang",
    ),
    (
        "pelayanan_soap_dokters",
        "tableData:teks_panjang",
        "table_data:teks_panjang",
    ),
    (
        "pelayanan_soap_bidans",
        "tableData:teks_panjang",
        "table_data:teks_panjang",
    ),
    // Nama kolom alasan TACC diseragamkan menjadi huruf kecil dengan garis bawah.
    ("pelayanan_rujukan_detail", "alasanTacc:teks", "alasan_tacc:teks"),
    ("pelayanan_rujukan_detail", "spesialis:teks", "spesialis_kode:teks"),
    // Stempel audit pada tabel anak pemeriksaan tidak ada di skema lama (pembaca migrasi lama
    // tak mengikutkannya) maupun skema baru, jadi tak perlu entri.
    // Id yang lama disimpan sebagai teks tanpa kunci asing, kini kunci asing bernama jelas.
    // Nama kolom asli dipertahankan (`Penjamin` tetap kapital; `tanggal_kujungan` tetap teks
    // `YYYY-MM-DD HH:MM:SS` demi paritas cutover), hanya jenis idnya yang menjadi kunci asing.
    ("pendaftarans", "pasien_id:teks", "pasien_id:integer"),
    ("pendaftarans", "poli_id:teks", "poli_id:integer"),
    ("pendaftarans", "dokter_id:teks", "dokter_id:integer"),
    ("pendaftarans", "Penjamin:teks", "Penjamin:integer"),
    ("lokets", "poli_id:teks", "poli_id:integer"),
    ("pendaftaran_statuses", "register_id:teks", "register_id:integer"),
    // Fase 4 (F4-06): nominal dan tanggal pada modul apotek yang lama disimpan sebagai teks.
    ("apoteks", "tanggal:teks", "tanggal:date"),
    ("apoteks", "embalase_poin:teks", "embalase_poin:decimal"),
    ("apoteks", "sub_total:teks", "sub_total:decimal"),
    ("apoteks", "embis_total:teks", "embis_total:decimal"),
    ("apoteks", "total:teks", "total:decimal"),
    ("apoteks", "status_kasir:teks", "status_kasir:integer"),
    ("apotek_prebayars", "tanggal:teks", "tanggal:date"),
    ("apotek_prebayars", "harga:teks", "harga:decimal"),
    ("apotek_prebayars", "qty:teks", "qty:decimal"),
    ("apotek_prebayars", "total:teks", "total:decimal"),
    ("stok_apoteks", "qty:teks", "qty:decimal"),
    ("stok_apoteks", "expired:teks", "expired:date"),
    ("stok_terbukas", "volume:teks", "volume:decimal"),
    ("stok_terbukas", "ukuran:teks", "ukuran:decimal"),
    ("stok_terbukas", "tanggal_kadaluarsa:teks", "tanggal_kadaluarsa:date"),
    // Petugas pada riwayat imunisasi dan pemeriksaan kesling: kolom baru berisi id pegawai
    // yang tercatat (snapshot petugas), tak ada di skema lama menurut pembaca migrasi.
    ("imunisasi_riwayats", "-", "petugas_id:integer"),
    ("kesling_pemeriksaans", "-", "petugas_id:integer"),
    // Keunikan pasien+vaksin+dosis pada riwayat imunisasi dijaga indeks unik di database
    // (bukan kolom), supaya dua transaksi serentak tidak dapat mencatat dosis ganda;
    // paritas ini hanya membandingkan kolom, jadi tak ada entri untuknya.
    // Fase 4 (F4-07): nominal dan tanggal modul kasir yang lama disimpan sebagai teks, dan
    // identitas yang kini menjadi kunci asing bernama jelas; stempel audit pada rincian dihapus
    // karena barisnya selalu dibaca bersama fakturnya.
    ("kasirs", "tanggal:teks", "tanggal:date"),
    ("kasirs", "sub_total:teks", "sub_total:decimal"),
    ("kasirs", "potongan_harga:teks", "potongan_harga:decimal"),
    ("kasirs", "administrasi:teks", "administrasi:decimal"),
    ("kasirs", "materai:teks", "materai:decimal"),
    ("kasirs", "total:teks", "total:decimal"),
    ("kasirs", "tagihan:teks", "-"),
    ("kasirs", "kembalian:teks", "kembalian:decimal"),
    ("kasirs", "payment_nominal_1:teks", "payment_nominal_1:decimal"),
    ("kasirs", "payment_nominal_2:teks", "payment_nominal_2:decimal"),
    ("kasirs", "payment_nominal_3:teks", "payment_nominal_3:decimal"),
    (
        "kasir_details",
        "harga_obat_tindakan:teks",
        "harga_obat_tindakan:decimal",
    ),
    ("kasir_details", "qty:teks", "qty:decimal"),
    ("kasir_details", "subtotal:teks", "subtotal:decimal"),
    ("kasir_details", "harga_diskon:teks", "harga_diskon:decimal"),
    ("kasir_details", "total:teks", "total:decimal"),
    ("kasir_details", "tanggal:teks", "tanggal:date"),
    // Jejak bridging: pemilik jejak lama id pengguna, kini nama pengguna (stempel audit v2).
    ("bridging_logs", "user_input:integer", "user_input:teks"),
    // Antrean laporan Kemenkes: nilai terbatas enum lama menjadi string biasa.
    ("kemkes_laporan_antreans", "sistem:enum", "sistem:teks"),
    ("kemkes_laporan_antreans", "status_request:enum", "status_request:teks"),
    // Fase 4 (sisa pelayanan): nilai terbatas enum lama menjadi teks biasa; penyaringannya
    // ditegakkan lapisan layanan supaya jenis/titik/cara baru tidak menuntut migrasi.
    ("surats", "jenis:enum", "jenis:teks"),
    ("pelayanan_rekonsiliasi_obats", "titik:enum", "titik:teks"),
    ("kelahirans", "jenis_kelamin:enum", "jenis_kelamin:teks"),
    // Kolom `persalinans.cara` dan `bridging_kesehatans.kode_http` sama jenisnya di skema
    // lama dan baru menurut kedua pembaca, jadi tak perlu entri.
    // Kolom kunci asing subpemeriksaan HTT dinamai seperti kunci asing lain dan diberi kendalanya.
    (
        "htt_subpemeriksaans",
        "id_htt_pemeriksaan:integer",
        "htt_pemeriksaan_id:integer",
    ),
    // Fase 4: stempel audit `user_input` pada tabel yang kolom lamanya didaftarkan lewat
    // migrasi larik (pembaca migrasi lama tak mengikutkannya); dihitung sebagai kolom baru
    // seperti pada `pasiens` di atas.
    ("daftar_barang", "-", "user_input:teks"),
    ("daftar_harga_jual_kliniks", "-", "user_input:teks"),
    ("daftar_harga_juals", "-", "user_input:teks"),
    ("data_barang_keluar", "-", "user_input:teks"),
    ("pelayanan_permintaans", "-", "user_input:teks"),
    ("pelayanan_so_perawats", "-", "user_input:teks"),
    ("pelayanan_soap_bidans", "-", "user_input:teks"),
    ("pelayanan_soap_dokters", "-", "user_input:teks"),
    ("pelayanan_soap_konfirmasi", "-", "user_input:teks"),
    ("pelayanans", "-", "user_input:teks"),
    ("pengeluaran_barang", "-", "user_input:teks"),
    ("pengeluaran_barang_items", "-", "user_input:teks"),
    ("permintaan_barang_details", "-", "user_input:teks"),
    ("permintaan_barang_konfirmasi", "-", "user_input:teks"),
    ("permintaan_barangs", "-", "user_input:teks"),
    ("stok_barangs", "-", "user_input:teks"),
    ("stok_inventaris", "-", "user_input:teks"),
    ("stok_inventaris_klinik", "-", "user_input:teks"),
    ("stok_obat_klinik", "-", "user_input:teks"),
    ("stok_penyesuaians", "-", "user_input:teks"),
    // Snapshot nama/no_rm saat pencatatan pada penimbangan gizi, riwayat imunisasi, dan
    // peserta KB: salinan dari master pasien supaya historis tetap terbaca walau master
    // berubah. Petugas snapshot imunisasi/kesling dicatat pada blok petugas di atas.
    ("gizi_penimbangans", "-", "nama_pasien:teks"),
    ("gizi_penimbangans", "-", "no_rm:teks"),
    ("gizi_penimbangans", "-", "petugas_id:integer"),
    ("imunisasi_riwayats", "-", "nama_pasien:teks"),
    ("imunisasi_riwayats", "-", "no_rm:teks"),
    ("kb_pesertas", "-", "nama_pasien:teks"),
    ("kb_pesertas", "-", "no_rm:teks"),
    // Nilai terbatas enum lama menjadi teks biasa (ditegakkan lapisan layanan), seperti
    // entri `kemkes_laporan_antreans` dan `surats` di atas.
    ("bpjs_seps", "jenis_pelayanan:enum", "jenis_pelayanan:teks"),
    ("kemkes_sinkrons", "status_request:enum", "status_request:teks"),
    ("pembayaran_deposits", "jenis:enum", "jenis:teks"),
    ("pembayaran_diskons", "jenis:enum", "jenis:teks"),
    ("pembayaran_piutangs", "status:enum", "status:teks"),
    ("pembayaran_virtual_accounts", "status:enum", "status:teks"),
    // Tarif SK tindakan pada SOAP dokter dan bidan: kolom baru sumber/nomor/tanggal SK.
    ("pelayanan_soap_dokter_tindakans", "-", "sumber_tarif:teks"),
    ("pelayanan_soap_dokter_tindakans", "-", "nomor_sk:teks"),
    ("pelayanan_soap_dokter_tindakans", "-", "tanggal_sk:date"),
    ("pelayanan_soap_bidan_tindakans", "-", "sumber_tarif:teks"),
    ("pelayanan_soap_bidan_tindakans", "-", "nomor_sk:teks"),
    ("pelayanan_soap_bidan_tindakans", "-", "tanggal_sk:date"),
    // Kolom lama yang tak dipakai kode baru, dihapus dari skema baru.
    ("berkas_klaims", "kelengkapan:teks_panjang", "-"),
    ("inacbg_groupings", "kelas_hak:integer", "-"),
    ("inacbg_groupings", "tarif_hak:decimal", "-"),
    ("inacbg_groupings", "topup:decimal", "-"),
    // Tabel catatan pembayaran tanpa siklus ubah: stempel waktu lama tak dibawa.
    ("pembayaran_piutang_angsurans", "created_at:timestamp", "-"),
    ("pembayaran_piutang_angsurans", "updated_at:timestamp", "-"),
    ("pembayaran_tagihan_komponens", "created_at:timestamp", "-"),
    ("pembayaran_tagihan_komponens", "updated_at:timestamp", "-"),
    // Id pasien pada status pendaftaran kini integer seperti `pendaftarans.pasien_id`.
    ("pendaftaran_statuses", "pasien_id:teks", "pasien_id:integer"),
    // Kategori tindakan kini kunci asing ke `kategori_tindakans`, dan tarifnya nominal
    // sungguhan (bukan teks).
    ("tindakans", "kategori:teks", "kategori_id:integer"),
    ("tindakans", "tarif_dokter:teks", "tarif_dokter:decimal"),
    ("tindakans", "tarif_perawat:teks", "tarif_perawat:decimal"),
    ("tindakans", "tarif_total:teks", "tarif_total:decimal"),
];

/// Skema baru dibandingkan dengan skema aplikasi lama. Setiap perbedaan harus tercatat di
/// [`PERUBAHAN`]. Dilewati bila aplikasi lama tidak ada di komputer ini.
#[laravel::test]
async fn paritas_skema_perbedaan_dari_aplikasi_lama_tercatat(_app: Application) -> laravel::Result<()> {
    let migrasi_lama = Path::new(env!("CARGO_MANIFEST_DIR")).join("../medisarva/database/migrations");
    if !migrasi_lama.exists() {
        eprintln!("dilewati: {} tidak ditemukan", migrasi_lama.display());
        return Ok(());
    }

    let kolom_baru = kolom_skema_baru().await?;
    let mut pelanggaran = Vec::new();
    let (mut dibandingkan, mut berubah) = (0, 0);
    for (tabel, baru) in &kolom_baru {
        // Tata letak tabel framework memang berbeda; tabel yang tidak ada di aplikasi lama bukan milik modul.
        if app::modul::TABEL_FRAMEWORK.contains(&tabel.as_str()) {
            continue;
        }
        let Some(lama) = kolom_lama(&migrasi_lama, tabel)? else {
            continue;
        };

        dibandingkan += 1;
        berubah += periksa_tabel(tabel, baru, &lama, &mut pelanggaran);
    }

    let jumlah_kolom: usize = kolom_baru.values().map(BTreeSet::len).sum();
    eprintln!("Paritas skema: {dibandingkan} tabel, {berubah} perubahan tercatat, {jumlah_kolom} kolom diperiksa");
    assert!(dibandingkan > 0, "tidak ada tabel yang dibandingkan");
    assert!(
        pelanggaran.is_empty(),
        "skema baru berbeda dari skema lama tanpa tercatat:\n{}",
        pelanggaran.join("\n")
    );

    Ok(())
}

/// Kolom tiap tabel pada database uji, dengan jenis data yang sudah diseragamkan.
async fn kolom_skema_baru() -> laravel::Result<BTreeMap<String, BTreeSet<Kolom>>> {
    let baris: Vec<(String, String, String, String)> = db::query!(
        "SELECT table_name, column_name, data_type, column_type
         FROM information_schema.columns WHERE table_schema = DATABASE()"
    )
    .select_as()
    .await?;

    let mut kolom: BTreeMap<String, BTreeSet<Kolom>> = BTreeMap::new();
    for (tabel, nama, data_type, column_type) in baris {
        kolom
            .entry(tabel)
            .or_default()
            .insert(format!("{nama}:{}", jenis_mariadb(&data_type, &column_type)));
    }
    Ok(kolom)
}

/// Catat pelanggaran paritas `tabel`; kembalikan banyaknya perubahan yang tercatat untuk tabel itu.
fn periksa_tabel(tabel: &str, baru: &BTreeSet<Kolom>, lama: &BTreeSet<Kolom>, pelanggaran: &mut Vec<String>) -> usize {
    let tercatat: Vec<(&str, &str)> = PERUBAHAN
        .iter()
        .filter(|(t, _, _)| *t == tabel)
        .map(|(_, lama, baru)| (*lama, *baru))
        .collect();

    pelanggaran.extend(
        selisih(lama, baru, &tercatat)
            .into_iter()
            .map(|p| format!("tabel `{tabel}`: {p}")),
    );
    tercatat.len()
}

#[test]
fn sukses_paritas_skema_skema_sama_tanpa_perubahan() {
    let (lama, baru) = (
        himpunan(&["id:integer", "nama:teks"]),
        himpunan(&["id:integer", "nama:teks"]),
    );

    assert!(selisih(&lama, &baru, &[]).is_empty());
}

#[test]
fn gagal_paritas_skema_perbedaan_tanpa_tercatat() {
    let (lama, baru) = (himpunan(&["users:integer"]), himpunan(&["user_id:integer"]));
    let pesan = selisih(&lama, &baru, &[]);

    assert!(
        pesan
            .iter()
            .any(|p| p.contains("`users:integer` dihapus tanpa tercatat")),
        "{pesan:#?}"
    );
    assert!(
        pesan
            .iter()
            .any(|p| p.contains("`user_id:integer` ditambah tanpa tercatat")),
        "{pesan:#?}"
    );
}

#[test]
fn sukses_paritas_skema_perbedaan_tercatat_diterima() {
    let (lama, baru) = (
        himpunan(&["users:integer", "tanggal_lahir:teks"]),
        himpunan(&["user_id:integer", "tanggal_lahir:date"]),
    );
    let tercatat = [
        ("users:integer", "user_id:integer"),
        ("tanggal_lahir:teks", "tanggal_lahir:date"),
    ];

    assert!(selisih(&lama, &baru, &tercatat).is_empty());
    assert!(selisih(&himpunan(&["a:teks"]), &himpunan(&[]), &[("a:teks", "-")]).is_empty());
    assert!(selisih(&himpunan(&[]), &himpunan(&["b:teks"]), &[("-", "b:teks")]).is_empty());
}

#[test]
fn gagal_paritas_skema_perubahan_tercatat_sudah_tidak_terjadi() {
    let skema = himpunan(&["nama:teks"]);
    let pesan = selisih(&skema, &skema, &[("lama:teks", "baru:teks")]);

    assert!(
        pesan.iter().any(|p| p.contains("`lama:teks` tidak ada di skema lama")),
        "{pesan:#?}"
    );
    assert!(
        pesan.iter().any(|p| p.contains("`baru:teks` tidak ada di skema baru")),
        "{pesan:#?}"
    );
}

#[test]
fn sukses_paritas_skema_membaca_kolom_dari_migrasi_php() {
    let dir = DirSementara::buat("create");
    fs::create_dir_all(&dir.0).expect("membuat direktori uji");
    fs::write(dir.0.join("a_create.php"), paket(UP)).expect("menulis berkas uji");

    let kolom = kolom_lama(&dir.0, "contoh").expect("membaca migrasi");

    assert_eq!(
        kolom,
        Some(himpunan(&[
            "id:integer",
            "induk_id:integer",
            "nama:teks",
            "created_at:timestamp",
            "updated_at:timestamp"
        ]))
    );
    assert_eq!(kolom_lama(&dir.0, "tak_ada").expect("membaca migrasi"), None);
}

#[test]
fn sukses_paritas_skema_perubahan_berikutnya_dibaca_tanpa_metode_down() {
    let dir = DirSementara::buat("ubah");
    fs::create_dir_all(&dir.0).expect("membuat direktori uji");
    fs::write(dir.0.join("a_create.php"), paket(UP)).expect("menulis berkas uji");
    fs::write(dir.0.join("b_ubah.php"), paket(UBAH)).expect("menulis berkas uji");

    let kolom = kolom_lama(&dir.0, "contoh").expect("membaca migrasi");

    assert_eq!(
        kolom,
        Some(himpunan(&[
            "id:integer",
            "telepon:teks",
            "nama_lengkap:teks",
            "created_at:timestamp",
            "updated_at:timestamp"
        ]))
    );
}

#[test]
fn sukses_paritas_skema_jenis_kolom_mariadb_diseragamkan() {
    let contoh = [
        ("tinyint", "tinyint(1)", "boolean"),
        ("tinyint", "tinyint(3) unsigned", "integer"),
        ("bigint", "bigint(20) unsigned", "integer"),
        ("varchar", "varchar(255)", "teks"),
        ("longtext", "longtext", "teks_panjang"),
        ("date", "date", "date"),
        ("datetime", "datetime", "timestamp"),
        ("enum", "enum('a','b')", "enum"),
        ("decimal", "decimal(15,2)", "decimal"),
    ];

    for (data_type, column_type, jenis) in contoh {
        assert_eq!(
            jenis_mariadb(data_type, column_type),
            jenis,
            "{data_type} {column_type}"
        );
    }
}

const UP: &str = r#"Schema::create('contoh', function (Blueprint $table) {
    $table->bigIncrements('id');
    $table->string("nama", 255);
    $table->foreignId('induk_id')->constrained()->cascadeOnDelete();
    $table->timestamps();
    $table->index(['a', 'b'], 'contoh_indeks');
    $table->foreign('induk_id')->references('id')->on('induk');
});"#;

const UBAH: &str = r#"Schema::table('contoh', function (Blueprint $table) {
    $table->string('telepon')->nullable();
    $table->renameColumn('nama', 'nama_lengkap');
    $table->dropColumn('induk_id');
});"#;

/// Bungkus isi dengan metode `up()`; isi juga diulang di `down()` dan tidak boleh terbaca.
fn paket(isi: &str) -> String {
    format!("public function up(): void {{\n    {isi}\n}}\npublic function down(): void {{\n    {isi}\n}}\n")
}

fn himpunan(kolom: &[&str]) -> BTreeSet<Kolom> {
    kolom.iter().map(|k| k.to_string()).collect()
}

/// Direktori sementara per test, yang dihapus setelah dipakai.
struct DirSementara(PathBuf);

impl DirSementara {
    fn buat(nama: &str) -> Self {
        Self(std::env::temp_dir().join(format!("medisarva-v2-paritas-skema-{}-{nama}", std::process::id())))
    }
}

impl Drop for DirSementara {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
