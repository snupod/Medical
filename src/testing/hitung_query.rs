//! Menghitung pernyataan database pada utas ini, untuk membuktikan sebuah proses bebas N+1.
//!
//! Framework memancarkan satu span tracing (`laravel::db`) per pernyataan. Pencatat span dipasang
//! global sekali per proses, karena test tidak memasang logger framework. Hitungannya disimpan per
//! utas: test `#[laravel::test]` berjalan pada runtime satu utas, jadi hitungan test yang berjalan
//! paralel tidak bercampur dan tidak perlu kunci. Karena itu penghitungan hanya berlaku di dalam
//! `#[laravel::test]`, dan test yang memakainya harus menyatakan jumlah yang pasti, bukan hanya
//! "jumlahnya sama", supaya hitungan nol karena salah hitung tidak lolos diam-diam.

use std::cell::Cell;
use std::sync::OnceLock;

use tracing::field::{Field, Visit};
use tracing::span::{Id, Record};
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::layer::Context;
use tracing_subscriber::{Layer, layer::SubscriberExt};

/// Target span yang dipancarkan framework untuk setiap pernyataan database.
const TARGET_SPAN: &str = "laravel::db";

/// Medan tempat framework mencatat nama operasi (`SELECT`, `INSERT`, dan seterusnya).
const MEDAN_OPERASI: &str = "db.operation.name";

/// Perintah kendali transaksi. Bukan kueri data, jadi tidak dihitung.
const KENDALI_TRANSAKSI: [&str; 5] = ["BEGIN", "COMMIT", "ROLLBACK", "SAVEPOINT", "RELEASE"];

thread_local! {
    static HITUNGAN: Cell<usize> = const { Cell::new(0) };
}

/// Pemegang hitungan pernyataan sejak [`mulai`].
#[derive(Default)]
pub struct HitungQuery;

/// Memasang pencatat span sekali per proses, lalu memulai hitungan dari nol pada utas ini.
pub fn mulai() -> HitungQuery {
    static TERPASANG: OnceLock<bool> = OnceLock::new();

    let terpasang = *TERPASANG.get_or_init(|| {
        let hanya_span_db = Targets::new().with_target(TARGET_SPAN, LevelFilter::DEBUG);
        let pencatat = tracing_subscriber::registry().with(LapisanHitung.with_filter(hanya_span_db));

        tracing::subscriber::set_global_default(pencatat).is_ok()
    });
    assert!(
        terpasang,
        "pencatat span tidak terpasang karena subscriber tracing lain sudah dipasang lebih dulu"
    );

    HITUNGAN.set(0);
    HitungQuery
}

impl HitungQuery {
    /// Jumlah pernyataan database sejak [`mulai`], tanpa perintah kendali transaksi.
    pub fn total(&self) -> usize {
        HITUNGAN.get()
    }
}

/// Menaikkan hitungan utas ini setiap kali framework mencatat nama operasi sebuah pernyataan.
struct LapisanHitung;

impl<S: tracing::Subscriber> Layer<S> for LapisanHitung {
    fn on_record(&self, _id: &Id, nilai: &Record<'_>, _ctx: Context<'_, S>) {
        let mut operasi = Operasi::default();
        nilai.record(&mut operasi);

        if operasi.0.is_some_and(|op| !KENDALI_TRANSAKSI.contains(&op.as_str())) {
            HITUNGAN.set(HITUNGAN.get() + 1);
        }
    }
}

/// Nama operasi yang dicatat framework pada span sebuah pernyataan.
#[derive(Default)]
struct Operasi(Option<String>);

impl Visit for Operasi {
    fn record_str(&mut self, medan: &Field, nilai: &str) {
        if medan.name() == MEDAN_OPERASI {
            self.0 = Some(nilai.to_owned());
        }
    }

    // Framework mencatat nama operasi sebagai teks, jadi nilai lain tidak diperlukan.
    fn record_debug(&mut self, _medan: &Field, _nilai: &dyn std::fmt::Debug) {}
}
