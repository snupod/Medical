//! Test logika murni modul `rawat_inap` (tanpa aplikasi dan database).

use app::modules::rawat_inap::domain::{CaraKeluar, TitikRekonsiliasi};

/// Cara keluar mempertahankan nilai dan label aplikasi lama, dan dibaca balik dari nilai
/// database-nya.
#[test]
fn cara_keluar_mempertahankan_nilai_lama() {
    assert_eq!(CaraKeluar::Sembuh.nilai(), "sembuh");
    assert_eq!(CaraKeluar::BelumSembuh.nilai(), "belum_sembuh");
    assert_eq!(
        CaraKeluar::PulangAtasPermintaanSendiri.nilai(),
        "pulang_atas_permintaan_sendiri"
    );
    assert_eq!(CaraKeluar::Meninggal.label(), "Meninggal");
    assert_eq!(CaraKeluar::Rujuk.label(), "Dirujuk");

    assert_eq!(CaraKeluar::dari("rujuk"), Some(CaraKeluar::Rujuk));
    assert_eq!(CaraKeluar::dari("meninggal"), Some(CaraKeluar::Meninggal));
    assert_eq!(CaraKeluar::dari("hantu"), None);
}

/// Daftar cara keluar lengkap untuk select, urut seperti enum aplikasi lama.
#[test]
fn daftar_cara_keluar_lengkap() {
    let daftar = CaraKeluar::daftar();
    assert_eq!(daftar.len(), 6);
    assert_eq!(daftar[0]["value"], "sembuh");
    assert_eq!(daftar[4]["value"], "pulang_atas_permintaan_sendiri");
    assert_eq!(daftar[5]["value"], "meninggal");
}

/// Tiga titik rekonsiliasi mempertahankan nilai dan labelnya, dan dibaca balik dari nilai
/// database-nya.
#[test]
fn titik_rekonsiliasi_tiga_titik() {
    assert_eq!(TitikRekonsiliasi::Admisi.nilai(), "admisi");
    assert_eq!(TitikRekonsiliasi::Discharge.nilai(), "discharge");
    assert_eq!(TitikRekonsiliasi::Transfer.nilai(), "transfer");
    assert_eq!(TitikRekonsiliasi::Discharge.label(), "Discharge");

    assert_eq!(TitikRekonsiliasi::dari("admisi"), Some(TitikRekonsiliasi::Admisi));
    assert_eq!(TitikRekonsiliasi::dari("transfer"), Some(TitikRekonsiliasi::Transfer));
    assert_eq!(TitikRekonsiliasi::dari("tengah"), None);

    let daftar = TitikRekonsiliasi::daftar();
    assert_eq!(daftar.len(), 3);
    assert_eq!(daftar[1]["value"], "discharge");
}
