//! Waktu aplikasi: zona waktu dan perhitungan tanggal.
//!
//! Modul ini Rust murni dan hanya bergantung pada crate `jiff`, yaitu sumber tipe waktu yang juga
//! dipakai framework. Waktu "sekarang" selalu diberikan oleh pemanggil, supaya logika tanggal bisa
//! diuji tanpa aplikasi dan tidak terikat API framework. Penyimpanan tetap dalam UTC.

use jiff::{Timestamp, ZonedDateTime, civil::Date};

/// Zona waktu untuk semua perhitungan tanggal.
pub const ZONA_WAKTU: &str = "Asia/Jakarta";

/// Waktu setempat di zona aplikasi pada suatu saat UTC.
pub fn setempat(utc: Timestamp) -> Result<ZonedDateTime, jiff::Error> {
    utc.in_tz(ZONA_WAKTU)
}

/// Tanggal kalender di zona aplikasi pada suatu saat UTC.
pub fn tanggal(utc: Timestamp) -> Result<Date, jiff::Error> {
    Ok(setempat(utc)?.date())
}

/// Tengah malam awal bulan kalender (di zona aplikasi) yang memuat `utc`, sebagai waktu UTC.
pub fn awal_bulan(utc: Timestamp) -> Result<Timestamp, jiff::Error> {
    Ok(setempat(utc)?.first_of_month()?.start_of_day()?.timestamp())
}
