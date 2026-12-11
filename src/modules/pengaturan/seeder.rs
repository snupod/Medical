//! Seeder modul pengaturan: data awal yang harus ada sebelum aplikasi dipakai.

use std::collections::HashMap;

use laravel::db::{self, seeder, values};
use laravel::model::{create, row};

use crate::config::fasilitas::Fasilitas;

use super::{Modul, ModulKlinik, SettingFasilitas};

/// Muat daftar modul, lalu fasilitas aktif menurut `KODE_FASILITAS` beserta modul bawaannya.
/// Aman dijalankan ulang: daftar modul disegarkan, data fasilitas yang sudah ada diperbarui, dan
/// modul bawaan yang sempat dimatikan diaktifkan kembali.
#[seeder]
pub async fn fasilitas() -> laravel::Result<()> {
    let jenis = laravel::config().section::<Fasilitas>().jenis;

    Modul::upsert(
        ModulKlinik::SEMUA.iter().enumerate().map(|(urutan, modul)| {
            row!(Modul {
                kode: *modul,
                nama: modul.label(),
                wajib: ModulKlinik::DEFAULT_AKTIF.contains(modul),
                urutan: urutan as u8,
            })
        }),
        [Modul::kode],
        (Modul::nama, Modul::wajib, Modul::urutan),
    )
    .await?;

    let fasilitas = SettingFasilitas::update_or_create(
        SettingFasilitas::kode.eq(jenis.kode()),
        create!(SettingFasilitas {
            nama: jenis.label(),
            jenis,
            aktif: laravel::now(),
            ..
        }),
    )
    .await?;

    pasang_modul(&fasilitas, ModulKlinik::aktif_untuk(jenis)).await
}

/// Aktifkan modul bawaan pada fasilitas dalam satu pernyataan. Pemasangan lain tidak dilepas.
async fn pasang_modul(
    fasilitas: &SettingFasilitas,
    modul_aktif: impl Iterator<Item = ModulKlinik>,
) -> laravel::Result<()> {
    let id_modul: HashMap<&str, i64> = Modul::all()
        .await?
        .into_iter()
        .map(|modul| (modul.kode.kode(), modul.id))
        .collect();

    let sekarang = laravel::now().timestamp();
    let pemasangan: Vec<_> = modul_aktif
        .filter_map(|modul| {
            let modul_id = *id_modul.get(modul.kode())?;
            Some(values! {
                setting_fasilitas_id: fasilitas.id,
                modul_id: modul_id,
                aktif: true,
                created_at: sekarang,
                updated_at: sekarang,
            })
        })
        .collect();

    db::table("setting_fasilitas_modul")
        .upsert(pemasangan, ["setting_fasilitas_id", "modul_id"], ["aktif"])
        .await?;

    Ok(())
}
