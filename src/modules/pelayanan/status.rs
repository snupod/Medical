//! Mesin status kunjungan (perilaku `PelayananStatusService` aplikasi lama). Satu baris
//! `pelayanan_statuses` per kunjungan; dibuat bila belum ada. Efek samping lama tetap
//! dipertahankan: dokter dan bidan yang mulai memeriksa memaksa perawat final (3).

use laravel::db::values;
use laravel::model::create;

use super::domain;
use super::models::StatusKunjungan;

/// Baris status kunjungan `nomor_register`, dibuat bila belum ada.
pub async fn ambil(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    StatusKunjungan::first_or_create(
        StatusKunjungan::nomor_register.eq(nomor_register),
        create!(StatusKunjungan {
            nomor_register: nomor_register.to_owned(),
            ..
        }),
    )
    .await
}

/// Baris status `nomor_register` yang tidak ada menjawab galat tidak ada.
async fn status(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    StatusKunjungan::query()
        .filter(StatusKunjungan::nomor_register.eq(nomor_register))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

/// Pasien hadir di daftar (2).
pub async fn tandai_daftar_hadir(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_daftar = domain::STATUS_DAFTAR_HADIR;
    status
        .update_values(laravel::db::values! { status_daftar: domain::STATUS_DAFTAR_HADIR })
        .await?;
    Ok(status)
}

/// Selesai pendaftaran (3); dipanggil pendaftaran saat pasien masuk tata pelayanan.
pub async fn tandai_daftar_selesai(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_daftar = domain::STATUS_DAFTAR_SELESAI;
    status
        .update_values(values! { status_daftar: domain::STATUS_DAFTAR_SELESAI })
        .await?;
    Ok(status)
}

/// Perawat sedang memeriksa (1).
pub async fn tandai_perawat_berjalan(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_perawat = domain::STATUS_PERAWAT_BERJALAN;
    status
        .update_values(values! { status_perawat: domain::STATUS_PERAWAT_BERJALAN })
        .await?;
    Ok(status)
}

/// Perawat selesai memeriksa (2); dokter belum memeriksa.
pub async fn tandai_perawat_selesai(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_perawat = domain::STATUS_PERAWAT_SELESAI;
    status
        .update_values(values! { status_perawat: domain::STATUS_PERAWAT_SELESAI })
        .await?;
    Ok(status)
}

/// Pemeriksaan perawat terkunci final (3); dipanggil setelah dokter memeriksa.
pub async fn tandai_perawat_final(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_perawat = domain::STATUS_PERAWAT_FINAL;
    status
        .update_values(values! { status_perawat: domain::STATUS_PERAWAT_FINAL })
        .await?;
    Ok(status)
}

/// Pasien tidak hadir untuk pemeriksaan perawat (kembali ke 0).
pub async fn tandai_perawat_tidak_hadir(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_perawat = domain::STATUS_PERAWAT_BELUM;
    status
        .update_values(values! { status_perawat: domain::STATUS_PERAWAT_BELUM })
        .await?;
    Ok(status)
}

/// Dokter hadir memeriksa: status dokter 1, waktu panggil terisi, dan perawat dipaksa final (3).
pub async fn set_dokter_hadir(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_dokter = domain::STATUS_MEDIK_BERJALAN;
    status.waktu_panggil_dokter = Some(laravel::now().timestamp());
    status.status_perawat = domain::STATUS_PERAWAT_FINAL;
    status
        .update_values(values! {
            status_dokter: domain::STATUS_MEDIK_BERJALAN,
            waktu_panggil_dokter: Some(laravel::now().timestamp()),
            status_perawat: domain::STATUS_PERAWAT_FINAL
        })
        .await?;
    Ok(status)
}

/// Sebutan lain dari [`set_dokter_hadir`] yang dipakai jalur dokter berjalan.
pub async fn tandai_dokter_berjalan(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    set_dokter_hadir(nomor_register).await
}

/// Dokter selesai memeriksa (2).
pub async fn tandai_dokter_selesai(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_dokter = domain::STATUS_MEDIK_SELESAI;
    status
        .update_values(values! { status_dokter: domain::STATUS_MEDIK_SELESAI })
        .await?;
    Ok(status)
}

/// Pelayanan dokter selesai penuh (4).
pub async fn tandai_dokter_selesai_penuh(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_dokter = domain::STATUS_MEDIK_PENUH;
    status
        .update_values(values! { status_dokter: domain::STATUS_MEDIK_PENUH })
        .await?;
    Ok(status)
}

/// Atur status dokter manual (3 setengah selesai, 4 selesai).
pub async fn set_status_dokter(nomor_register: &str, status: i32) -> laravel::Result<StatusKunjungan> {
    let mut baris = ambil(nomor_register).await?;
    baris.status_dokter = status;
    baris.update_values(values! { status_dokter: status }).await?;
    Ok(baris)
}

/// Catat waktu panggil dokter sekarang.
pub async fn set_waktu_panggil_dokter(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = status(nomor_register).await?;
    status.waktu_panggil_dokter = Some(laravel::now().timestamp());
    status
        .update_values(values! { waktu_panggil_dokter: Some(laravel::now().timestamp()) })
        .await?;
    Ok(status)
}

/// Bidan hadir memeriksa: status bidan 1, waktu panggil terisi, dan perawat dipaksa final (3).
pub async fn set_bidan_hadir(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_bidan = domain::STATUS_MEDIK_BERJALAN;
    status.waktu_panggil_bidan = Some(laravel::now().timestamp());
    status.status_perawat = domain::STATUS_PERAWAT_FINAL;
    status
        .update_values(values! {
            status_bidan: domain::STATUS_MEDIK_BERJALAN,
            waktu_panggil_bidan: Some(laravel::now().timestamp()),
            status_perawat: domain::STATUS_PERAWAT_FINAL
        })
        .await?;
    Ok(status)
}

/// Sebutan lain dari [`set_bidan_hadir`] yang dipakai jalur bidan berjalan.
pub async fn tandai_bidan_berjalan(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    set_bidan_hadir(nomor_register).await
}

/// Bidan selesai memeriksa (2).
pub async fn tandai_bidan_selesai(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_bidan = domain::STATUS_MEDIK_SELESAI;
    status
        .update_values(values! { status_bidan: domain::STATUS_MEDIK_SELESAI })
        .await?;
    Ok(status)
}

/// Pelayanan bidan selesai penuh (4).
pub async fn tandai_bidan_selesai_penuh(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_bidan = domain::STATUS_MEDIK_PENUH;
    status
        .update_values(values! { status_bidan: domain::STATUS_MEDIK_PENUH })
        .await?;
    Ok(status)
}

/// Atur status bidan manual (3 setengah selesai, 4 selesai).
pub async fn set_status_bidan(nomor_register: &str, status: i32) -> laravel::Result<StatusKunjungan> {
    let mut baris = ambil(nomor_register).await?;
    baris.status_bidan = status;
    baris.update_values(values! { status_bidan: status }).await?;
    Ok(baris)
}

/// Catat waktu panggil bidan sekarang.
pub async fn set_waktu_panggil_bidan(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = status(nomor_register).await?;
    status.waktu_panggil_bidan = Some(laravel::now().timestamp());
    status
        .update_values(values! { waktu_panggil_bidan: Some(laravel::now().timestamp()) })
        .await?;
    Ok(status)
}

/// Kembalikan seluruh tahap ke belum (0); dipakai saat kunjungan dibatalkan.
pub async fn setel_semua_nol(nomor_register: &str) -> laravel::Result<StatusKunjungan> {
    let mut status = ambil(nomor_register).await?;
    status.status_daftar = domain::STATUS_DAFTAR_BELUM;
    status.status_perawat = domain::STATUS_PERAWAT_BELUM;
    status.status_dokter = domain::STATUS_MEDIK_BELUM;
    status.status_bidan = domain::STATUS_MEDIK_BELUM;
    status.update_values(values! { status_daftar: domain::STATUS_DAFTAR_BELUM, status_perawat: domain::STATUS_PERAWAT_BELUM, status_dokter: domain::STATUS_MEDIK_BELUM, status_bidan: domain::STATUS_MEDIK_BELUM }).await?;
    Ok(status)
}
