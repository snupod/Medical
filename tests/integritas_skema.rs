//! Integritas skema inti (revisi R-11): hubungan antartabel ditegakkan oleh database, bukan hanya
//! oleh kode aplikasi seperti pada aplikasi lama.

use app::modules::akses::{Permission, Posker, peran};
use app::modules::pengaturan::fasilitas;
use laravel::db::{self, col, values};
use laravel::model::create;
use laravel::testing::prelude::*;

/// Izin yang dihapus melepas hubungannya dengan semua peran, tanpa menyisakan baris yatim.
#[laravel::test]
async fn izin_terhapus_melepas_hubungan_peran(_app: Application) -> laravel::Result<()> {
    fasilitas().await?;
    peran().await?;

    let izin = Permission::all().await?.remove(0);
    db::table("permissions").filter(col("id").eq(izin.id)).delete().await?;

    assert_eq!(
        db::table("role_has_permissions")
            .filter(col("permission_id").eq(izin.id))
            .count()
            .await?,
        0
    );
    Ok(())
}

/// Posisi kerja yang masih dipakai pegawai tidak bisa dihapus; setelah pegawainya tidak lagi
/// merujuk ke sana, posisi kerja bisa dihapus.
#[laravel::test]
async fn posker_yang_dipakai_pegawai_tidak_terhapus(_app: Application) -> laravel::Result<()> {
    let posker = create!(Posker {
        nama: "Perawat Pelaksana"
    })
    .await?;

    db::table("staff")
        .insert(values! {
            nama: "Pegawai Uji",
            nik: "0000000000000000",
            npwp: "00.000.000.0-000.000",
            tgl_masuk: "2026-01-01",
            kewarganegaraan: "WNI",
            status_pegawaian: posker.id,
        })
        .await?;

    assert!(
        db::table("poskers")
            .filter(col("id").eq(posker.id))
            .delete()
            .await
            .is_err()
    );

    db::table("staff").delete().await?;
    assert_eq!(db::table("poskers").filter(col("id").eq(posker.id)).delete().await?, 1);
    Ok(())
}
