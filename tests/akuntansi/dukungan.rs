//! Pembantu test modul `akuntansi`: pengguna berizin dan bagan akun contoh.

use app::modules::akses::{Posker, Role, User};
use app::modules::akuntansi::Coa;
use laravel::db::{self, values};
use laravel::model::create;

/// Akun berizin `laporan.pendapatan` lewat peran Admin beserta posker dan staffnya.
pub async fn siapkan(email: &str) -> laravel::Result<User> {
    app::modules::pengaturan::fasilitas().await?;
    app::modules::akses::peran().await?;

    let peran_admin = Role::query()
        .filter(Role::name.eq("Admin"))
        .first()
        .await?
        .expect("peran Admin terpasang");
    let posker = create!(Posker {
        nama: format!("Posisi {email}")
    })
    .await?;
    db::table("posker_role")
        .insert(values! { posker_id: posker.id, role_id: peran_admin.id })
        .await?;

    let pengguna = create!(User {
        name: "Pegawai Akuntansi".to_owned(),
        email: email.to_owned(),
        password: "rahasia".to_owned(),
    })
    .await?;
    create!(app::modules::sdm_payroll::Staff {
        nama: "Pegawai Akuntansi".to_owned(),
        nik: format!("{:016}", pengguna.id),
        npwp: "00.000.000.0-000.001".to_owned(),
        tgl_masuk: "2026-01-01".parse::<jiff::civil::Date>().expect("tanggal sah"),
        kewarganegaraan: "WNI".to_owned(),
        user_id: Some(pengguna.id),
        status_pegawaian: Some(posker.id),
    })
    .await?;

    Ok(User::find(pengguna.id).await?.expect("pengguna"))
}

/// Akun tanpa posisi kerja: tidak memegang izin apa pun.
pub async fn tanpa_izin(email: &str) -> laravel::Result<User> {
    create!(User {
        name: "Tanpa Izin".to_owned(),
        email: email.to_owned(),
        password: "rahasia".to_owned(),
    })
    .await
}

/// Bagan akun contoh dengan kode unik.
pub async fn coa(kode: &str, nama: &str) -> laravel::Result<Coa> {
    create!(Coa {
        kode: kode.to_owned(),
        nama: nama.to_owned(),
        jenis: "aset".to_owned(),
    })
    .await
}

/// Isi form jurnal seimbang: debit pada satu COA dan kredit setara pada COA lain, seperti yang
/// dikirim halaman lama (larik `details` berindeks).
pub fn form_jurnal(nomor: &str, coa_debit: i64, coa_kredit: i64) -> serde_json::Value {
    serde_json::json!({
        "nomor": nomor,
        "tanggal": "2026-12-01",
        "keterangan": "Penyetoran modal",
        "details[0][coa_id]": coa_debit,
        "details[0][debit]": "100.00",
        "details[1][coa_id]": coa_kredit,
        "details[1][kredit]": "100.00",
    })
}
