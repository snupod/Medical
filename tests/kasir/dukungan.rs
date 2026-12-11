//! Pembantu test modul `kasir`: pengguna berizin, pasien, dan kunjungan contoh.

use laravel::model::create;
use laravel::testing::prelude::*;

use app::modules::akses::User;
use app::modules::kasir::{Deposit, Kasir, Tagihan};
use app::modules::pasien::Pasien;
/// Akun kasir berizin menurut seeder peran.
pub async fn kasir(email: &str) -> laravel::Result<User> {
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

/// Pasien pertama pada database test untuk uji kasir; dibuat lewat rute pendaftaran.
pub async fn pasien(app: &Application, pengguna: &User) -> laravel::Result<Pasien> {
    app.post("/pasien/store")
        .acting_as(pengguna)
        .form(serde_json::json!({
            "nama": "Pasien Uji Kasir",
            "nik": format!("35{:014}", pengguna.id),
            "tgl_lahir": "1990-05-17",
            "kelamin": kelamin_l().await?.to_string(),
            "telepon": "081234567890",
            "alamat": "Jl. Merdeka No. 1",
            "goldar": goldar().await?.to_string(),
            "pernikahan": pernikahan().await?.to_string(),
        }))
        .await
        .assert_redirect();

    Pasien::query()
        .filter(Pasien::nama.eq("Pasien Uji Kasir"))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("pasien tidak ada"))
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

/// Faktur kasir tersimpan beserta rinciannya untuk uji pembayaran.
pub struct Faktur {}

/// Faktur yang akan dibayar dibuat oleh POST pembayaran itu sendiri; penanda
/// awal ini sengaja tidak menulis baris apa pun (pratinjau membaca rincian
/// dari data yang dikirim, dan pembayaran menolak kode faktur yang sudah ada).
pub async fn faktur_dan_rincian(
    _kode_faktur: &str,
    _no_rm: &str,
    _tanggal: jiff::civil::Date,
) -> laravel::Result<Faktur> {
    Ok(Faktur {})
}

/// Faktur apotek menunggu kasir dengan `kode_faktur` yang sama seperti faktur kasirnya.
pub async fn faktur_apotek(
    kode_faktur: &str,
    no_rm: &str,
    tanggal: jiff::civil::Date,
) -> laravel::Result<app::modules::apotek::Apotek> {
    create!(app::modules::apotek::Apotek {
        kode_faktur: kode_faktur.to_owned(),
        no_rm: Some(no_rm.to_owned()),
        pasien_id: None,
        no_rawat: None,
        nama: "Pasien Uji Kasir".to_owned(),
        alamat: None,
        tanggal,
        jenis_resep: "resep".to_owned(),
        jenis_rawat: "RAWAT JALAN".to_owned(),
        poli: None,
        poli_id: None,
        dokter: None,
        dokter_id: None,
        penjamin: "UMUM".to_owned(),
        penjamin_id: None,
        embalase_poin: laravel::numeric::Decimal::default(),
        sub_total: laravel::numeric::Decimal::from(25_000),
        embis_total: laravel::numeric::Decimal::default(),
        total: laravel::numeric::Decimal::from(25_000),
        note_apotek: None,
        status_kasir: 0,
    })
    .await
}

/// Satu baris tindakan SOAP dokter yang menunggu kasir untuk kunjungan `no_rawat`.
pub async fn tindakan_soap(
    no_rawat: &str,
    jenis_tindakan: &str,
) -> laravel::Result<app::modules::pelayanan::SoapDokterTindakan> {
    create!(app::modules::pelayanan::SoapDokterTindakan {
        nomor_rm: "000005".to_owned(),
        nama: "Pasien Uji Kasir".to_owned(),
        no_rawat: no_rawat.to_owned(),
        seks: "L".to_owned(),
        penjamin: "Umum".to_owned(),
        jenis_tindakan: Some(jenis_tindakan.to_owned()),
        harga: Some("25000".to_owned()),
    })
    .await
}

/// Id data induk minimal untuk form pendaftaran pasien.
async fn kelamin_l() -> laravel::Result<i64> {
    Ok(data_induk().await?.0)
}

/// Data induk minimal: satu kelamin, golongan darah, dan pernikahan; id pertamanya.
async fn data_induk() -> laravel::Result<(i64, i64, i64)> {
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

    Ok((kelamin.id, goldar.id, pernikahan.id))
}

async fn goldar() -> laravel::Result<i64> {
    Ok(data_induk().await?.1)
}

async fn pernikahan() -> laravel::Result<i64> {
    Ok(data_induk().await?.2)
}

/// Deposit saldo awal pasien.
pub async fn deposit(nomor: &str, pasien_id: i64, nominal: f64) -> laravel::Result<Deposit> {
    let saldo = nominal;
    create!(Deposit {
        nomor: nomor.to_owned(),
        pasien_id: Some(pasien_id),
        jenis: "setor".to_owned(),
        nominal: laravel::numeric::Decimal::try_from(nominal).unwrap_or_default(),
        saldo: laravel::numeric::Decimal::try_from(saldo).unwrap_or_default(),
        tanggal: laravel::now().timestamp(),
        referensi: None,
        petugas: None,
    })
    .await
}

/// Tagihan terkunci contoh untuk uji deposit bayar dan VA.
pub async fn tagihan(nomor: &str, terkunci: bool, total: f64) -> laravel::Result<Tagihan> {
    let tagihan = create!(Tagihan {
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
    create!(app::modules::kasir::TagihanKomponen {
        pembayaran_tagihan_id: tagihan.id,
        kategori: "administrasi".to_owned(),
        total: laravel::numeric::Decimal::try_from(total).unwrap_or_default(),
    })
    .await?;
    Ok(tagihan)
}

/// Saldo kas harian untuk uji tutup kas.
pub async fn kasir_harian(
    tanggal: jiff::civil::Date,
    total: f64,
    metode: &str,
    nominal: f64,
) -> laravel::Result<Kasir> {
    create!(Kasir {
        kode_faktur: format!("TND-{tanggal}-{}", &laravel::str::Ulid::new().to_string()[..20]),
        no_rawat: None,
        pasien_id: None,
        no_rm: "RM-TUTUP".to_owned(),
        nama: "Pasien Tutup".to_owned(),
        sex: None,
        usia: None,
        alamat: None,
        poli_id: None,
        poli: "Poli Umum".to_owned(),
        dokter_id: None,
        dokter: None,
        jenis_perawatan: "Rawat Jalan".to_owned(),
        penjamin_id: None,
        penjamin: "Umum".to_owned(),
        tanggal,
        sub_total: laravel::numeric::Decimal::try_from(total).unwrap_or_default(),
        potongan_harga: laravel::numeric::Decimal::default(),
        administrasi: laravel::numeric::Decimal::default(),
        materai: laravel::numeric::Decimal::default(),
        total: laravel::numeric::Decimal::try_from(total).unwrap_or_default(),
        kembalian: laravel::numeric::Decimal::default(),
        payment_method_1: Some(metode.to_owned()),
        payment_nominal_1: Some(laravel::numeric::Decimal::try_from(nominal).unwrap_or_default()),
        payment_type_1: None,
        payment_ref_1: None,
    })
    .await
}
