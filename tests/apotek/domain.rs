//! Test murni logika gerbang keselamatan obat, tanpa aplikasi dan tanpa database.

use app::modules::apotek::domain::gerbang::{self, HasilGerbang, ItemResep, KonteksGerbang, Pelanggaran};
use jiff::civil::Date;

fn konteks(items: Vec<ItemResep>) -> KonteksGerbang {
    KonteksGerbang {
        items,
        tanggal_tindakan: Date::constant(2026, 12, 9),
        ..KonteksGerbang::default()
    }
}

fn item(kode: &str, qty: f64, asal: Option<&str>) -> ItemResep {
    ItemResep {
        id: 1,
        nama: format!("Obat {kode}"),
        kode_barang: kode.to_owned(),
        ruang_id: 0,
        qty,
        satuan: String::new(),
        asal_resep: asal.map(str::to_owned),
        sisa_layanan: None,
    }
}

#[test]
fn resep_sesuai_aturan_lolos() {
    let mut k = konteks(vec![item("OBT-01", 2.0, Some("P"))]);
    k.stok.insert("OBT-01".to_owned(), 5.0);
    let hasil = gerbang::periksa(&k);
    assert!(hasil.temuan.is_empty());
    assert!(gerbang::pastikan_lolos(&k, &[], None).is_ok());
}

#[test]
fn tanggal_tindakan_melewati_pulang_diblokir() {
    let mut k = konteks(vec![item("OBT-01", 1.0, Some("P"))]);
    k.tanggal_pulang = Some(Date::constant(2026, 12, 8));
    let temuan = gerbang::periksa(&k).temuan;
    assert_eq!(temuan[0].jenis, Pelanggaran::TanggalMelampauiPulang);
    assert!(!temuan[0].jenis.boleh_dilewati());
    assert!(gerbang::pastikan_lolos(&k, &[], None).is_err());
}

#[test]
fn duplikasi_di_ruang_sama_ditemukan_ruang_lain_tidak() {
    let mut a = item("OBT-01", 1.0, Some("P"));
    a.ruang_id = 3;
    let mut b = item("OBT-01", 1.0, Some("P"));
    b.ruang_id = 3;
    let mut c = item("OBT-01", 1.0, Some("P"));
    c.ruang_id = 4;
    let mut konteks_uji = konteks(vec![a, b, c]);
    konteks_uji.stok.insert("OBT-01".to_owned(), 10.0);
    let hasil = gerbang::periksa(&konteks_uji);
    let temuan: Vec<&Pelanggaran> = hasil.temuan.iter().map(|t| &t.jenis).collect();
    assert_eq!(temuan, vec![&Pelanggaran::ItemTerduplikasi]);
}

#[test]
fn stok_tidak_tercatat_memblokir_bukan_diasumsikan_cukup() {
    let k = konteks(vec![item("OBT-09", 1.0, Some("P"))]);
    let temuan = gerbang::periksa(&k).temuan;
    assert_eq!(temuan[0].jenis, Pelanggaran::StokTidakCukup);
    assert!(temuan[0].pesan.contains("tidak tercatat"));
}

#[test]
fn restriksi_hari_variabel_dimensi_boleh_dilewati_dengan_indeksnya() {
    let mut k = konteks(vec![item("OBT-02", 1.0, Some("P"))]);
    k.stok.insert("OBT-02".to_owned(), 5.0);
    k.restriksi_hari.insert("OBT-02".to_owned(), vec![2]); // hanya Selasa, tindakan Rabu
    k.restriksi_variabel.insert(
        "OBT-02".to_owned(),
        gerbang::SyaratVariabel {
            formularium: Some(2),
            ..Default::default()
        },
    );
    k.formularium_resep = 1;
    k.restriksi_dimensi.insert(
        "OBT-02".to_owned(),
        gerbang::SyaratDimensi {
            jenis_kelamin: Some("P".to_owned()),
            ..Default::default()
        },
    );
    k.jenis_kelamin_pasien = Some("L".to_owned());

    let hasil = gerbang::periksa(&k);
    assert_eq!(hasil.temuan.len(), 3);
    for temuan in &hasil.temuan {
        assert!(temuan.jenis.boleh_dilewati());
    }

    // Indeks bypass sah melewati semuanya; tanpa bypass memblokir.
    assert!(gerbang::pastikan_lolos(&k, &[], None).is_err());
    let lolos = gerbang::pastikan_lolos(&k, &[0, 1, 2], Some("diresepkan dokter anak"));
    assert!(lolos.is_ok());
    let lolos = lolos.expect("lolos");
    assert_eq!(lolos.ringkasan_bypass().len(), 3);
}

#[test]
fn bypass_butir_aturan_keras_ditolak_dan_indeks_buta_ditolak() {
    let mut k = konteks(vec![item("OBT-01", 9.0, Some("P"))]);
    k.stok.insert("OBT-01".to_owned(), 5.0);
    let galat = gerbang::pastikan_lolos(&k, &[0], None).expect_err("stok tidak boleh dilewati");
    assert_eq!(galat.jenis, app::kernel::galat::JenisGalat::AturanBisnis);
    let galat = gerbang::pastikan_lolos(&k, &[], None).expect_err("tetap memblokir");
    assert!(galat.pesan.contains("1 pelanggaran keselamatan"));
    // Indeks di luar daftar temuan ditolak sebagai bypass buta.
    assert!(gerbang::pastikan_lolos(&k, &[5], None).is_err());
}

#[test]
fn sisa_layanan_dan_asal_resep_memblokir() {
    let mut a = item("OBT-01", 3.0, Some("X"));
    a.sisa_layanan = Some(2.0);
    let mut k = konteks(vec![a]);
    k.stok.insert("OBT-01".to_owned(), 10.0);
    let hasil: HasilGerbang = gerbang::periksa(&k);
    let jenis: Vec<Pelanggaran> = hasil.temuan.iter().map(|t| t.jenis).collect();
    assert_eq!(jenis, vec![Pelanggaran::QtySisaLayanan, Pelanggaran::AsalResep]);
    let mut k2 = konteks(vec![item("OBT-01", 1.0, Some("AP1"))]);
    k2.stok.insert("OBT-01".to_owned(), 10.0);
    assert!(gerbang::pastikan_lolos(&k2, &[], None).is_ok());
}

#[test]
fn peringatan_tidak_memblokir_dan_angka_terformat_rapi() {
    let mut k = konteks(vec![item("OBT-02", 1.0, Some("P"))]);
    k.restriksi_hari.insert("OBT-02".to_owned(), vec![2]);
    let peringatan = gerbang::peringatan(&k);
    assert_eq!(peringatan.len(), 1);
    assert_eq!(peringatan[0].jenis, Pelanggaran::RestriksiHari);
    // Gerbang penuh tetap lolos: peringatan hanya memberi tahu.
    assert!(!gerbang::periksa(&k).aktif().is_empty());
    assert_eq!(gerbang::format_angka(2.0), "2");
    assert_eq!(gerbang::format_angka(2.5000), "2.5");
}

#[test]
fn nama_hari_mengikuti_iso() {
    assert_eq!(gerbang::nama_hari(1), "Senin");
    assert_eq!(gerbang::nama_hari(7), "Minggu");
}
