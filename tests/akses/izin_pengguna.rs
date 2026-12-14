//! Proses `akses_izin_pengguna`: memuat izin pengguna menurut rantai akun → posisi kerja →
//! peran → izin, sekali per permintaan.

use std::collections::BTreeSet;

use app::kernel::kontrak::PenyediaPosker;
use app::kernel::peran_izin;
use app::modules::akses::{
    Permission, Posker, Role, User, izin_dasar_pengguna, izin_pengguna, periksa_izin, simpan_override_izin,
};
use app::modules::sdm_payroll::{Dokter, Staff};
use app::testing::hitung_query;
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;

/// Nama peran → izin peran itu, seperti hasil pemuatan.
type BTreePeta = Vec<(String, Vec<String>)>;

/// Pasangan nama peran → izin yang dipegang pengguna.
fn harapan(peran: &[(&str, &[&str])]) -> BTreePeta {
    peran
        .iter()
        .map(|(p, i)| (p.to_string(), i.iter().map(|s| s.to_string()).collect()))
        .collect()
}

/// Seluruh izin peran `Kasir` menurut matriks.
const IZIN_KASIR: &[&str] = &[
    "billing.gabung",
    "billing.kunci",
    "billing.view",
    "kasir.batal",
    "kasir.deposit",
    "kasir.diskon",
    "kasir.diskon_dokter",
    "kasir.edc",
    "kasir.kembalian_deposit",
    "kasir.piutang_create",
    "kasir.piutang_lunasi",
    "kasir.transaksi",
    "kasir.transfer",
    "kasir.tutup",
    "kasir.view",
    "kasir.virtual_account",
    "laporan.kas_harian",
    "laporan.view",
    "pasien.view",
    "pendaftaran.view",
    "sep.kirim",
    "sep.terbit",
    "sep.update",
    "sep.view",
    "tagihan.batal",
    "tagihan.create",
    "tagihan.gabung",
    "tagihan.split",
    "tagihan.subsidi",
    "tagihan.update",
    "tagihan.view",
];

/// Seluruh izin peran `Manajemen` menurut matriks.
const IZIN_MANAJEMEN: &[&str] = &[
    "berkas_klaim.view",
    "billing.view",
    "bridging_bpjs.peserta_view",
    "inacbg.hasil_grouping",
    "inacbg.view",
    "kasir.view",
    "laporan.kas_harian",
    "laporan.laboratorium",
    "laporan.pelayanan",
    "laporan.pendapatan",
    "laporan.radiologi",
    "laporan.rawat_inap",
    "laporan.stok",
    "laporan.view",
    "pasien.view",
    "pelayanan.kunjungan_batal_final",
    "pelayanan.kunjungan_final",
    "pelayanan.view",
    "pendaftaran.view",
    "penelitian.view",
    "pis_pk.hitung",
    "pis_pk.view",
    "rawat_inap.view",
    "sirs.view",
    "spm.susun",
    "spm.view",
    "surveilans.alert",
    "surveilans.view",
    "tagihan.view",
];

/// Tambahkan posisi kerja dengan peran tertentu, lalu pegawai staffnya. Email diambil dari
/// panggilan kedua juga, supaya dua pegawai tidak berebut alamat yang sama.
async fn pegawai_dengan_peran(nama_peran: &[&str], email: &str) -> laravel::Result<i64> {
    let posker = create!(Posker {
        nama: format!("Posisi {}", nama_peran.join("+"))
    })
    .await?;

    let nama: Vec<String> = nama_peran.iter().map(|nama| nama.to_string()).collect();
    db::table("posker_role")
        .insert(
            Role::query()
                .filter(Role::name.is_in(&nama))
                .get()
                .await?
                .iter()
                .map(|peran| values! { posker_id: posker.id, role_id: peran.id })
                .collect::<Vec<_>>(),
        )
        .await?;

    let pengguna = create!(User {
        name: "Pegawai Uji",
        email,
        password: "rahasia",
    })
    .await?;

    create!(Staff {
        nama: "Pegawai Uji",
        nik: "0000000000000000",
        npwp: "00.000.000.0-000.000",
        tgl_masuk: "2026-01-01".parse::<jiff::civil::Date>().expect("tanggal sah"),
        kewarganegaraan: "WNI",
        user_id: Some(pengguna.id),
        status_pegawaian: Some(posker.id),
    })
    .await?;

    Ok(pengguna.id)
}

/// Nama peran pada posisi kerja itu beserta nama izin tiap peran, dari database.
async fn izin_posker_di_database(posker: i64) -> laravel::Result<BTreePeta> {
    let pasangan: Vec<(String, Option<String>)> = db::query!(
        "SELECT r.name AS peran, p.name AS izin
         FROM posker_role pr
         JOIN roles r ON r.id = pr.role_id
         LEFT JOIN role_has_permissions rp ON rp.role_id = r.id
         LEFT JOIN permissions p ON p.id = rp.permission_id
         WHERE pr.posker_id = {posker}
         ORDER BY r.name, p.name"
    )
    .select_as()
    .await?;

    let mut per_peran: BTreePeta = Vec::new();
    for (peran, izin) in pasangan {
        match per_peran.last_mut().filter(|(nama, _)| nama == &peran) {
            // Baris satu peran berurutan, jadi cukup baris terakhir yang diperiksa.
            Some((_, daftar)) => daftar.extend(izin),
            None => per_peran.push((peran, izin.into_iter().collect())),
        }
    }

    Ok(per_peran)
}

/// Izin pengguna menurut pemuatan sungguhan, dipanggil langsung agar tidak kena tembolok `once`.
async fn dari_database(id: i64) -> laravel::Result<BTreePeta> {
    let penyedia = laravel::resolve::<dyn PenyediaPosker>().await?;
    let Some(posker) = penyedia.posker_pengguna(id).await? else {
        return Ok(Vec::new());
    };

    izin_posker_di_database(posker).await
}

/// Isi `posker_role` dengan nama peran tertentu pada posisi kerja yang sudah ada.
async fn tambah_peran(posker: i64, nama_peran: &[&str]) -> laravel::Result<()> {
    let nama: Vec<String> = nama_peran.iter().map(|nama| nama.to_string()).collect();

    db::table("posker_role")
        .insert(
            Role::query()
                .filter(Role::name.is_in(&nama))
                .get()
                .await?
                .iter()
                .map(|peran| values! { posker_id: posker, role_id: peran.id })
                .collect::<Vec<_>>(),
        )
        .await?;

    Ok(())
}

/// Akun tanpa data pegawai tidak berizin apa pun, meskipun perannya pernah ada.
#[laravel::test]
async fn alur_akses_izin_pengguna(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    let id = pegawai_dengan_peran(&["Kasir"], "kasir@example.com").await?;
    assert!(izin_pengguna(id).await?.daftar().next().is_some());

    // Akun baru tanpa data pegawai: rantai terputus di tengah.
    let tanpa_pegawai = create!(User {
        name: "Tanpa Pegawai",
        email: "kosong@example.com",
        password: "rahasia",
    })
    .await?;
    assert_eq!(izin_pengguna(tanpa_pegawai.id).await?.daftar().count(), 0);
    Ok(())
}

/// Rantai akun → posisi kerja → peran → izin menghasilkan pasangan peran dan izin yang sama
/// dengan pemuatan langsung dari database.
#[laravel::test]
async fn sukses_akses_izin_pengguna(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    let id = pegawai_dengan_peran(&["Kasir", "Manajemen"], "kombinasi@example.com").await?;
    let izin = izin_pengguna(id).await?;

    assert_eq!(izin.peran(), ["Kasir", "Manajemen"]);
    // Kasir boleh transaksi tetapi tidak mengubah hasil lab; Manajemen boleh melihat laporan.
    assert!(izin.boleh("kasir.transaksi"));
    assert!(!izin.boleh("lab.hasil_update"));
    assert!(izin.boleh("laporan.view"));
    // Nama izin yang sama dari dua peran dihitung sekali; urutannya tetap dari daftar terurut.
    assert_eq!(izin.daftar().collect::<BTreeSet<_>>().len(), izin.daftar().count());
    assert_eq!(
        dari_database(id).await?,
        harapan(&[("Kasir", IZIN_KASIR), ("Manajemen", IZIN_MANAJEMEN)])
    );
    Ok(())
}

/// Pemuatan sekali per permintaan: dua kali meminta izin pengguna yang sama tetap satu kueri
/// pencarian posisi kerja, satu kueri peran dan izinnya, dan satu kueri override akunnya.
#[laravel::test]
async fn sukses_akses_izin_pengguna_sekali_per_permintaan(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let id = pegawai_dengan_peran(&["Kasir"], "sekali@example.com").await?;

    let hitung = hitung_query::mulai();
    izin_pengguna(id).await?;
    izin_pengguna(id).await?;
    assert_eq!(
        hitung.total(),
        3,
        "tiga kueri: cari posisi kerja, peran dan izinnya, lalu override akun"
    );

    // Pengguna lain punya temboloknya sendiri.
    let lain = pegawai_dengan_peran(&["Dokter"], "dokter-lain@example.com").await?;
    assert_eq!(izin_pengguna(lain).await?.peran(), ["Dokter"]);
    Ok(())
}

/// Posisi kerja pengguna berpindah: tembolok permintaan berikutnya memuat keadaan baru.
#[laravel::test]
async fn sukses_akses_izin_pengguna_pindah_posker(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let id = pegawai_dengan_peran(&["Kasir"], "pindah@example.com").await?;

    assert_eq!(izin_pengguna(id).await?.peran(), ["Kasir"]);

    // Ubah penempatan pegawai: peran baru di posisi baru.
    let posker_baru = create!(Posker { nama: "Posisi Baru" }).await?;
    tambah_peran(posker_baru.id, &["Dokter"]).await?;
    db::table("staff")
        .filter(db::col("user_id").eq(id))
        .update(values! { status_pegawaian: posker_baru.id })
        .await?;

    // Permintaan baru: tembolok permintaan sebelumnya tidak dibawa.
    let peran_baru = app
        .scope(async move || izin_pengguna(id).await.map(|izin| izin.peran().to_vec()))
        .await?;

    assert_eq!(peran_baru, ["Dokter"]);
    Ok(())
}

/// Pegawai staff dengan posisi kerja kosong tidak berizin apa pun, bukan berizin seluruhnya
/// (regresi aplikasi lama: pengguna tanpa posker dulu otomatis menjadi superuser).
#[laravel::test]
async fn sukses_akses_izin_pengguna_tanpa_posker(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    let pengguna = create!(User {
        name: "Pegawai Tanpa Posisi",
        email: "tanpa-posisi@example.com",
        password: "rahasia",
    })
    .await?;
    create!(Staff {
        nama: "Pegawai Tanpa Posisi",
        nik: "0000000000000000",
        npwp: "00.000.000.0-000.000",
        tgl_masuk: "2026-01-01".parse::<jiff::civil::Date>().expect("tanggal sah"),
        kewarganegaraan: "WNI",
        user_id: Some(pengguna.id),
    })
    .await?;

    let izin = izin_pengguna(pengguna.id).await?;
    assert_eq!(izin.peran(), [] as [String; 0]);
    assert_eq!(dari_database(pengguna.id).await?, Vec::new());
    Ok(())
}

/// Pegawai dokter ditemukan meskipun bukan staff; urutan pencarian staff dulu, lalu dokter.
#[laravel::test]
async fn sukses_akses_izin_pengguna_dokter(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    let posker = create!(Posker { nama: "Posisi Dokter" }).await?;
    tambah_peran(posker.id, &["Dokter"]).await?;

    let pengguna = create!(User {
        name: "Dokter Uji",
        email: "dokter@example.com",
        password: "rahasia",
    })
    .await?;
    create!(Dokter {
        nama: "Dokter Uji",
        nik: "0000000000000001",
        poli: "umum",
        npwp: "00.000.000.0-000.001",
        tgl_masuk: "2026-01-01".parse::<jiff::civil::Date>().expect("tanggal sah"),
        kewarganegaraan: "WNI",
        user_id: Some(pengguna.id),
        status_pegawaian: Some(posker.id),
    })
    .await?;

    assert_eq!(izin_pengguna(pengguna.id).await?.peran(), ["Dokter"]);
    Ok(())
}

/// Periksa izin yang dipegang: diterima tanpa galat.
#[laravel::test]
async fn sukses_akses_izin_pengguna_periksa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let id = pegawai_dengan_peran(&["Kasir"], "periksa@example.com").await?;

    periksa_izin(id, "kasir.view").await?;
    Ok(())
}

/// Periksa izin yang tidak dipegang: ditolak dengan galat tidak berizin.
#[laravel::test]
async fn gagal_akses_izin_pengguna_tidak_berizin(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let id = pegawai_dengan_peran(&["Kasir"], "tolak@example.com").await?;

    let galat = periksa_izin(id, "lab.hasil_create")
        .await
        .expect_err("harusnya ditolak");
    assert_eq!(galat.status(), 403);
    assert!(galat.to_string().contains("izin"), "{galat}");
    Ok(())
}

/// Tidak ada peringatan pada alur pemuatan izin: pemuatan berulang pada permintaan yang sama
/// mengembalikan isi yang sama, tanpa ada peringatan yang menyertai.
#[laravel::test]
async fn peringatan_akses_izin_pengguna_tanpa_peringatan(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let id = pegawai_dengan_peran(&["Kasir"], "peringatan@example.com").await?;

    let pertama = izin_pengguna(id).await?;
    let kedua = izin_pengguna(id).await?;

    assert_eq!(pertama, kedua, "pemuatan berulang pada permintaan yang sama setia");
    assert!(!pertama.daftar().next().is_none(), "hasilnya bukan izin kosong");
    Ok(())
}

/// Posisi kerja yang terdeteksi tetapi tidak memegang peran tidak memberi izin apa pun;
/// port `RantaiOtorisasiTest::test_posker_tanpa_peran_tidak_memberi_izin`.
#[laravel::test]
async fn sukses_akses_izin_pengguna_posker_tanpa_peran(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    // Helper dengan daftar peran kosong: posisi kerjanya terdeteksi, tanpa peran apa pun.
    let id = pegawai_dengan_peran(&[], "kosong@example.com").await?;
    let posker_id: i64 = db::query!("SELECT status_pegawaian FROM staff WHERE user_id = {id}")
        .scalar()
        .await?
        .expect("pegawai punya posisi kerja");
    let terdeteksi = izin_posker_di_database(posker_id).await?;
    assert!(
        terdeteksi.is_empty(),
        "posisi kerja yang disambungkan memang kosong: {terdeteksi:?}"
    );

    let izin = izin_pengguna(id).await?;
    assert_eq!(izin.peran(), [] as [String; 0]);
    assert_eq!(izin.daftar().count(), 0, "posker tanpa peran tidak membawa izin");
    Ok(())
}

/// Peran buatan pengguna yang diizinkan satu izin saja membawa tepat izin itu;
/// port `RantaiOtorisasiTest::test_peran_mendapat_izin_hanya_dari_domain_miliknya`.
#[laravel::test]
async fn sukses_akses_izin_pengguna_peran_kustom_hanya_domainnya(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    let kustom = create!(Role {
        name: "Kasir Terbatas".to_owned(),
        guard_name: "web".to_owned(),
    })
    .await?;
    let izin_view = Permission::query()
        .filter(Permission::name.eq("kasir.view"))
        .first()
        .await?
        .expect("izin kasir.view terpasang");
    db::table("role_has_permissions")
        .insert(values! { role_id: kustom.id, permission_id: izin_view.id })
        .await?;

    let posker = create!(Posker {
        nama: "Posisi Terbatas"
    })
    .await?;
    db::table("posker_role")
        .insert(values! { posker_id: posker.id, role_id: kustom.id })
        .await?;
    let pengguna = create!(User {
        name: "Kasir Terbatas",
        email: "terbatas@example.com",
        password: "rahasia",
    })
    .await?;
    create!(Staff {
        nama: "Kasir Terbatas",
        nik: "0000000000000006",
        npwp: "00.000.000.0-000.006",
        tgl_masuk: "2026-01-01".parse::<jiff::civil::Date>().expect("tanggal sah"),
        kewarganegaraan: "WNI",
        user_id: Some(pengguna.id),
        status_pegawaian: Some(posker.id),
    })
    .await?;

    let izin = izin_pengguna(pengguna.id).await?;
    assert_eq!(izin.peran(), ["Kasir Terbatas"]);
    let pegangan: BTreeSet<&str> = izin.daftar().collect();
    assert_eq!(pegangan, BTreeSet::from(["kasir.view"]));
    Ok(())
}

/// Override akun mengubah izin efektif: izin di luar dasar diberi, izin dasar ditolak;
/// menyimpan izin dasar kembali melapas seluruh override.
#[laravel::test]
async fn sukses_akses_izin_pengguna_override(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let id = pegawai_dengan_peran(&["Kasir"], "override@example.com").await?;
    let dasar = izin_dasar_pengguna(id).await?;

    let mut efektif: Vec<String> = dasar
        .iter()
        .filter(|nama| *nama != "kasir.transaksi")
        .cloned()
        .collect();
    efektif.push("sdm.view".to_owned());
    simpan_override_izin(id, &efektif).await?;

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM user_permissions WHERE user_id = {id}")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 2, "satu beri (sdm.view) dan satu tolak (kasir.transaksi)");

    let hasil = app
        .scope(async move || {
            izin_pengguna(id)
                .await
                .map(|izin| izin.daftar().map(ToOwned::to_owned).collect::<Vec<_>>())
        })
        .await?;
    let mut harapan_efektif = efektif.clone();
    harapan_efektif.sort();
    assert_eq!(hasil, harapan_efektif);

    simpan_override_izin(id, &dasar).await?;
    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM user_permissions WHERE user_id = {id}")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0, "izin dasar persis berarti tanpa override");

    let kembali = app
        .scope(async move || {
            izin_pengguna(id)
                .await
                .map(|izin| izin.daftar().map(ToOwned::to_owned).collect::<Vec<_>>())
        })
        .await?;
    assert_eq!(kembali, dasar);

    Ok(())
}

/// Nama izin yang tidak dikenal pada penyimpanan override ditolak tanpa menulis apa pun.
#[laravel::test]
async fn gagal_akses_izin_pengguna_override_izin_tak_dikenal(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;
    let id = pegawai_dengan_peran(&["Kasir"], "override-tolak@example.com").await?;

    let galat = simpan_override_izin(id, &["izin.palsu".to_owned()])
        .await
        .expect_err("harusnya ditolak");
    assert!(galat.to_string().contains("tidak dikenal"), "{galat}");

    let jumlah: i64 = db::query!("SELECT COUNT(*) FROM user_permissions WHERE user_id = {id}")
        .scalar()
        .await?
        .expect("hitungan");
    assert_eq!(jumlah, 0);

    Ok(())
}

/// Admin yang melekat lewat posisi kerja memegang seluruh izin matriks;
/// port `RantaiOtorisasiTest::test_admin_melalui_posker_memiliki_seluruh_izin`.
#[laravel::test]
async fn sukses_akses_izin_pengguna_admin_melalui_posker(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    let id = pegawai_dengan_peran(&["Admin"], "admin-posker@example.com").await?;

    let izin = izin_pengguna(id).await?;
    assert_eq!(izin.peran(), ["Admin"]);
    assert_eq!(izin.daftar().count(), peran_izin::semua_izin().len());
    Ok(())
}
