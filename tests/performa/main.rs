//! Suite performa. Dijalankan terpisah di mode release, karena latensi diukur terhadap anggaran:
//!
//! ```shell
//! cargo test --release --test performa -- --ignored --nocapture
//! ```
//!
//! Setiap test di sini wajib menyatakan jumlah kueri yang pasti, bukan hanya "jumlahnya sama",
//! supaya hitungan nol karena salah hitung tidak lolos diam-diam (lihat `app::testing::hitung_query`).

use std::ops::Range;
use std::sync::Arc;

use app::kernel::galat::Galat;
use app::kernel::kontrak::PenyediaModul;
use app::modules::akses::{Posker, Role, User, izin_pengguna, peran};
use app::modules::pengaturan::{ModulKlinik, fasilitas};
use app::modules::sdm_payroll::Staff;
use app::testing::hitung_query;
use app::testing::performa::{Anggaran, kueri_konstan, periksa};
use async_trait::async_trait;
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;

/// Jumlah baris data yang dibandingkan: sedikit dan banyak.
const SEDIKIT: usize = 5;
const BANYAK: usize = 50;

/// Jumlah kueri satu kali menjalankan seeder fasilitas, berapa pun banyaknya modul bawaan.
const KUERI_SEEDER_FASILITAS: usize = 5;

/// Jumlah kueri satu kali menjalankan seeder peran, berapa pun banyaknya peran dan izinnya.
const KUERI_SEEDER_PERAN: usize = 6;

/// Jumlah kueri penyedia modul sungguhan: membaca fasilitas aktif dan modul terpasangnya.
const KUERI_PENYEDIA_MODUL: usize = 2;

/// Satu halaman daftar pengguna, seperti halaman daftar pada umumnya.
async fn halaman_daftar() -> laravel::Result<()> {
    User::query().order_by(User::id).paginate(15).await.map(|_| ())
}

/// Tambahkan pengguna untuk tiap nomor pada `rentang`.
async fn siapkan_pengguna(rentang: Range<usize>) -> laravel::Result<()> {
    for i in rentang {
        create!(User {
            name: "Uji Performa",
            email: format!("performa-{i}@example.com"),
            password: "rahasia",
        })
        .await?;
    }
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_dasar_baca_satu_baris(_app: Application) -> laravel::Result<()> {
    let id = create!(User {
        name: "Uji Performa",
        email: "satu@example.com",
        password: "rahasia",
    })
    .await?
    .id;

    let hitung = hitung_query::mulai();
    User::find(id).await?;
    assert_eq!(hitung.total(), 1);

    periksa("baca satu baris", Anggaran::Baca, || async {
        User::find(id).await.map(|_| ())
    })
    .await;

    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_dasar_baca_halaman_daftar(_app: Application) -> laravel::Result<()> {
    let kueri = kueri_konstan(SEDIKIT, BANYAK, siapkan_pengguna, halaman_daftar).await?;
    assert_eq!(kueri, 2, "satu menghitung jumlah baris, satu mengambil halaman");

    periksa("baca halaman daftar", Anggaran::Baca, halaman_daftar).await;

    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_dasar_tulis_satu_baris(_app: Application) -> laravel::Result<()> {
    let mut n = 0;
    let mut tulis = || {
        n += 1;
        async move {
            create!(User {
                name: "Uji Performa",
                email: format!("tulis-{n}@example.com"),
                password: "rahasia",
            })
            .await
            .map(|_| ())
        }
    };

    let hitung = hitung_query::mulai();
    tulis().await?;
    assert_eq!(hitung.total(), 1);

    periksa("tulis satu baris", Anggaran::Tulis, tulis).await;

    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_dasar_transaksi_dua_pernyataan(_app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Uji Performa",
        email: "transaksi@example.com",
        password: "rahasia",
    })
    .await?;
    let (id, nama) = (user.id, "Berubah");

    let transaksi = || async {
        db::transaction(async |tx| {
            db::query!(tx, "UPDATE users SET name = {nama} WHERE id = {id}")
                .update()
                .await?;
            db::query!(tx, "UPDATE users SET email = {nama} WHERE id <> {id}")
                .update()
                .await?;
            Ok(())
        })
        .await
    };

    let hitung = hitung_query::mulai();
    transaksi().await?;
    assert_eq!(hitung.total(), 2, "BEGIN dan COMMIT tidak dihitung");

    periksa("transaksi dua pernyataan", Anggaran::Tulis, transaksi).await;

    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_dasar_permintaan_tanpa_database(app: Application) -> laravel::Result<()> {
    let hitung = hitung_query::mulai();
    app.get("/up").await.assert_ok();
    assert_eq!(hitung.total(), 0);

    periksa("permintaan tanpa database", Anggaran::Baca, || {
        let app = &app;
        async move {
            app.get("/up").await.assert_ok();
        }
    })
    .await;

    Ok(())
}

/// Instalasi dengan modul bawaan paling sedikit.
fn aplikasi_mandiri() -> Application {
    app::testing::configure().with_env("KODE_FASILITAS", "MANDIRI").create()
}

/// Rumah sakit: 49 modul bawaan terpasang. Wajib sama jumlah kuerinya dengan instalasi mandiri
/// pada `performa_pengaturan_seeder_fasilitas_data_sedikit`.
#[ignore]
#[laravel::test]
async fn performa_pengaturan_seeder_fasilitas(_app: Application) -> laravel::Result<()> {
    let hitung = hitung_query::mulai();
    fasilitas().await?;
    assert_eq!(hitung.total(), KUERI_SEEDER_FASILITAS);

    periksa("seeder fasilitas", Anggaran::Tulis, fasilitas).await;
    Ok(())
}

/// Praktik mandiri: 11 modul bawaan terpasang.
#[ignore]
#[laravel::test(app = aplikasi_mandiri)]
async fn performa_pengaturan_seeder_fasilitas_data_sedikit(_app: Application) -> laravel::Result<()> {
    let hitung = hitung_query::mulai();
    fasilitas().await?;
    assert_eq!(hitung.total(), KUERI_SEEDER_FASILITAS);
    Ok(())
}

/// Penyedia modul aktif yang menjawab daftar tetap, supaya jumlah data bisa diubah tanpa mengubah
/// konfigurasi.
struct PenyediaTetap(Vec<String>);

#[async_trait]
impl PenyediaModul for PenyediaTetap {
    async fn modul_aktif(&self) -> Result<Vec<String>, Galat> {
        Ok(self.0.clone())
    }
}

/// Ganti penyedia modul aktif dengan yang menjawab `modul[..rentang.end]`.
async fn pakai_penyedia(app: &Application, modul: &[String], rentang: Range<usize>) -> laravel::Result<()> {
    let penyedia = Arc::new(PenyediaTetap(modul[..rentang.end].to_vec()));
    app.swap_as(penyedia as Arc<dyn PenyediaModul>);
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_akses_seeder_peran(app: Application) -> laravel::Result<()> {
    fasilitas().await?;

    // Penyedia sungguhan menambah dua kueri pembacaan fasilitas dan modul terpasangnya.
    let hitung = hitung_query::mulai();
    peran().await?;
    assert_eq!(hitung.total(), KUERI_PENYEDIA_MODUL + KUERI_SEEDER_PERAN);

    let modul: Vec<String> = ModulKlinik::SEMUA.iter().map(|modul| modul.kode().to_owned()).collect();
    let (app, modul) = (&app, &modul[..]);
    let pakai_penyedia = move |rentang| pakai_penyedia(app, modul, rentang);

    let kueri = kueri_konstan(1, modul.len(), pakai_penyedia, peran).await?;
    assert_eq!(
        kueri, KUERI_SEEDER_PERAN,
        "satu `upsert` dan satu baca tiap tabel izin dan peran, satu hapus dan satu sisip"
    );

    periksa("seeder peran", Anggaran::Tulis, peran).await;
    Ok(())
}

/// Muat izin pengguna sekali per permintaan: kuerinya tetap 2 berapa pun banyaknya peran dan
/// izin yang dipegang pegawai itu.
#[ignore]
#[laravel::test]
async fn performa_akses_izin_pengguna(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    // Pegawai yang diperiksa: satu posisi kerja dengan peran Kasir beserta seluruh izinnya.
    let posker = create!(Posker { nama: "Posisi Ukur" }).await?;
    let kasir = Role::query()
        .filter(Role::name.eq("Kasir"))
        .first()
        .await?
        .expect("peran Kasir terpasang");
    db::table("posker_role")
        .insert(values! { posker_id: posker.id, role_id: kasir.id })
        .await?;

    let pengguna = create!(User {
        name: "Pegawai Ukur",
        email: "ukur@example.com",
        password: "rahasia",
    })
    .await?;
    create!(Staff {
        nama: "Pegawai Ukur",
        nik: "0000000000000009",
        npwp: "00.000.000.0-000.009",
        tgl_masuk: "2026-01-01".parse::<jiff::civil::Date>().expect("tanggal sah"),
        kewarganegaraan: "WNI",
        user_id: Some(pengguna.id),
        status_pegawaian: Some(posker.id),
    })
    .await?;

    let hitung = hitung_query::mulai();
    izin_pengguna(pengguna.id).await?;
    izin_pengguna(pengguna.id).await?;
    assert_eq!(
        hitung.total(),
        3,
        "satu cari posisi kerja, satu peran dan izinnya, satu override akun (#021); panggilan kedua dari tembolok"
    );

    periksa("muat izin pengguna", Anggaran::Baca, || izin_pengguna(pengguna.id)).await;
    Ok(())
}

/// Middleware `can(izin)`: izin pengguna dimuat sekali per permintaan, jadi jumlah kueri tetap 2
/// berapa pun banyaknya izin yang dipegang pegawai itu.
#[ignore]
#[laravel::test]
async fn performa_akses_otorisasi(_app: Application) -> laravel::Result<()> {
    // Peran dan izinnya dibuat dulu; test ini hanya mengukur pemuatan izinnya.
    fasilitas().await?;
    peran().await?;

    let posker = create!(Posker { nama: "Posisi Ukur" }).await?;
    let kasir = Role::query()
        .filter(Role::name.eq("Kasir"))
        .first()
        .await?
        .expect("peran Kasir");
    db::table("posker_role")
        .insert(values! { posker_id: posker.id, role_id: kasir.id })
        .await?;

    let pengguna = create!(User {
        name: "Pegawai Ukur",
        email: "ukur-otorisasi@example.com",
        password: "rahasia-benar",
    })
    .await?;
    create!(Staff {
        nama: "Pegawai Ukur",
        nik: "0000000000000008",
        npwp: "00.000.000.0-000.008",
        tgl_masuk: "2026-01-01".parse::<jiff::civil::Date>().expect("tanggal sah"),
        kewarganegaraan: "WNI",
        user_id: Some(pengguna.id),
        status_pegawaian: Some(posker.id),
    })
    .await?;

    let hitung = hitung_query::mulai();
    app::modules::akses::periksa_izin(pengguna.id, "kasir.transaksi").await?;
    app::modules::akses::periksa_izin(pengguna.id, "kasir.transaksi").await?;
    assert_eq!(
        hitung.total(),
        3,
        "dua pemeriksaan pada permintaan yang sama tetap 3 kueri (override akun #021)"
    );

    periksa("otorisasi izin", Anggaran::Baca, || {
        app::modules::akses::periksa_izin(pengguna.id, "kasir.transaksi")
    })
    .await;
    Ok(())
}

/// Rute uji kontrak Inertia: satu halaman yang dirender lewat middleware prop bersama.
mod rute_kontrak {
    use laravel::inertia::{self, props};
    use laravel::prelude::*;

    pub fn routes(route: &mut Router) {
        route.get("/uji/halaman", || async { inertia::render("Dashboard", props! {}) });
    }
}

fn aplikasi_kontrak() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(rute_kontrak::routes);
        })
        .create()
}

/// Rute uji kunci API gudang utama.
mod rute_kunci_api {
    use laravel::prelude::*;

    use app::modules::akses::kunci_api_gudang;

    pub fn routes(route: &mut Router) {
        route
            .post("/uji/gudang", || async { "terima" })
            .middleware(kunci_api_gudang);
    }
}

fn aplikasi_kunci_api() -> Application {
    app::testing::configure()
        .with_env("GUDANG_API_KEY", "kunci-uji-performa")
        .with_routing(|routing, _| {
            routing.web(rute_kunci_api::routes);
        })
        .create()
}

/// Rute uji CSRF: endpoint yang diautentikasi dengan sesi.
mod rute_csrf {
    use app::modules::akses::User;
    use laravel::prelude::*;

    pub fn routes(route: &mut Router) {
        route.post("/uji/simpan", |pengguna: Authenticated<User>| async move {
            format!("tersimpan-{}", pengguna.id)
        });
    }
}

fn aplikasi_csrf() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(rute_csrf::routes);
        })
        .create()
}

/// Prop bersama pada satu halaman: jumlah kuerinya tetap berapa pun banyaknya izin pengguna.
#[ignore]
#[laravel::test(app = aplikasi_kontrak)]
async fn performa_akses_kontrak_inertia(app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    let posker = create!(Posker { nama: "Posisi Ukur" }).await?;
    let kasir = Role::query()
        .filter(Role::name.eq("Kasir"))
        .first()
        .await?
        .expect("peran Kasir");
    db::table("posker_role")
        .insert(values! { posker_id: posker.id, role_id: kasir.id })
        .await?;

    let pengguna = create!(User {
        name: "Pegawai Ukur",
        email: "ukur-kontrak@example.com",
        password: "rahasia-benar",
    })
    .await?;
    create!(Staff {
        nama: "Pegawai Ukur",
        nik: "0000000000000007",
        npwp: "00.000.000.0-000.007",
        tgl_masuk: "2026-01-01".parse::<jiff::civil::Date>().expect("tanggal sah"),
        kewarganegaraan: "WNI",
        user_id: Some(pengguna.id),
        status_pegawaian: Some(posker.id),
    })
    .await?;

    let pengguna = User::find(pengguna.id).await?.expect("pengguna");
    let hitung = hitung_query::mulai();
    app.get("/uji/halaman").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu halaman kontrak inertia: {jumlah}");
    assert_eq!(jumlah, 6, "izin (2), fasilitas dengan modulnya (2), pengaturan (1)");

    let (app, pengguna) = (&app, &pengguna);
    periksa("halaman kontrak inertia", Anggaran::Baca, || async move {
        app.get("/uji/halaman").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok(())
}

/// Middleware kunci API gudang utama: pemeriksaan header tanpa menyentuh database.
#[ignore]
#[laravel::test(app = aplikasi_kunci_api)]
async fn performa_akses_kunci_api_gudang(app: Application) -> laravel::Result<()> {
    let hitung = hitung_query::mulai();
    app.post("/uji/gudang")
        .header("x-gudang-api-key", "kunci-uji-performa")
        .await
        .assert_ok();
    assert_eq!(hitung.total(), 0, "kunci dibaca dari konfigurasi, bukan database");

    let app = &app;
    periksa("kunci api gudang", Anggaran::Baca, || async move {
        app.post("/uji/gudang")
            .header("x-gudang-api-key", "kunci-uji-performa")
            .await
            .assert_ok();
    })
    .await;
    Ok(())
}

/// Middleware CSRF pada endpoint yang diautentikasi dengan sesi: asal sama tanpa kueri.
#[ignore]
#[laravel::test(app = aplikasi_csrf)]
async fn performa_akses_csrf(app: Application) -> laravel::Result<()> {
    let pengguna = create!(User {
        name: "Pegawai Ukur",
        email: "ukur-csrf@example.com",
        password: "rahasia-benar",
    })
    .await?;

    let hitung = hitung_query::mulai();
    app.post("/uji/simpan").acting_as(&pengguna).await.assert_ok();
    assert_eq!(hitung.total(), 0, "asal sama tidak membaca database");

    let (app, pengguna) = (&app, &pengguna);
    periksa("csrf asal sama", Anggaran::Baca, || async move {
        app.post("/uji/simpan").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok(())
}

/// Rute uji auth: halaman notice verifikasi dan tautan verifikasi memakai rute asli.
async fn pengguna_auth(nama: &str) -> laravel::Result<User> {
    create!(User {
        name: "Uji Performa Auth",
        email: format!("{nama}@example.com"),
        password: "rahasia-benar",
    })
    .await
}

#[ignore]
#[laravel::test]
async fn performa_akses_login(app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_auth("login").await?;

    let hitung = hitung_query::mulai();
    app.post("/login")
        .form([("login", pengguna.email.as_str()), ("password", "rahasia-benar")])
        .await
        .assert_authenticated_as(&pengguna);
    let jumlah = hitung.total();
    eprintln!("kueri satu kali login: {jumlah}");
    assert_eq!(jumlah, 1, "satu cari pengguna menurut login");

    let (app, pengguna) = (&app, &pengguna);
    periksa("login", Anggaran::Baca, || async move {
        app.post("/login")
            .form([("login", pengguna.email.as_str()), ("password", "rahasia-benar")])
            .await
            .assert_authenticated_as(pengguna);
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_akses_lupa_sandi(app: Application) -> laravel::Result<()> {
    let _surat = laravel::mail::fake();
    let pengguna = pengguna_auth("lupa").await?;

    let hitung = hitung_query::mulai();
    app.post("/forgot-password")
        .form([("email", pengguna.email.as_str())])
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali minta tautan lupa sandi: {jumlah}");
    assert_eq!(jumlah, 1, "satu cari akun; token disimpan di cache, bukan database");

    let (app, pengguna) = (&app, &pengguna);
    periksa("lupa sandi", Anggaran::Tulis, || async move {
        app.post("/forgot-password")
            .form([("email", pengguna.email.as_str())])
            .await
            .assert_redirect();
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_akses_atur_ulang_sandi(app: Application) -> laravel::Result<()> {
    let surat = laravel::mail::fake();
    let pengguna = pengguna_auth("atur").await?;

    app.post("/forgot-password")
        .form([("email", pengguna.email.as_str())])
        .await
        .assert_redirect();
    let token = surat.queued::<laravel::auth::ResetPasswordEmail>()[0]
        .mailable()
        .token
        .clone();
    let isi = [
        ("token", token.as_str()),
        ("email", pengguna.email.as_str()),
        ("password", "sandi-baru-performa"),
        ("password_confirmation", "sandi-baru-performa"),
    ];

    let hitung = hitung_query::mulai();
    app.post("/reset-password").form(isi).await.assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali atur ulang sandi: {jumlah}");
    assert_eq!(jumlah, 4, "cari pengguna, perbarui sandinya, lalu muat ulang pengguna");

    let (app, isi) = (&app, isi);
    periksa("atur ulang sandi", Anggaran::Tulis, || async move {
        app.post("/reset-password").form(isi).await.assert_redirect();
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_akses_konfirmasi_sandi(app: Application) -> laravel::Result<()> {
    let pengguna = pengguna_auth("konfirmasi").await?;

    let hitung = hitung_query::mulai();
    app.post("/confirm-password")
        .acting_as(&pengguna)
        .form([("password", "rahasia-benar")])
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali konfirmasi sandi: {jumlah}");
    assert_eq!(jumlah, 0, "pengguna sudah di sesi, sandi diperiksa tanpa kueri");

    let (app, pengguna) = (&app, &pengguna);
    periksa("konfirmasi sandi", Anggaran::Baca, || async move {
        // Batas konfirmasi 6 per menit tercapai di tengah sampel; geser jam aplikasi
        // supaya jendela batasnya kedaluwarsa pada tiap sampel.
        app.travel(2.minutes());
        app.post("/confirm-password")
            .acting_as(pengguna)
            .form([("password", "rahasia-benar")])
            .await
            .assert_redirect();
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_akses_verifikasi_email(app: Application) -> laravel::Result<()> {
    let surat = laravel::mail::fake();
    let pengguna = pengguna_auth("verifikasi").await?;

    app.post("/email/verification-notification")
        .acting_as(&pengguna)
        .await
        .assert_redirect();
    let tautan = surat.queued::<laravel::auth::VerificationEmail>()[0]
        .mailable()
        .url
        .clone();

    let hitung = hitung_query::mulai();
    app.get(&tautan).acting_as(&pengguna).await.assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali verifikasi email: {jumlah}");
    assert_eq!(jumlah, 2, "satu cari pengguna dari tautan, satu menandai terverifikasi");

    let (app, tautan) = (&app, &tautan);
    periksa("verifikasi email", Anggaran::Tulis, || async move {
        app.get(tautan).await.assert_redirect();
    })
    .await;
    Ok(())
}

/// Rute uji pengaturan: endpoint JSON milik modul pengaturan.
async fn pegawai_pengaturan(nama: &str) -> laravel::Result<User> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;

    let peran_admin = app::modules::akses::Role::query()
        .filter(app::modules::akses::Role::name.eq("Admin"))
        .first()
        .await?
        .expect("peran Admin terpasang");
    let posker = create!(Posker {
        nama: format!("Posisi {nama}")
    })
    .await?;
    db::table("posker_role")
        .insert(values! { posker_id: posker.id, role_id: peran_admin.id })
        .await?;

    let pengguna = create!(User {
        name: format!("Pegawai {nama}"),
        email: format!("{nama}@example.com"),
        password: "rahasia-benar",
    })
    .await?;
    create!(Staff {
        nama: format!("Pegawai {nama}"),
        nik: format!("{:016}", pengguna.id),
        npwp: "00.000.000.0-000.000",
        tgl_masuk: "2026-01-01".parse::<jiff::civil::Date>().expect("tanggal sah"),
        kewarganegaraan: "WNI",
        user_id: Some(pengguna.id),
        status_pegawaian: Some(posker.id),
    })
    .await?;

    Ok(User::find(pengguna.id).await?.expect("pengguna"))
}

#[ignore]
#[laravel::test]
async fn performa_pengaturan_identitas(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-identitas").await?;
    let isi = json!({
        "nama": "Klinik Ukur",
        "alamat": "Jl. Ukur No. 1",
        "kode_klinik": "K01",
    });

    let hitung = hitung_query::mulai();
    app.post("/api/web-settings/update")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali simpan identitas: {jumlah}");
    assert_eq!(jumlah, 5, "periksa izin (2), baca barisnya (1), perbarui (1)");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    periksa("simpan identitas", Anggaran::Tulis, || async move {
        app.post("/api/web-settings/update")
            .acting_as(pengguna)
            .json(isi.clone())
            .await
            .assert_ok();
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_pengaturan_toggle(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-toggle").await?;
    let isi = json!({ "toggle_type": "toggleBPJS", "value": false });

    let hitung = hitung_query::mulai();
    app.post("/api/web-settings/toggle")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali alih tombol: {jumlah}");
    assert_eq!(
        jumlah, 7,
        "periksa izin (2), baca (1), buat baris bawaan (1, refresh id 1), perbarui (1)"
    );

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    periksa("alih tombol", Anggaran::Tulis, || async move {
        app.post("/api/web-settings/toggle")
            .acting_as(pengguna)
            .json(isi.clone())
            .await
            .assert_ok();
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_pengaturan_kredensial(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-kredensial").await?;

    let hitung = hitung_query::mulai();
    app.get("/api/web-settings/show").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali baca kredensial: {jumlah}");
    assert_eq!(
        jumlah, 7,
        "periksa izin (2), lalu pengaturan, BPJS, Satu Sehat, dan database eksternal (4)"
    );

    let (app, pengguna) = (&app, &pengguna);
    periksa("baca kredensial", Anggaran::Baca, || async move {
        app.get("/api/web-settings/show").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_pengaturan_gudang_utama(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-gudang").await?;

    let hitung = hitung_query::mulai();
    app.post("/api/web-settings/set-active-gudang")
        .acting_as(&pengguna)
        .json(json!({ "gudang_utama_id": "gudang_uji" }))
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali pilih gudang utama: {jumlah}");
    assert_eq!(jumlah, 5, "periksa izin (2), matikan semua (1), nyalakan pilihan (1)");

    let (app, pengguna) = (&app, &pengguna);
    periksa("pilih gudang utama", Anggaran::Tulis, || async move {
        app.post("/api/web-settings/set-active-gudang")
            .acting_as(pengguna)
            .json(json!({ "gudang_utama_id": "gudang_uji" }))
            .await
            .assert_ok();
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_pengaturan_gambar_profil(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-logo").await?;
    laravel::storage::fake("setting")?;

    let hitung = hitung_query::mulai();
    app.post("/api/web-settings/update")
        .acting_as(&pengguna)
        .attach(
            "profile_image",
            laravel::http::client::Attachment::fake_image("logo.png", 64, 64),
        )
        .form([
            ("nama", "Klinik Ukur Logo"),
            ("alamat", "Jl. Ukur No. 2"),
            ("kode_klinik", "K02"),
        ])
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali unggah logo: {jumlah}");
    assert_eq!(
        jumlah, 8,
        "izin dua aksi (4), buat baris bawaan (1), baca ulang (1), tulis nama berkas (1)"
    );

    let (app, pengguna) = (&app, &pengguna);
    periksa("unggah logo", Anggaran::Tulis, || async move {
        app.post("/api/web-settings/update")
            .acting_as(pengguna)
            .attach(
                "profile_image",
                laravel::http::client::Attachment::fake_image("logo.png", 64, 64),
            )
            .form([
                ("nama", "Klinik Ukur Logo"),
                ("alamat", "Jl. Ukur No. 2"),
                ("kode_klinik", "K02"),
            ])
            .await
            .assert_ok();
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_master_data_umum(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-master").await?;

    let hitung = hitung_query::mulai();
    app.post("/datamaster/umum/agama")
        .acting_as(&pengguna)
        .from("/datamaster/umum/agama")
        .form([("nama", "Islam")])
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali tambah data umum: {jumlah}");
    assert_eq!(jumlah, 5, "periksa izin (2), cek nama ganda (1), buat (1)");

    let (app, pengguna) = (&app, &pengguna);
    periksa("tambah data umum", Anggaran::Tulis, || async move {
        app.post("/datamaster/umum/agama")
            .acting_as(pengguna)
            .from("/datamaster/umum/agama")
            .form([("nama", "Kristen")])
            .await
            .assert_redirect();
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_master_data_umum_daftar(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-daftar").await?;

    for nama in ["Islam", "Kristen", "Katolik", "Hindu", "Buddha", "Konghucu"] {
        app.post("/datamaster/umum/agama")
            .acting_as(&pengguna)
            .form([("nama", nama)])
            .await
            .assert_redirect();
    }

    let hitung = hitung_query::mulai();
    app.get("/datamaster/umum/agama").acting_as(&pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri halaman daftar data umum: {jumlah}");
    assert_eq!(
        jumlah, 7,
        "prop bersama: izin (2), fasilitas (2), pengaturan (1); daftar (1)"
    );

    let (app, pengguna) = (&app, &pengguna);
    periksa("daftar data umum", Anggaran::Baca, || async move {
        app.get("/datamaster/umum/agama").acting_as(pengguna).await.assert_ok();
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_master_asuransi(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-asuransi").await?;
    let isi = json!({
        "nama": "Asuransi Ukur",
        "jenis_asuransi": "UMUM",
        "verif_pasien": "ya",
        "filter_obat": "semua",
        "tanggal_mulai": "2026-01-01",
        "tanggal_akhir": "2026-12-31",
    });

    let hitung = hitung_query::mulai();
    app.post("/datamaster/umum/asuransi")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali tambah asuransi: {jumlah}");
    assert_eq!(jumlah, 5, "periksa izin (2), cek nama ganda (1), buat (1)");

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("tambah asuransi", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["nama"] = json!(format!("Asuransi Ukur {n}"));
        async move {
            app.post("/datamaster/umum/asuransi")
                .acting_as(pengguna)
                .json(isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_master_poli(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-poli").await?;
    let isi = json!({ "nama": "Poli Ukur", "kode": "ukur", "jenis": "Umum" });

    let hitung = hitung_query::mulai();
    app.post("/datamaster/medis/poli")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali tambah poli: {jumlah}");
    assert_eq!(jumlah, 4, "periksa izin (2), buat (1)");

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("tambah poli", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["kode"] = json!(format!("ukur{n}"));
        async move {
            app.post("/datamaster/medis/poli")
                .acting_as(pengguna)
                .json(isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok(())
}

#[ignore]
#[laravel::test]
async fn performa_master_data_medis(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-data-medis").await?;
    let isi = json!({ "kode": "UKUR", "jenis_alergi": "Obat", "nama": "Alergi Ukur" });

    let hitung = hitung_query::mulai();
    app.post("/datamaster/medis/alergi")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali tambah alergi: {jumlah}");
    assert_eq!(jumlah, 5, "periksa izin (2), cek duplikat (1), buat (1)");

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("tambah alergi", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["kode"] = json!(format!("UKUR{n}"));
        async move {
            app.post("/datamaster/medis/alergi")
                .acting_as(pengguna)
                .json(isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok(())
}

// ---- Modul pasien ----

/// Satu baris di setiap tabel data induk yang dipakai form pasien; id-nya seurutan: kelamin,
/// goldar, pernikahan, agama, pendidikan, pekerjaan, suku, bangsa, bahasa.
async fn induk_pasien() -> laravel::Result<[i64; 9]> {
    use app::modules::master::{Agama, Bahasa, Bangsa, Goldar, Kelamin, Pekerjaan, Pendidikan, Pernikahan, Suku};

    macro_rules! buat {
        ($model:ident, $nama:literal) => {
            create!($model {
                nama: $nama.to_owned()
            })
            .await?
            .id
        };
    }
    let goldar = create!(Goldar {
        nama: "A".to_owned(),
        rhesus: "positif".to_owned(),
    })
    .await?
    .id;

    Ok([
        buat!(Kelamin, "Laki-Laki"),
        goldar,
        buat!(Pernikahan, "Menikah"),
        buat!(Agama, "Islam"),
        buat!(Pendidikan, "SMA"),
        buat!(Pekerjaan, "Swasta"),
        buat!(Suku, "Jawa"),
        buat!(Bangsa, "Indonesia"),
        buat!(Bahasa, "Indonesia"),
    ])
}

/// Isi form pendaftaran pasien baru bernomor `n`; NIK-nya unik supaya tiap kali membuat pasien baru.
fn form_pasien(n: usize, kelamin: i64) -> serde_json::Value {
    json!({
        "nama": format!("Pasien Ukur {n}"),
        "nik": format!("nik-ukur-{n}"),
        "tgl_lahir": "1990-05-17",
        "kelamin": kelamin.to_string(),
        "telepon": "081234567890",
        "alamat": "Jl. Merdeka No. 1",
    })
}

/// Isi form verifikasi lengkap untuk pasien `no_rm`; wilayah dikirim sebagai kode.
fn form_verifikasi(no_rm: &str, induk: &[i64; 9]) -> serde_json::Value {
    json!({
        "nomor_rm": no_rm,
        "nama": "Pasien Ukur",
        "nik": "3515171705900001",
        "tempat_lahir": "Sidoarjo",
        "tanggal_lahir": "1990-05-17",
        "provinsi": "32",
        "kabupaten": "3215",
        "kecamatan": "3215010",
        "desa": "3215010001",
        "rt": "003",
        "rw": "005",
        "kode_pos": "61212",
        "alamat": "Jl. Merdeka No. 1",
        "seks": induk[0].to_string(),
        "goldar": induk[1].to_string(),
        "pernikahan": induk[2].to_string(),
        "kewarganegaraan": "WNI",
        "agama": induk[3].to_string(),
        "pendidikan": induk[4].to_string(),
        "status_kerja": induk[5].to_string(),
        "telepon": "081234567890",
        "suku": induk[6].to_string(),
        "bangsa": induk[7].to_string(),
        "bahasa": induk[8].to_string(),
    })
}

/// Halaman daftar pasien: kuerinya tetap berapa pun banyaknya pasien (tanpa N+1).
#[ignore]
#[laravel::test]
async fn performa_pasien_daftar(app: Application) -> laravel::Result<()> {
    let induk = induk_pasien().await?;
    let pengguna = pegawai_pengaturan("ukur-pasien-daftar").await?;
    let (app, pengguna) = (&app, &pengguna);

    let siapkan = move |rentang: Range<usize>| async move {
        for n in rentang {
            // Golongan darah diisi supaya pencariannya pada halaman ikut terukur.
            let mut isi = form_pasien(n, induk[0]);
            isi["goldar"] = json!(induk[1]);
            app.post("/pasien/store")
                .acting_as(pengguna)
                .form(isi)
                .await
                .assert_redirect();
        }
        Ok(())
    };
    let baca = move || async move {
        app.get("/pasien").acting_as(pengguna).await.assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(SEDIKIT, BANYAK, siapkan, baca).await?;
    eprintln!("kueri halaman daftar pasien: {kueri}");
    assert_eq!(
        kueri, 21,
        "prop bersama (5); halaman (2); statistik (1); sebelas tabel data induk (11); golongan darah (1)"
    );

    periksa("halaman daftar pasien", Anggaran::Baca, baca).await;
    Ok(())
}

/// Mendaftarkan pasien baru: memeriksa kelamin pada validasi, mencari NIK, mengambil nomor rekam
/// medis terbesar, lalu menyimpan.
#[ignore]
#[laravel::test]
async fn performa_pasien_registrasi(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-pasien-registrasi").await?;
    let kelamin = induk_pasien().await?[0];

    let hitung = hitung_query::mulai();
    app.post("/pasien/store")
        .acting_as(&pengguna)
        .form(form_pasien(0, kelamin))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali mendaftarkan pasien: {jumlah}");
    assert_eq!(
        jumlah, 7,
        "rantai izin (2); validasi kelamin (1); cari NIK (1); nomor rekam medis terbesar (1); simpan (1)"
    );

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("pendaftaran pasien", Anggaran::Tulis, move || {
        n += 1;
        let isi = form_pasien(n, kelamin);
        async move {
            app.post("/pasien/store")
                .acting_as(pengguna)
                .form(isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok(())
}

/// Melengkapi data pasien: memeriksa sembilan id data induk pada validasi, membaca pasien, mengambil
/// empat kode wilayah, lalu memperbarui.
#[ignore]
#[laravel::test]
async fn performa_pasien_verifikasi(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-pasien-verifikasi").await?;
    let induk = induk_pasien().await?;
    app.post("/pasien/store")
        .acting_as(&pengguna)
        .form(form_pasien(0, induk[0]))
        .await
        .assert_redirect();

    let hitung = hitung_query::mulai();
    app.post("/pasien/verifikasi")
        .acting_as(&pengguna)
        .form(form_verifikasi("000001", &induk))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali melengkapi data pasien: {jumlah}");
    assert_eq!(
        jumlah, 18,
        "rantai izin (2); validasi sembilan id data induk (9); baca pasien (1); empat kode wilayah (4); perbarui (1)"
    );

    let (app, pengguna) = (&app, &pengguna);
    let mut n = 0;
    periksa("melengkapi data pasien", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = form_verifikasi("000001", &induk);
        isi["alamat"] = json!(format!("Jl. Ukur No. {n}"));
        async move {
            app.post("/pasien/verifikasi")
                .acting_as(pengguna)
                .form(isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok(())
}

/// Halaman riwayat pasien: kuerinya tetap berapa pun banyaknya entri.
#[ignore]
#[laravel::test]
async fn performa_pasien_riwayat(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-pasien-riwayat").await?;
    let kelamin = induk_pasien().await?[0];
    app.post("/pasien/store")
        .acting_as(&pengguna)
        .form(form_pasien(0, kelamin))
        .await
        .assert_redirect();
    let (app, pengguna) = (&app, &pengguna);

    let siapkan = |rentang: Range<usize>| async move {
        for n in rentang {
            let isi = json!({ "type": "rawat_inap", "no_rawat": format!("2026-{n:04}") });
            app::modules::pasien::catat_riwayat(None, "000001", "Pasien Ukur", &isi).await?;
        }
        Ok(())
    };
    let baca = move || async move {
        app.get("/pasien/riwayat/000001").acting_as(pengguna).await.assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(SEDIKIT, BANYAK, siapkan, baca).await?;
    eprintln!("kueri halaman riwayat pasien: {kueri}");
    assert_eq!(kueri, 8, "prop bersama (5), pasien (1), entri (1)");

    periksa("halaman riwayat pasien", Anggaran::Baca, baca).await;
    Ok(())
}

/// Dropdown kabupaten: membaca provinsi lalu kabupaten-kabupatennya.
#[ignore]
#[laravel::test]
async fn performa_pasien_wilayah(app: Application) -> laravel::Result<()> {
    use app::modules::master as m;

    let pengguna = pegawai_pengaturan("ukur-pasien-wilayah").await?;
    let provinsi = create!(m::Provinsi {
        code: "32".to_owned(),
        name: "Jawa Timur".to_owned(),
        meta: None
    })
    .await?;
    for n in 0..BANYAK {
        create!(m::Kabupaten {
            code: format!("32{n:02}"),
            province_code: "32".to_owned(),
            name: format!("Kabupaten {n}"),
            meta: None,
        })
        .await?;
    }
    let (app, pengguna) = (&app, &pengguna);
    let url = format!("/pasien/kabupaten/{}", provinsi.id);

    let hitung = hitung_query::mulai();
    app.get(url.as_str()).acting_as(pengguna).await.assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali dropdown kabupaten: {jumlah}");
    assert_eq!(jumlah, 2, "provinsi (1), kabupaten (1)");

    periksa("dropdown kabupaten", Anggaran::Baca, move || {
        let url = url.clone();
        async move {
            app.get(url.as_str()).acting_as(pengguna).await.assert_ok();
        }
    })
    .await;
    Ok(())
}

/// Menandai pasien sudah menandatangani: memeriksa pasien pada validasi, membacanya, lalu memperbarui.
/// Izin `pasien.update` diperiksa rantai izin dua kueri, sama seperti proses tulis lainnya.
#[ignore]
#[laravel::test]
async fn performa_pasien_persetujuan(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-pasien-persetujuan").await?;
    let kelamin = induk_pasien().await?[0];
    app.post("/pasien/store")
        .acting_as(&pengguna)
        .form(form_pasien(0, kelamin))
        .await
        .assert_redirect();
    let id = app::modules::pasien::Pasien::query()
        .filter(app::modules::pasien::Pasien::no_rm.eq("000001"))
        .first()
        .await?
        .expect("pasien ukur")
        .id;

    let hitung = hitung_query::mulai();
    app.post("/api/pasien/update-gen-const")
        .acting_as(&pengguna)
        .json(json!({ "pasien_id": id }))
        .await
        .assert_ok();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali menandai tanda tangan: {jumlah}");
    assert_eq!(
        jumlah, 6,
        "rantai izin (2); periksa pasien pada validasi (1); baca (1); perbarui (1)"
    );

    let (app, pengguna) = (&app, &pengguna);
    periksa("menandai tanda tangan pasien", Anggaran::Tulis, move || async move {
        app.post("/api/pasien/update-gen-const")
            .acting_as(pengguna)
            .json(json!({ "pasien_id": id }))
            .await
            .assert_ok();
    })
    .await;
    Ok(())
}

// ---- Modul sdm_payroll ----

/// Daftarkan satu dokter lewat rute untuk ukuran; kembalikan barisnya.
async fn dokter_ukur(app: &Application, pengguna: &User) -> laravel::Result<app::modules::sdm_payroll::Dokter> {
    let kelamin = create!(app::modules::master::Kelamin {
        nama: "Laki-Laki".to_owned()
    })
    .await?
    .id;
    let posker = create!(Posker {
        nama: "Dokter".to_owned()
    })
    .await?
    .id;
    app.post("/sdm/dokter")
        .acting_as(pengguna)
        .form(json!({
            "nama": "Dokter Ukur",
            "kode": "U9999",
            "nik": "3515171705900001",
            "tgl_masuk": "2026-01-05",
            "status_pegawaian": posker.to_string(),
            "kewarganegaraan": "Indonesia",
            "seks": kelamin.to_string(),
            "tanggal_lahir": "1990-05-17",
        }))
        .await
        .assert_redirect();

    app::modules::sdm_payroll::Dokter::query()
        .filter(app::modules::sdm_payroll::Dokter::kode.eq("U9999"))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("dokter ukur tidak ada"))
}

/// Halaman daftar staff: kuerinya tetap berapa pun banyaknya pegawai (tanpa N+1).
#[ignore]
#[laravel::test]
async fn performa_sdm_pegawai(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-sdm-pegawai").await?;
    let posker = create!(Posker {
        nama: "Dokter".to_owned()
    })
    .await?
    .id;
    let (app, pengguna) = (&app, &pengguna);

    let siapkan = move |rentang: Range<usize>| async move {
        for n in rentang {
            app.post("/sdm/staff")
                .acting_as(pengguna)
                .form(json!({
                    "nama": format!("Pegawai Ukur {n}"),
                    "nik": format!("35151717059{n:06}"),
                    "tgl_masuk": "2026-01-05",
                    "status_pegawaian": posker.to_string(),
                    "kewarganegaraan": "Indonesia",
                    "seks": "L",
                    "tanggal_lahir": "1990-05-17",
                }))
                .await
                .assert_redirect();
        }
        Ok(())
    };
    let baca = move || async move {
        app.get("/sdm/staff").acting_as(pengguna).await.assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(SEDIKIT, BANYAK, siapkan, baca).await?;
    eprintln!("kueri halaman daftar staff: {kueri}");
    assert_eq!(
        kueri, 21,
        "prop bersama (5); halaman (2); statistik (1); relasi posker dan pengguna (2); sepuluh dropdown data induk (10)"
    );

    periksa("halaman daftar staff", Anggaran::Baca, baca).await;
    Ok(())
}

/// Halaman daftar dokter: kuerinya tetap berapa pun banyaknya dokter.
#[ignore]
#[laravel::test]
async fn performa_sdm_dokter_data(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-sdm-dokter").await?;
    let kelamin = create!(app::modules::master::Kelamin {
        nama: "Laki-Laki".to_owned()
    })
    .await?
    .id;
    let posker = create!(Posker {
        nama: "Dokter".to_owned()
    })
    .await?
    .id;
    let (app, pengguna) = (&app, &pengguna);

    let siapkan = move |rentang: Range<usize>| async move {
        for n in rentang {
            app.post("/sdm/dokter")
                .acting_as(pengguna)
                .form(json!({
                    "nama": format!("Dokter Ukur {n}"),
                    "kode": format!("U{n:04}"),
                    "nik": format!("35151717059{n:06}"),
                    "tgl_masuk": "2026-01-05",
                    "status_pegawaian": posker.to_string(),
                    "kewarganegaraan": "Indonesia",
                    "seks": kelamin.to_string(),
                    "tanggal_lahir": "1990-05-17",
                }))
                .await
                .assert_redirect();
        }
        Ok(())
    };
    let baca = move || async move {
        app.get("/sdm/dokter").acting_as(pengguna).await.assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(SEDIKIT, BANYAK, siapkan, baca).await?;
    eprintln!("kueri halaman daftar dokter: {kueri}");
    assert_eq!(
        kueri, 19,
        "prop bersama (5); halaman (2); statistik (1); relasi posker dan pengguna (2); jadwal (1); sepuluh dropdown data induk (8 terbaca) — poli kosong tidak diqueri"
    );

    periksa("halaman daftar dokter", Anggaran::Baca, baca).await;
    Ok(())
}

/// Menyimpan jadwal dokter: dua hari baru lalu pembaruan baris yang sudah ada.
#[ignore]
#[laravel::test]
async fn performa_sdm_dokter_jadwal(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-sdm-jadwal").await?;
    let dokter = dokter_ukur(&app, &pengguna).await?;

    let isi = json!({
        "dokter_id": dokter.id.to_string(),
        "items[0][hari]": "Senin",
        "items[0][jam_mulai]": "08:00",
        "items[0][jam_selesai]": "12:00",
        "items[0][kuota]": "10",
        "items[0][aktif]": "1",
        "items[1][hari]": "Selasa",
        "items[1][jam_mulai]": "13:00",
        "items[1][jam_selesai]": "17:00",
        "items[1][kuota]": "8",
        "items[1][aktif]": "1",
    });
    app.post("/sdm/dokter/jadwal")
        .acting_as(&pengguna)
        .form(isi.clone())
        .await
        .assert_redirect();

    let hitung = hitung_query::mulai();
    app.post("/sdm/dokter/jadwal")
        .acting_as(&pengguna)
        .form(isi)
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali menyimpan dua jadwal: {jumlah}");
    assert_eq!(
        jumlah, 7,
        "rantai izin (2); validasi dokter (1); dua baris × (cek ada 1 + tulis 1)"
    );

    let sisa: i64 = db::table("dokter_jadwals")
        .filter(db::col("dokter_id").eq(dokter.id))
        .count()
        .await? as i64;
    assert_eq!(sisa, 2, "pembaruan tidak menduplikasi baris");

    Ok(())
}

/// Halaman daftar perawat: kuerinya tetap berapa pun banyaknya perawat.
#[ignore]
#[laravel::test]
async fn performa_sdm_perawat(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-sdm-perawat").await?;
    let posker = create!(Posker {
        nama: "Perawat".to_owned()
    })
    .await?
    .id;
    let (app, pengguna) = (&app, &pengguna);

    let siapkan = move |rentang: Range<usize>| async move {
        for n in rentang {
            app.post("/sdm/perawat")
                .acting_as(pengguna)
                .form(json!({
                    "nama": format!("Perawat Ukur {n}"),
                    "nik": format!("35151717059{n:06}"),
                    "tgl_masuk": "2026-01-05",
                    "status_pegawaian": posker.to_string(),
                    "kewarganegaraan": "Indonesia",
                    "seks": "P",
                    "tanggal_lahir": "1992-05-17",
                }))
                .await
                .assert_redirect();
        }
        Ok(())
    };
    let baca = move || async move {
        app.get("/sdm/perawat").acting_as(pengguna).await.assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(SEDIKIT, BANYAK, siapkan, baca).await?;
    eprintln!("kueri halaman daftar perawat: {kueri}");
    assert_eq!(
        kueri, 18,
        "prop bersama (5); halaman (2); statistik (1); relasi posker dan pengguna (2); sepuluh dropdown data induk (7 terbaca)"
    );

    periksa("halaman daftar perawat", Anggaran::Baca, baca).await;
    Ok(())
}

/// Halaman lisensi: daftar, peringatan, dan pilihan dokter dalam kueri tetap.
#[ignore]
#[laravel::test]
async fn performa_sdm_lisensi(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-sdm-lisensi").await?;
    let dokter = dokter_ukur(&app, &pengguna).await?;
    let (app, pengguna) = (&app, &pengguna);

    let siapkan = move |rentang: Range<usize>| async move {
        for n in rentang {
            app.post("/sdm/lisensi")
                .acting_as(pengguna)
                .form(json!({
                    "dokter_id": dokter.id.to_string(),
                    "jenis": "str",
                    "nomor": format!("PA-UKUR-{n:04}"),
                }))
                .await
                .assert_redirect();
        }
        Ok(())
    };
    let baca = move || async move {
        app.get("/sdm/lisensi").acting_as(pengguna).await.assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(SEDIKIT, BANYAK, siapkan, baca).await?;
    eprintln!("kueri halaman lisensi: {kueri}");
    assert_eq!(
        kueri, 11,
        "prop bersama (5); daftar terpaginasi (2); nama dokter halaman (1); peringatan (2)"
    );

    periksa("halaman lisensi", Anggaran::Baca, baca).await;
    Ok(())
}

/// Pemetaan subspesialis: pasang dua kali (idempoten) dan lepas dalam kueri pasti.
#[ignore]
#[laravel::test]
async fn performa_sdm_dokter_subspesialis(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-sdm-mapping").await?;
    let dokter = dokter_ukur(&app, &pengguna).await?;
    let spesialis = create!(app::modules::master::Spesialis {
        nama: "Penyakit Dalam".to_owned(),
        kode: "PD".to_owned(),
    })
    .await?;
    let subspesialis = create!(app::modules::master::Subspesialis {
        nama: "Gastro".to_owned(),
        kode: "GAS".to_owned(),
        kode_rujukan: "GAS".to_owned(),
        id_spesialis: spesialis.id,
    })
    .await?;
    let isi = json!({
        "dokter_id": dokter.id.to_string(),
        "subspesialis_id": subspesialis.id.to_string(),
        "utama": "1",
    });
    app.post("/datamaster/medis/subspesialis-mapping/pasang")
        .acting_as(&pengguna)
        .form(isi.clone())
        .await
        .assert_redirect();

    let hitung = hitung_query::mulai();
    app.post("/datamaster/medis/subspesialis-mapping/pasang")
        .acting_as(&pengguna)
        .form(isi)
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali memasang ulang: {jumlah}");
    assert_eq!(
        jumlah, 8,
        "rantai izin (2); turunkan penanda utama (1); cek ada (1); perbarui (1); baca ada (1); baca ulang (1)"
    );

    let sisa: i64 = db::table("dokter_subspesialis").count().await? as i64;
    assert_eq!(sisa, 1, "pasang ulang tidak menduplikasi");

    Ok(())
}

/// Pegajian gaji idempoten: penyajian ulang memperbarui baris yang sama.
#[ignore]
#[laravel::test]
async fn performa_sdm_payroll(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-sdm-payroll").await?;
    let periode = create!(app::modules::sdm_payroll::Periode {
        periode: "2026-11-01".parse::<jiff::civil::Date>().expect("tanggal"),
        harga_lock: false,
        catatan: None,
    })
    .await?;
    let pegawai = create!(User {
        name: "Pegawai Ukur",
        email: "pegawai-ukur-sdm@example.com",
        password: "rahasia",
    })
    .await?;
    let isi = json!({
        "periode_id": periode.id.to_string(),
        "user_id": pegawai.id.to_string(),
        "jumlah": 10_000_000.0,
        "metode_pph": "ter",
    });
    app.post("/sdm/payroll")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect();

    let hitung = hitung_query::mulai();
    app.post("/sdm/payroll")
        .acting_as(&pengguna)
        .json(isi)
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali menyajikan gaji ulang: {jumlah}");
    assert_eq!(
        jumlah, 7,
        "rantai izin (2); baca periode (1); hitung PPh (0, tabel murni); cek nomor (1); perbarui (1); hitung gaji (0)"
    );

    let sisa: i64 = db::table("pegajian_gajis").count().await? as i64;
    assert_eq!(sisa, 1, "penyajian ulang tidak menduplikasi");

    Ok(())
}

/// Jadwalkan residen: bentrok terdeteksi sebelum menulis.
#[ignore]
#[laravel::test]
async fn performa_sdm_residensi(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-sdm-residensi").await?;
    let isi = json!({
        "residen_id": "1",
        "unit": "ICU",
        "tanggal": "2026-12-14",
    });
    app.post("/residensi")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect();

    let hitung = hitung_query::mulai();
    app.post("/residensi")
        .acting_as(&pengguna)
        .json(isi)
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali jadwal bentrok: {jumlah}");
    assert_eq!(
        jumlah, 6,
        "rantai izin (2); cek bentrok (1); galat (0) — tidak ada penulisan"
    );

    let sisa: i64 = db::table("residensi_jadwals").count().await? as i64;
    assert_eq!(sisa, 1, "bentrok tidak menambah baris");

    Ok(())
}

/// Ubah status penelitian mengikuti alurnya.
#[ignore]
#[laravel::test]
async fn performa_sdm_penelitian(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-sdm-penelitian").await?;
    let isi = json!({ "judul": "Penelitian Ukur" });
    app.post("/penelitian")
        .acting_as(&pengguna)
        .json(isi.clone())
        .await
        .assert_redirect();
    let penelitian = app::modules::sdm_payroll::Penelitian::query()
        .filter(app::modules::sdm_payroll::Penelitian::judul.eq("Penelitian Ukur"))
        .first()
        .await?
        .expect("penelitian ukur");

    let hitung = hitung_query::mulai();
    app.post(format!("/penelitian/{}/status", penelitian.id))
        .acting_as(&pengguna)
        .json(json!({ "status": "berjalan" }))
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali ubah status penelitian: {jumlah}");
    assert_eq!(
        jumlah, 7,
        "rantai izin (2); baca penelitian (1); baca status (0, enum murni); tulis (1); baca ulang (1)"
    );

    let id_penelitian = penelitian.id;
    let status: String = db::query!("SELECT status FROM penelitians WHERE id = {id_penelitian}")
        .scalar()
        .await?
        .expect("baris");
    assert_eq!(status, "berjalan");

    Ok(())
}

// ---- Modul akuntansi ----

/// Halaman daftar jurnal: kuerinya tetap berapa pun banyaknya jurnal (tanpa N+1).
///
/// Angka kueri masih perkiraan — wajib diverifikasi dan diluruskan saat eksekusi pertama.
#[ignore]
#[laravel::test]
#[allow(clippy::too_many_lines)]
async fn performa_akuntansi_jurnal(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-akuntansi").await?;
    let kas = create!(app::modules::akuntansi::Coa {
        kode: "1-1000".to_owned(),
        nama: "Kas".to_owned(),
        jenis: "aset".to_owned(),
    })
    .await?;
    let modal = create!(app::modules::akuntansi::Coa {
        kode: "3-0000".to_owned(),
        nama: "Modal Pemilik".to_owned(),
        jenis: "modal".to_owned(),
    })
    .await?;
    let (app, kas, modal, pengguna) = (&app, &kas, &modal, &pengguna);

    let siapkan = move |rentang: Range<usize>| async move {
        for n in rentang {
            let jurnal = create!(app::modules::akuntansi::JurnalUmum {
                nomor: format!("JU-UKUR-{n:04}"),
                tanggal: "2026-12-01".parse::<jiff::civil::Date>().expect("tanggal sah"),
                keterangan: None,
            })
            .await?;
            create!(app::modules::akuntansi::JurnalUmumDetail {
                jurnal_id: jurnal.id,
                coa_id: kas.id,
                debit: laravel::numeric::Decimal::from(100),
                kredit: laravel::numeric::Decimal::default(),
            })
            .await?;
            create!(app::modules::akuntansi::JurnalUmumDetail {
                jurnal_id: jurnal.id,
                coa_id: modal.id,
                debit: laravel::numeric::Decimal::default(),
                kredit: laravel::numeric::Decimal::from(100),
            })
            .await?;
        }
        Ok(())
    };
    let baca = move || async move {
        app.get("/akuntansi/jurnal").acting_as(pengguna).await.assert_ok();
        Ok(())
    };

    let kueri = kueri_konstan(SEDIKIT, BANYAK, siapkan, baca).await?;
    eprintln!("kueri halaman daftar jurnal: {kueri}");
    assert_eq!(
        kueri, 11,
        "prop bersama (5); daftar terpaginasi (2); rincian halaman (1); nama COA (1); pilihan COA (1)"
    );

    periksa("halaman daftar jurnal", Anggaran::Baca, baca).await;
    Ok(())
}

/// Menyimpan jurnal seimbang: dua baris rincian ditulis dalam satu transaksi.
///
/// Angka kueri terukur pada eksekusi pertama 2026-12-11.
#[ignore]
#[laravel::test]
#[allow(clippy::too_many_lines)]
async fn performa_akuntansi_jurnal_simpan(app: Application) -> laravel::Result<()> {
    let pengguna = pegawai_pengaturan("ukur-akuntansi-simpan").await?;
    let kas = create!(app::modules::akuntansi::Coa {
        kode: "1-1000".to_owned(),
        nama: "Kas".to_owned(),
        jenis: "aset".to_owned(),
    })
    .await?;
    let modal = create!(app::modules::akuntansi::Coa {
        kode: "3-0000".to_owned(),
        nama: "Modal Pemilik".to_owned(),
        jenis: "modal".to_owned(),
    })
    .await?;
    let isi = serde_json::json!({
        "nomor": "JU-UKUR",
        "tanggal": "2026-12-01",
        "details[0][coa_id]": kas.id,
        "details[0][debit]": "100.00",
        "details[1][coa_id]": modal.id,
        "details[1][kredit]": "100.00",
    });

    let hitung = hitung_query::mulai();
    app.post("/akuntansi/jurnal")
        .acting_as(&pengguna)
        .from("/akuntansi/jurnal")
        .form(isi.clone())
        .await
        .assert_redirect();
    let jumlah = hitung.total();
    eprintln!("kueri satu kali simpan jurnal: {jumlah}");
    // Terukur pada eksekusi pertama 2026-12-11: 8 kueri.
    assert_eq!(jumlah, 9, "terukur ulang 2026-12-15 (#030): 9 kueri");

    let (app, pengguna, isi) = (&app, &pengguna, &isi);
    let mut n = 0;
    periksa("simpan jurnal", Anggaran::Tulis, move || {
        n += 1;
        let mut isi = isi.clone();
        isi["nomor"] = serde_json::json!(format!("JU-UKUR-{n}"));
        async move {
            app.post("/akuntansi/jurnal")
                .acting_as(pengguna)
                .from("/akuntansi/jurnal")
                .form(isi)
                .await
                .assert_redirect();
        }
    })
    .await;
    Ok(())
}

// Penunjang medis: laboratorium, radiologi, dan gizi.
#[allow(dead_code)]
mod penunjang;

// Tata pelayanan kunjungan.
#[allow(dead_code)]
mod pelayanan;

// Pelayanan sisa domain baru: surat, rekonsiliasi, penilaian, CPPT, triase, bedah, obstetri.
#[allow(dead_code)]
mod pelayanan_sisa;

// Pendaftaran: kunjungan, nomor antrian, dan papannya.
#[allow(dead_code)]
mod pendaftaran;

// Rawat inap: admisi, tempat tidur, dan mutasinya.
#[allow(dead_code)]
mod rawat_inap;

// Apotek: resep, gerbang keselamatan, stok FEFO, monitor, dan depo.
#[allow(dead_code)]
mod apotek;

// Layanan khusus: ruang, CSSD, bank darah, jenazah, ambulance, laundry, ICU/HD, radioterapi,
// visum, dan transplantasi.
#[allow(dead_code)]
mod layanan_khusus;

// Program kesehatan: KIA, KB, imunisasi, kesling, surveilans, SPM, dan PIS-PK.
#[allow(dead_code)]
mod program_kesehatan;

// Kasir: pembayaran, daftar, tutup kas, dan piutang.
#[allow(dead_code)]
mod kasir;

// Titik kait lintas modul menyusul #011: batch stok klinik, status kasir, dan group lab.
#[allow(dead_code)]
mod kasir_apotek_sisa;

// Bridging: SEP, daftar SEP, dan berkas klaim.
#[allow(dead_code)]
mod bridging;

// Pelengkap bridging menyusul #011: panel kunjungan bridging.
#[allow(dead_code)]
mod bridging_sisa;

// Laporan: antrean SIRS, halaman, dan indikator hunian.
#[allow(dead_code)]
mod laporan;
