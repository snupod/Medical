//! Pembantu test modul `bridging`: pengguna berizin, pasien, dan SEP contoh.

use laravel::model::create;
use laravel::testing::prelude::*;

use app::modules::akses::User;
use app::modules::bridging::Sep;
use app::modules::pasien::Pasien;

/// Kunci env proses bersama (`BPJS_*`, `SATUSEHAT_*`, `KEMKES_SIRS_URL`) dan jejak terakhir
/// pada database test bersama: test yang memasang/menghapus env itu dijalankan serial
/// (kuncinya dipegang sampai test selesai) supaya tidak saling menimpa saat paralel.
/// Pemegang kunci menunggu di thread testnya sendiri (bukan pada future), jadi kunci
/// std cukup meski dipakai lintas `.await`.
pub static KUNCI_ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Akun bridging berizin menurut seeder peran.
pub async fn bridging(email: &str) -> laravel::Result<User> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;
    let id = app::testing::pegawai_dengan_peran("Admin", email).await?;
    User::find(id)
        .await?
        .ok_or_else(|| laravel::Error::msg("pengguna hilang"))
}

/// Pengguna tanpa posker apa pun untuk uji 403.
pub async fn tanpa_peran(email: &str) -> laravel::Result<User> {
    create!(User {
        name: "Tanpa Peran".to_owned(),
        email: email.to_owned(),
        password: "rahasia-benar",
    })
    .await
}

/// Pasien contoh dengan nomor BPJS, dibuat lewat rute pendaftaran modul pasien.
pub async fn pasien(app: &Application, pengguna: &User, nama: &str, no_bpjs: &str) -> laravel::Result<Pasien> {
    use app::modules::master::{Goldar, Kelamin, Pernikahan};

    let kelamin = create!(Kelamin {
        nama: "Laki-Laki".to_owned()
    })
    .await?;
    let goldar = create!(Goldar {
        nama: "A".to_owned(),
        rhesus: "positif".to_owned()
    })
    .await?;
    let pernikahan = create!(Pernikahan {
        nama: "Menikah".to_owned()
    })
    .await?;

    app.post("/pasien/store")
        .acting_as(pengguna)
        .form(serde_json::json!({
            "nama": nama,
            "nik": format!("35{:014}", pengguna.id),
            "tgl_lahir": "1990-05-17",
            "kelamin": kelamin.id.to_string(),
            "telepon": "081234567890",
            "alamat": "Jl. Merdeka No. 1",
            "goldar": goldar.id.to_string(),
            "pernikahan": pernikahan.id.to_string(),
        }))
        .await
        .assert_redirect();

    let pasien = Pasien::query()
        .filter(Pasien::nama.eq(nama))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("pasien tidak ada"))?;

    // Nomor BPJS disimpan langsung: kolom ini dipakai pengayaan SEP.
    let mut pasien = pasien;
    pasien.update().no_bpjs(Some(no_bpjs.to_owned())).await?;

    Ok(pasien)
}

/// SEP contoh pada tabel milik modul bridging.
pub async fn sep(no_sep: &str, pasien_id: Option<i64>, status: &str, status_bridging: &str) -> laravel::Result<Sep> {
    create!(Sep {
        no_sep: no_sep.to_owned(),
        no_kartu: "0002742905000123".to_owned(),
        pasien_id,
        pendaftaran_id: None,
        no_rm: Some("000001".to_owned()),
        nama_pasien: "Pasien Uji Sep".to_owned(),
        tanggal_sep: jiff::civil::date(2026, 12, 9),
        jenis_pelayanan: "rajal".to_owned(),
        kelas_rawat: Some("3".to_owned()),
        kode_diagnosa: Some("A06".to_owned()),
        kode_poli: Some("UMU".to_owned()),
        kode_dokter: None,
        no_rujukan: Some("0123R0111223-V0001".to_owned()),
        ppk_rujukan: Some("0123R011".to_owned()),
        tgl_rujukan: Some(jiff::civil::date(2026, 12, 1)),
        asal_rujukan: "1".to_owned(),
        status: status.to_owned(),
        status_bridging: status_bridging.to_owned(),
        catatan: None,
        dibuat_oleh: None,
    })
    .await
}

/// SEP dari nomornya.
pub async fn sep_by_no(no_sep: &str) -> laravel::Result<Sep> {
    Sep::query()
        .filter(Sep::no_sep.eq(no_sep))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("SEP tidak ada"))
}

/// Kunjungan contoh yang sudah difinal, dibuat lewat model modul pendaftaran.
pub async fn kunjungan(pasien_id: i64) -> laravel::Result<i64> {
    Ok(create!(app::modules::pendaftaran::Pendaftaran {
        tanggal_kujungan: "2026-12-09 08:00:00".to_owned(),
        nomor_rm: "RM-UJI".to_owned(),
        pasien_id: Some(pasien_id),
        nomor_register: format!("UJ-{pasien_id}"),
        final_hasil: true,
    })
    .await?
    .id)
}

/// Induk kunjungan panel: poli, dokter, dan penjamin contoh; kembalikan tiga idnya.
pub async fn induk_kunjungan() -> laravel::Result<(i64, i64, i64)> {
    let poli = create!(app::modules::master::Poli {
        nama: "Poli Umum Uji".to_owned(),
        kode: "UMU".to_owned(),
        jenis: "umum".to_owned(),
    })
    .await?;
    let dokter = create!(app::modules::sdm_payroll::Dokter {
        nama: "Dr. Uji Panel".to_owned(),
        nik: "3500123456780001".to_owned(),
        poli: "UMU".to_owned(),
        npwp: String::new(),
        kode: Some("DOK-UJI".to_owned()),
        tgl_masuk: jiff::civil::date(2020, 1, 1),
        kewarganegaraan: "wni".to_owned(),
    })
    .await?;
    let penjamin = create!(app::modules::master::Penjamin {
        nama: "BPJS Kesehatan".to_owned(),
    })
    .await?;

    Ok((poli.id, dokter.id, penjamin.id))
}

/// Kunjungan panel pada `tanggal` (`YYYY-MM-DD`) dengan antrean dan induk lengkap; kembalikan
/// id barisnya.
pub async fn kunjungan_panel(
    pasien_id: i64,
    nomor_register: &str,
    tanggal: &str,
    antrian: &str,
    poli_id: i64,
    dokter_id: i64,
    penjamin_id: i64,
) -> laravel::Result<i64> {
    Ok(create!(app::modules::pendaftaran::Pendaftaran {
        tanggal_kujungan: format!("{tanggal} 08:00:00"),
        nomor_rm: "RM-UJI".to_owned(),
        pasien_id: Some(pasien_id),
        nomor_register: nomor_register.to_owned(),
        poli_id: Some(poli_id),
        dokter_id: Some(dokter_id),
        Penjamin: Some(penjamin_id),
        antrian: Some(antrian.to_owned()),
        final_hasil: true,
    })
    .await?
    .id)
}

/// Jejak bridging contoh dengan hasil yang dipilih; kembalikan idnya.
pub async fn jejak(sistem: &str, endpoint: &str, kode_http: Option<u32>) -> laravel::Result<i64> {
    Ok(create!(app::modules::bridging::BridgingLog {
        sistem: sistem.to_owned(),
        endpoint: Some(endpoint.to_owned()),
        metode: "POST".to_owned(),
        headers: None,
        request: None,
        response: None,
        kode_http,
        durasi_ms: Some(5),
        ip_asal: None,
        user_input: None,
    })
    .await?
    .id)
}

/// Tagihan kasir contoh yang menaungi kunjungan.
pub async fn tagihan_kasir(
    nomor: &str,
    kunjungan: i64,
    terkunci: bool,
    total: f64,
) -> laravel::Result<app::modules::kasir::Tagihan> {
    let tagihan = create!(app::modules::kasir::Tagihan {
        nomor: nomor.to_owned(),
        tanggal: laravel::now().timestamp(),
        jenis: 1,
        pembulatan: laravel::numeric::Decimal::default(),
        potongan: laravel::numeric::Decimal::default(),
        ppn: laravel::numeric::Decimal::default(),
        total: laravel::numeric::Decimal::try_from(total).unwrap_or_default(),
        terkunci,
        dikunci_oleh: None,
        dikunci_pada: None,
    })
    .await?;
    create!(app::modules::kasir::TagihanPendaftaran {
        pembayaran_tagihan_id: tagihan.id,
        pendaftaran_id: kunjungan,
    })
    .await?;

    Ok(tagihan)
}
