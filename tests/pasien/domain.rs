//! Test murni aturan domain `pasien`, tanpa aplikasi dan tanpa database.

use app::modules::pasien::domain::{self, DataWajib, Verifikasi};
use jiff::civil::Date;

/// Nomor rekam medis berurutan mulai dari `000001`; di atas enam digit panjangnya mengikuti angka,
/// dan nomor lama yang bukan angka dihitung nol.
#[test]
fn sukses_domain_pasien_nomor_rm_berurutan() {
    assert_eq!(domain::nomor_rm_berikutnya(None), "000001");
    assert_eq!(domain::nomor_rm_berikutnya(Some("000001")), "000002");
    assert_eq!(domain::nomor_rm_berikutnya(Some("000999")), "001000");
    assert_eq!(domain::nomor_rm_berikutnya(Some("999999")), "1000000");
    assert_eq!(domain::nomor_rm_berikutnya(Some("LAMA-7")), "000001");
}

/// Status verifikasi menyimpan nilai kolom yang sama dengan aplikasi lama dan mengikuti kelengkapan.
#[test]
fn sukses_domain_pasien_verifikasi_nilai() {
    assert_eq!(Verifikasi::Lengkap.nilai(), 2);
    assert_eq!(Verifikasi::BelumLengkap.nilai(), 1);
    assert_eq!(Verifikasi::menurut(true), Verifikasi::Lengkap);
    assert_eq!(Verifikasi::menurut(false), Verifikasi::BelumLengkap);
}

/// Salinan data wajib yang seluruh 21 kolomnya terisi.
fn wajib_penuh() -> DataWajib {
    let teks = || Some("terisi".to_owned());
    DataWajib {
        tempat_lahir: teks(),
        tanggal_lahir: Some(Date::constant(1990, 5, 17)),
        provinsi_kode: teks(),
        kabupaten_kode: teks(),
        kecamatan_kode: teks(),
        desa_kode: teks(),
        rt: teks(),
        rw: teks(),
        kode_pos: teks(),
        alamat: teks(),
        kelamin_id: Some(1),
        goldar_id: Some(1),
        pernikahan_id: Some(1),
        kewarganegaraan: teks(),
        agama_id: Some(1),
        pendidikan_id: Some(1),
        pekerjaan_id: Some(1),
        telepon: teks(),
        suku_id: Some(1),
        bangsa_id: Some(1),
        bahasa_id: Some(1),
    }
}

/// Salinan `data` dengan tepat satu kolom wajib yang dikosongkan, satu per kolom.
fn satu_kolom_kosong(data: &DataWajib) -> Vec<(&'static str, DataWajib)> {
    let mut hasil: Vec<(&'static str, DataWajib)> = Vec::new();
    let mut kosongkan = |nama: &'static str, ubah: &dyn Fn(&mut DataWajib)| {
        let mut salinan = data.clone();
        ubah(&mut salinan);
        hasil.push((nama, salinan));
    };

    kosongkan("tempat_lahir", &|d| d.tempat_lahir = None);
    kosongkan("tanggal_lahir", &|d| d.tanggal_lahir = None);
    kosongkan("provinsi_kode", &|d| d.provinsi_kode = None);
    kosongkan("kabupaten_kode", &|d| d.kabupaten_kode = None);
    kosongkan("kecamatan_kode", &|d| d.kecamatan_kode = None);
    kosongkan("desa_kode", &|d| d.desa_kode = None);
    kosongkan("rt", &|d| d.rt = None);
    kosongkan("rw", &|d| d.rw = None);
    kosongkan("kode_pos", &|d| d.kode_pos = None);
    kosongkan("alamat", &|d| d.alamat = None);
    kosongkan("kelamin_id", &|d| d.kelamin_id = None);
    kosongkan("goldar_id", &|d| d.goldar_id = None);
    kosongkan("pernikahan_id", &|d| d.pernikahan_id = None);
    kosongkan("kewarganegaraan", &|d| d.kewarganegaraan = None);
    kosongkan("agama_id", &|d| d.agama_id = None);
    kosongkan("pendidikan_id", &|d| d.pendidikan_id = None);
    kosongkan("pekerjaan_id", &|d| d.pekerjaan_id = None);
    kosongkan("telepon", &|d| d.telepon = None);
    kosongkan("suku_id", &|d| d.suku_id = None);
    kosongkan("bangsa_id", &|d| d.bangsa_id = None);
    kosongkan("bahasa_id", &|d| d.bahasa_id = None);
    hasil
}

/// Data yang seluruh kolom wajibnya terisi dinyatakan lengkap; teks `0` dihitung terisi.
#[test]
fn sukses_domain_pasien_data_lengkap() {
    assert!(domain::data_lengkap(&wajib_penuh()));

    let data = DataWajib {
        rt: Some("0".to_owned()),
        ..wajib_penuh()
    };
    assert!(domain::data_lengkap(&data));
}

/// Satu kolom wajib saja yang kosong sudah cukup menolak verifikasi; teks kosong dihitung belum
/// terisi.
#[test]
fn gagal_domain_pasien_satu_kolom_kosong() {
    let variasi = satu_kolom_kosong(&wajib_penuh());
    assert_eq!(variasi.len(), 21, "setiap kolom wajib diuji");

    for (nama, data) in &variasi {
        assert!(
            !domain::data_lengkap(data),
            "kolom {nama} kosong seharusnya tidak lengkap"
        );
    }

    let data = DataWajib {
        alamat: Some("   ".to_owned()),
        ..wajib_penuh()
    };
    assert!(!domain::data_lengkap(&data), "teks kosong dihitung belum terisi");
}

/// Tipe riwayat diuraikan menjadi jenis dasar dan tindakannya; profesi dan baris SOAP mengikuti
/// jenis dasarnya.
#[test]
fn sukses_domain_pasien_tipe_riwayat() {
    assert_eq!(
        domain::uraikan_tipe("soap_dokter_tambah"),
        ("soap_dokter", Some("tambah"))
    );
    assert_eq!(domain::uraikan_tipe("so_perawat_edit"), ("so_perawat", Some("edit")));
    assert_eq!(domain::uraikan_tipe("rujukan"), ("rujukan", None));

    assert_eq!(domain::profesi("soap_dokter"), "dokter");
    assert_eq!(
        domain::profesi("soap_dokter_edit"),
        "perawat",
        "profesi mengikuti jenis dasar"
    );
    assert_eq!(domain::profesi("so_perawat"), "perawat");

    assert!(domain::punya_detail_soap("soap_dokter"));
    assert!(domain::punya_detail_soap("so_perawat"));
    assert!(!domain::punya_detail_soap("rujukan"));
}
