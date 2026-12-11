use std::collections::BTreeSet;
use std::path::Path;

use app::kernel::peran_izin::{self, Aksi, Cakupan, PERAN, Peran};
use app::modules::pengaturan::{JenisFasilitas, ModulKlinik};

/// Seluruh jenis fasilitas, untuk pengulangan pada test.
const SEMUA_JENIS: [JenisFasilitas; 5] = [
    JenisFasilitas::Pratam,
    JenisFasilitas::Utama,
    JenisFasilitas::RumahSakit,
    JenisFasilitas::Puskesmas,
    JenisFasilitas::Mandiri,
];

/// Izin berbentuk `domain.aksi` tanpa wildcard dan tanpa indeks angka (regresi aplikasi lama:
/// izin pernah berakhir sebagai `gudang.0`), bersifat unik, dan terurut.
#[test]
fn sukses_peran_izin_terdiri_dari_domain_dan_aksi() {
    let izin = peran_izin::semua_izin();
    let unik: BTreeSet<&String> = izin.iter().collect();

    assert!(!izin.is_empty());
    assert_eq!(unik.len(), izin.len(), "izin harus unik");
    assert!(izin.windows(2).all(|p| p[0] < p[1]), "izin harus terurut");

    for nama in &izin {
        let (domain, aksi) = nama
            .split_once('.')
            .unwrap_or_else(|| panic!("izin `{nama}` harus berbentuk domain.aksi"));

        for bagian in [domain, aksi] {
            let sah = !bagian.is_empty() && bagian.bytes().all(|b| b.is_ascii_lowercase() || b == b'_');
            assert!(
                sah,
                "izin `{nama}` harus berbentuk domain.aksi tanpa wildcard atau indeks angka"
            );
        }
    }
}

#[test]
fn sukses_peran_izin_semua_izin_pada_peran_terdaftar() {
    let tak_terdaftar = peran_izin::izin_tak_terdaftar(PERAN);

    assert!(
        tak_terdaftar.is_empty(),
        "ada peran yang memakai izin tak terdaftar: {tak_terdaftar:?}"
    );
}

#[test]
fn sukses_peran_izin_admin_mendapat_seluruh_izin() {
    assert_eq!(peran_izin::izin_untuk_peran(peran("Admin")), peran_izin::semua_izin());
}

/// Nama setiap izin sama persis dengan konstanta `DOMAIN` pada `app/Support/PeranIzin.php`
/// aplikasi lama. Dilewati bila folder aplikasi lama tidak ada di komputer ini.
#[test]
fn peran_izin_sama_dengan_sumber_aplikasi_lama() {
    let sumber = Path::new(env!("CARGO_MANIFEST_DIR")).join("../medisarva/app/Support/PeranIzin.php");
    let Ok(isi) = std::fs::read_to_string(&sumber) else {
        eprintln!("dilewati: {} tidak ditemukan", sumber.display());
        return;
    };

    let lama: BTreeSet<String> = izin_dari_sumber(&isi).into_iter().collect();
    assert!(!lama.is_empty(), "konstanta `DOMAIN` aplikasi lama tidak terbaca");

    let baru: BTreeSet<String> = peran_izin::semua_izin().into_iter().collect();
    assert_eq!(baru, lama);
}

/// Nama izin `domain.aksi` dari konstanta `DOMAIN` pada sumber PHP aplikasi lama.
fn izin_dari_sumber(isi: &str) -> Vec<String> {
    let awal = isi.find("const DOMAIN = [").expect("konstanta `DOMAIN` ada");
    let akhir = isi[awal..].find("];").expect("konstanta `DOMAIN` ditutup") + awal;

    let mut daftar = Vec::new();
    for baris in isi[awal..akhir].lines() {
        let Some((domain, aksi)) = baris.split_once("=>") else {
            continue;
        };
        let Some(domain) = di_apostrof(domain).next() else {
            continue;
        };
        daftar.extend(di_apostrof(aksi).map(|aksi| format!("{domain}.{aksi}")));
    }
    daftar
}

/// Isi tiap teks yang diapit tanda kutip tunggal, berurutan.
fn di_apostrof(teks: &str) -> impl Iterator<Item = &str> {
    teks.split('\'').skip(1).step_by(2)
}

/// Peran Bedah memakai `bedah => ['*']`, sehingga seluruh aksi bedah masuk, bukan hanya yang eksplisit.
#[test]
fn sukses_peran_izin_wildcard_domain_menghasilkan_seluruh_aksi_domain() {
    let harus_ada: Vec<String> = peran_izin::semua_izin()
        .into_iter()
        .filter(|i| i.starts_with("bedah."))
        .collect();

    let didapat = peran_izin::izin_untuk_peran(peran("Bedah"));
    let tentang_bedah: Vec<&String> = didapat.iter().filter(|i| i.starts_with("bedah.")).collect();

    assert_eq!(tentang_bedah, harus_ada.iter().collect::<Vec<_>>());
}

/// Pembagian tugas: dokter memesan dan membaca hasil, tetapi penulisan hasil laboratorium milik peran Lab.
#[test]
fn sukses_peran_izin_dokter_tidak_mengubah_hasil_lab() {
    let dokter = peran_izin::izin_untuk_peran(peran("Dokter"));

    assert!(dokter.contains(&"lab.order".to_owned()));
    assert!(dokter.contains(&"lab.hasil_view".to_owned()));
    assert!(!dokter.contains(&"lab.hasil_create".to_owned()));
    assert!(!dokter.contains(&"lab.hasil_update".to_owned()));
}

#[test]
fn sukses_peran_izin_apoteker_membatalkan_resep_tetapi_kasir_tidak() {
    let batal = "apotek.resep_batal".to_owned();

    assert!(peran_izin::izin_untuk_peran(peran("Apoteker")).contains(&batal));
    assert!(!peran_izin::izin_untuk_peran(peran("Kasir")).contains(&batal));
}

/// Klinik pratam dan klinik utama tidak menjalankan rawat inap maupun bedah, jadi peran khusus
/// rumah sakit tidak dibuat di sana.
#[test]
fn sukses_peran_izin_khusus_rumah_sakit_hanya_ada_di_rumah_sakit() {
    let rumah_sakit: Vec<&str> = daftar_peran(JenisFasilitas::RumahSakit);
    for nama in ["Bedah", "Anastesi", "Kamar"] {
        assert!(rumah_sakit.contains(&nama), "peran `{nama}` harus ada di rumah sakit");
    }

    for jenis in [JenisFasilitas::Pratam, JenisFasilitas::Utama] {
        let klinik = daftar_peran(jenis);
        for nama in ["Bedah", "Anastesi", "Kamar"] {
            assert!(
                !klinik.contains(&nama),
                "peran `{nama}` tidak boleh ada di {}",
                jenis.label()
            );
        }
    }
}

#[test]
fn sukses_peran_izin_daftar_peran_selalu_memuat_admin() {
    for jenis in SEMUA_JENIS {
        assert!(
            daftar_peran(jenis).contains(&"Admin"),
            "Admin wajib ada pada {}",
            jenis.label()
        );
    }
}

/// Izin tak terdaftar tidak ikut diberikan kepada peran, tetapi terlapor sebagai kesalahan matriks.
#[test]
fn gagal_peran_izin_tak_terdaftar_tidak_diberikan_tetapi_terlapor() {
    let rekaan = Peran {
        nama: "Rekaan",
        cakupan: Cakupan::PerDomain(&[
            ("laboratorium", Aksi::Semua),
            ("lab", Aksi::Daftar(&["order", "aksii_rekaan"])),
        ]),
        butuh_modul: &[],
    };

    assert_eq!(peran_izin::izin_untuk_peran(&rekaan), ["lab.order"].map(String::from));
    assert_eq!(
        peran_izin::izin_tak_terdaftar(&[rekaan]),
        ["Rekaan: lab.aksii_rekaan", "Rekaan: laboratorium.*"].map(String::from)
    );
}

/// Nama peran pada matriks.
fn peran(nama: &str) -> &'static Peran {
    PERAN
        .iter()
        .find(|p| p.nama == nama)
        .unwrap_or_else(|| panic!("peran `{nama}` tidak ada"))
}

/// Nama peran yang boleh dibuat pada suatu jenis fasilitas.
fn daftar_peran(jenis: JenisFasilitas) -> Vec<&'static str> {
    let modul: Vec<&str> = ModulKlinik::aktif_untuk(jenis).map(ModulKlinik::kode).collect();

    peran_izin::daftar_peran(&modul).map(|p| p.nama).collect()
}

/// Pasangan peran dan izin yang wajib ditolak; port `OtorisasiIzinTest::harusDitolak`
/// aplikasi lama, penjaga kasus uji negatif atas aturan hak akses yang pernah terbalik.
#[test]
fn sukses_peran_izin_pasangan_tidak_boleh_dimiliki() {
    const DITOLAK: &[(&str, &str)] = &[
        ("Dokter", "lab.hasil_create"),
        ("Dokter", "lab.hasil_update"),
        ("Dokter", "lab.hasil_final"),
        ("Kasir", "lab.hasil_create"),
        ("Kasir", "bedah.operasi_create"),
        ("Kasir", "settings.role"),
        ("Kasir", "pasien.create"),
        ("Apoteker", "pendaftaran.final"),
        ("Apoteker", "master_data.tarif"),
        ("Perawat", "master_data.tarif"),
        ("Lab", "pelayanan.soap_dokter"),
    ];

    for (nama_peran, izin) in DITOLAK {
        let didapat = peran_izin::izin_untuk_peran(peran(nama_peran));
        assert!(
            !didapat.iter().any(|punya| punya == izin),
            "peran '{nama_peran}' seharusnya tidak memiliki izin '{izin}'"
        );
    }
}

/// Pasangan peran dan izin yang wajib dimiliki; port `OtorisasiIzinTest::harusDimiliki`.
#[test]
fn sukses_peran_izin_pasangan_wajib_dimiliki() {
    const WAJIB: &[(&str, &str)] = &[
        ("Dokter", "lab.order"),
        ("Dokter", "lab.hasil_view"),
        ("Dokter", "pelayanan.soap_dokter"),
        ("Lab", "lab.hasil_create"),
        ("Lab", "lab.hasil_final"),
        ("Perawat", "asuhan_keperawatan.create"),
        ("Perawat", "asuhan_keperawatan.update"),
        ("Bidan", "pelayanan.soap_bidan"),
        ("Bidan", "obstetri.persalinan"),
        ("Bedah", "bedah.operasi_create"),
        ("Bedah", "bedah.implant"),
        ("Anastesi", "anastesi.persiapan"),
        ("Kamar", "rawat_inap.permintaan_tempat_tidur"),
        ("Apoteker", "apotek.resep_batal"),
        ("Kasir", "kasir.transaksi"),
        ("Keuangan", "berkas_klaim.submit"),
        ("Gudang", "gudang.opname_final"),
        ("Administrasi_sdm", "sdm.lisensi"),
        ("Bridging", "bridging_bpjs.peserta_view"),
    ];

    for (nama_peran, izin) in WAJIB {
        let didapat = peran_izin::izin_untuk_peran(peran(nama_peran));
        assert!(
            didapat.iter().any(|punya| punya == izin),
            "peran '{nama_peran}' wajib memiliki izin '{izin}'"
        );
    }
}

/// Hasil resolusi tidak menyisakan wildcard atau indeks angka pada peran mana pun.
#[test]
fn sukses_peran_izin_wildcard_tidak_tersisa_dalam_hasil() {
    for p in peran_izin::PERAN {
        for izin in peran_izin::izin_untuk_peran(p) {
            assert_ne!(izin, "*", "izin peran '{}' masih wildcard", p.nama);
            let aksi = izin.split('.').next_back().unwrap_or_default();
            assert!(
                !aksi.bytes().all(|b| b.is_ascii_digit()) || aksi.is_empty(),
                "izin peran '{}' masih indeks angka: '{izin}'",
                p.nama
            );
        }
    }
}

/// Setiap domain yang dideklarasikan punya minimal satu aksi, jadi muncul di daftar izin.
#[test]
fn sukses_peran_izin_setiap_domain_punya_aksi() {
    let terdaftar: BTreeSet<String> = peran_izin::semua_izin().into_iter().collect();

    assert!(!peran_izin::daftar_domain().is_empty(), "daftar domain kosong");
    for domain in peran_izin::daftar_domain() {
        assert!(
            terdaftar.iter().any(|izin| izin.split('.').next() == Some(domain)),
            "domain '{domain}' tidak punya aksi sama sekali"
        );
    }
}

/// Jumlah peran yang boleh dibuat pada suatu klinik tidak melebihi daftar lengkap.
#[test]
fn sukses_peran_izin_daftar_peran_klinik_tidak_melebihi_seluruh_peran() {
    let modul_pratam = ModulKlinik::aktif_terurut(JenisFasilitas::Pratam);
    let jumlah = peran_izin::daftar_peran(&modul_pratam).count();

    assert!(
        jumlah <= peran_izin::PERAN.len(),
        "jumlah peran klinik ({jumlah}) melebihi daftar lengkap ({})",
        peran_izin::PERAN.len()
    );
}
