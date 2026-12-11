use app::adaptor::waktu as jam;
use app::kernel::waktu;
use app::modules::akses::User;
use jiff::Timestamp;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

/// Pukul 17:30 UTC masih tanggal 6, tetapi sudah lewat tengah malam tanggal 7 di Jakarta.
/// Uji murni tanpa aplikasi: waktunya diberikan langsung.
#[test]
fn sukses_waktu_tanggal_dihitung_di_zona_aplikasi() -> Result<(), jiff::Error> {
    let utc = "2026-12-06T17:30:00Z".parse::<Timestamp>()?;

    let setempat = waktu::setempat(utc)?;

    assert_eq!(waktu::tanggal(utc)?.to_string(), "2026-12-07");
    assert_eq!((setempat.hour(), setempat.minute()), (0, 30));
    assert_eq!(setempat.offset().seconds(), 7 * 3600);

    Ok(())
}

/// Jam framework (termasuk yang dibekukan `travel_to`) adalah waktu "sekarang" yang diberikan ke
/// fungsi murni kernel.
#[laravel::test]
async fn sukses_waktu_jam_framework_dihormati(app: Application) -> Result<(), jiff::Error> {
    app.travel_to("2026-12-06T17:30:00Z".parse::<Timestamp>()?);

    assert_eq!(waktu::tanggal(jam::sekarang())?.to_string(), "2026-12-07");

    Ok(())
}

#[laravel::test]
async fn sukses_waktu_timestamp_disimpan_dan_diserialisasi_sebagai_utc(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-06T17:30:00Z".parse::<Timestamp>()?);

    let user = create!(User {
        name: "Uji Waktu",
        email: "uji@example.com",
        password: "rahasia",
    })
    .await?;

    let mentah: String = db::query!("SELECT CAST(created_at AS CHAR) FROM users WHERE id = {user.id}")
        .scalar()
        .await?
        .or_abort(404)?;

    assert_eq!(mentah, "2026-12-06 17:30:00");
    assert_eq!(serde_json::to_value(user.created_at)?, json!("2026-12-06T17:30:00Z"));

    Ok(())
}

/// Awal bulan dihitung di zona aplikasi: pukul 01:30 UTC tanggal 1 sudah lewat tengah malam
/// tanggal 2 di Jakarta, sehingga awal bulannya 30 November pukul 17:00 UTC.
#[test]
fn sukses_waktu_awal_bulan_dihitung_di_zona_aplikasi() -> Result<(), jiff::Error> {
    let awal = waktu::awal_bulan("2026-12-01T01:30:00Z".parse::<Timestamp>()?)?;
    assert_eq!(awal.to_string(), "2026-11-30T17:00:00Z");

    let awal = waktu::awal_bulan("2026-11-15T00:00:00Z".parse::<Timestamp>()?)?;
    assert_eq!(awal.to_string(), "2026-10-31T17:00:00Z");

    Ok(())
}
