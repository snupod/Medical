//! Test murni modul `kernel::izin`, tanpa aplikasi dan tanpa database.

use app::kernel::galat::JenisGalat;
use app::kernel::izin::{IzinPengguna, periksa};

/// Peran dicatat berurutan, izin dari beberapa peran digabung tanpa ganda, dan peran yang belum
/// punya izin tetap tercatat.
#[test]
fn sukses_izin_pengguna_menggabungkan_peran_dan_izin() {
    let izin = IzinPengguna::baru([
        (
            "Kasir".to_owned(),
            vec!["kasir.view".to_owned(), "kasir.transaksi".to_owned()],
        ),
        (
            "Teller".to_owned(),
            vec!["kasir.transaksi".to_owned(), "kasir.deposit".to_owned()],
        ),
        ("Staf Kosong".to_owned(), Vec::new()),
    ]);

    assert_eq!(izin.peran(), ["Kasir", "Teller", "Staf Kosong"]);
    assert_eq!(
        izin.daftar().collect::<Vec<_>>(),
        ["kasir.deposit", "kasir.transaksi", "kasir.view"]
    );
    assert!(izin.boleh("kasir.deposit"));
    assert!(!izin.boleh("lab.hasil_create"));
}

/// Tanpa posisi kerja sama artinya tidak berizin apa pun, dan setiap pengguna tanpa posisi
/// kerja otomatis menjadi superuser.
#[test]
fn sukses_izin_pengguna_kosong_tidak_berizin_apa_pun() {
    let izin = IzinPengguna::default();

    assert_eq!(izin.peran(), [] as [String; 0]);
    assert_eq!(izin.daftar().count(), 0);
    assert!(!izin.boleh("pasien.view"));
}

#[test]
fn sukses_izin_pengguna_periksa_menerima_izin_yang_dipegang() {
    let izin = IzinPengguna::baru([("Kasir".to_owned(), vec!["kasir.view".to_owned()])]);

    assert_eq!(periksa(&izin, "kasir.view"), Ok(()));
}

/// Override per pengguna: izin di luar peran bisa diberi, izin dari peran bisa dicabut,
/// tanpa mengubah daftar perannya.
#[test]
fn sukses_izin_pengguna_override_beri_dan_cabut() {
    let mut izin = IzinPengguna::baru([(
        "Kasir".to_owned(),
        vec!["kasir.view".to_owned(), "kasir.transaksi".to_owned()],
    )]);

    izin.beri("pasien.view");
    izin.cabut("kasir.transaksi");

    assert!(izin.boleh("pasien.view"));
    assert!(!izin.boleh("kasir.transaksi"));
    assert!(izin.boleh("kasir.view"));
    assert_eq!(izin.peran(), ["Kasir"]);
    assert_eq!(izin.daftar().collect::<Vec<_>>(), ["kasir.view", "pasien.view"]);
}

#[test]
fn gagal_izin_pengguna_periksa_menolak_tanpa_izin() {
    let izin = IzinPengguna::default();
    let galat = periksa(&izin, "kasir.view").expect_err("harusnya ditolak");

    assert_eq!(galat.jenis, JenisGalat::TidakBerizin);
    assert_eq!(galat.pesan, "Anda tidak memiliki izin untuk tindakan ini.");
}
