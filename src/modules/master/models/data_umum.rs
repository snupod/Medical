//! Sebelas tabel data umum satu kolom `nama`; CRUD-nya satu pola ([`DataUmum`]).

use laravel::model::model;
use laravel::time::Timestamp;

use super::super::data_umum::{Baris, DataUmum};

/// Lengkapi CRUD [`DataUmum`] untuk model satu kolom `nama`.
macro_rules! data_umum_impl {
    ($model:ident) => {
        async fn daftar() -> laravel::Result<Vec<Baris>> {
            Ok($model::query()
                .order_by($model::nama)
                .get()
                .await?
                .into_iter()
                .map(|m| Baris {
                    id: m.id,
                    nama: m.nama,
                })
                .collect())
        }

        async fn terdapat(nama: &str) -> laravel::Result<bool> {
            // Collation database sudah tak membedakan huruf besar-kecil, sama seperti
            // `whereRaw('LOWER(nama) = ?')` aplikasi lama.
            Ok($model::query()
                .filter($model::nama.eq(nama))
                .first()
                .await?
                .is_some())
        }

        async fn simpan(nama: &str) -> laravel::Result<()> {
            laravel::model::create!($model {
                nama: nama.to_owned()
            })
            .await
            .map(|_| ())
        }

        async fn ubah(id: i64, nama: &str) -> laravel::Result<()> {
            let mut baris = $model::find(id).await?.ok_or_else(|| laravel::abort(404))?;
            baris
                .update_values(laravel::db::values! { nama: nama.to_owned() })
                .await?;
            Ok(())
        }

        async fn hapus(id: i64) -> laravel::Result<()> {
            $model::find(id)
                .await?
                .ok_or_else(|| laravel::abort(404))?
                .delete()
                .await?;
            Ok(())
        }
    };
}

/// Nama data umum: agama, kelamin, suku, bahasa, bangsa, bank, pekerjaan, pendidikan,
/// pernikahan, penjamin, dan loket. `HALAMAN` dan `PROP` mengikuti halaman frontend lama.
macro_rules! data_umum {
    ($model:ident, $label:expr, $label_en:expr, $halaman:expr, $prop:expr) => {
        #[model]
        pub struct $model {
            pub id: i64,
            pub nama: String,
            pub created_at: Option<Timestamp>,
            pub updated_at: Option<Timestamp>,
        }

        impl DataUmum for $model {
            const LABEL: &'static str = $label;
            const LABEL_EN: &'static str = $label_en;
            const HALAMAN: &'static str = $halaman;
            const PROP: &'static str = $prop;

            data_umum_impl!($model);
        }
    };
}

data_umum!(Agama, "Agama", "Religion", "module/master/umum/agama/index", "agamas");
data_umum!(
    Kelamin,
    "Kelamin",
    "Gender",
    "module/master/umum/kelamin/index",
    "kelamins"
);
data_umum!(Suku, "Suku", "Ethnicity", "module/master/umum/suku/index", "sukus");
data_umum!(
    Bahasa,
    "Bahasa",
    "Language",
    "module/master/umum/bahasa/index",
    "bahasas"
);
data_umum!(
    Bangsa,
    "Bangsa",
    "Nationality",
    "module/master/umum/bangsa/index",
    "bangsas"
);
data_umum!(Bank, "Bank", "Bank", "module/master/umum/bank/index", "banks");
data_umum!(
    Pekerjaan,
    "Pekerjaan",
    "Occupation",
    "module/master/umum/pekerjaan/index",
    "pekerjaans"
);
data_umum!(
    Pernikahan,
    "Pernikahan",
    "Marital Status",
    "module/master/umum/pernikahan/index",
    "pernikahans"
);
data_umum!(
    Penjamin,
    "Penjamin",
    "Guarantor",
    "module/master/umum/penjamin/index",
    "penjamins"
);

/// Golongan darah: keunikan pada kombinasi `nama` + `rhesus`.
#[model]
pub struct Goldar {
    pub id: i64,
    pub nama: String,
    pub rhesus: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Pendidikan: `singkatan` dan `level` opsional.
#[model]
pub struct Pendidikan {
    pub id: i64,
    pub nama: String,
    pub singkatan: Option<String>,
    pub level: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
