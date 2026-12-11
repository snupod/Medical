//! Test adaptor kunci atomik: bagian kritis dengan nama yang sama tidak pernah berjalan bersamaan,
//! nilainya kembali utuh, dan kuncinya lepas meski bagiannya gagal.

use std::time::Duration;

use app::kernel::galat::{Galat, JenisGalat};
use app::kernel::kontrak::{KunciAtomik, dengan_kunci};
use laravel::testing::prelude::*;

fn aplikasi_uji() -> Application {
    app::testing::configure().create()
}

const LAMA: Duration = Duration::from_secs(10);
const SEKEJAP: Duration = Duration::from_millis(50);

/// Bagian kritis mengembalikan nilainya, dan kunci yang sama bebas dipakai lagi setelah selesai.
#[laravel::test(app = aplikasi_uji)]
async fn sukses_adaptor_kunci_dilepas_setelah_selesai(_app: Application) -> laravel::Result<()> {
    let kunci = laravel::resolve::<dyn KunciAtomik>().await?;

    let pertama = dengan_kunci(&*kunci, "uji", LAMA, SEKEJAP, async { Ok(42) }).await?;
    let kedua = dengan_kunci(&*kunci, "uji", LAMA, SEKEJAP, async { Ok("lagi".to_owned()) }).await?;

    assert_eq!(pertama, 42);
    assert_eq!(kedua, "lagi");

    Ok(())
}

/// Kunci yang sedang dipegang tidak bisa diambil proses lain: gagal `KunciSibuk`.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_adaptor_kunci_sedang_dipegang(_app: Application) -> laravel::Result<()> {
    let kunci = laravel::resolve::<dyn KunciAtomik>().await?;
    let pegangan = kunci.clone();

    let di_dalam = dengan_kunci(&*kunci, "uji", LAMA, SEKEJAP, async move {
        Ok(dengan_kunci(&*pegangan, "uji", LAMA, Duration::ZERO, async { Ok(()) }).await)
    })
    .await?;

    assert_eq!(di_dalam.err().map(|galat| galat.jenis), Some(JenisGalat::KunciSibuk));

    Ok(())
}

/// Bagian kritis yang gagal mengembalikan kegagalannya, dan kuncinya tetap lepas.
#[laravel::test(app = aplikasi_uji)]
async fn gagal_adaptor_kunci_lepas_saat_bagian_gagal(_app: Application) -> laravel::Result<()> {
    let kunci = laravel::resolve::<dyn KunciAtomik>().await?;

    let gagal = dengan_kunci(&*kunci, "uji", LAMA, SEKEJAP, async {
        Err::<(), _>(Galat::baru(JenisGalat::Sistem, "bagian gagal"))
    })
    .await;
    assert_eq!(gagal.err().map(|galat| galat.pesan), Some("bagian gagal".to_owned()));

    assert_eq!(
        dengan_kunci(&*kunci, "uji", LAMA, SEKEJAP, async { Ok("lepas".to_owned()) }).await?,
        "lepas"
    );

    Ok(())
}
