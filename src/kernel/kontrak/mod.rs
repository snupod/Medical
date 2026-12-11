//! Kontrak lintas modul. Tiap kontrak adalah trait murni yang diimplementasikan modul pemilik
//! datanya dan didaftarkan ke container. Pemakai hanya mengenal kontraknya, bukan modul penyedianya,
//! sehingga arah dependensi tetap satu jalur.

pub mod kunci;
pub mod modul;
pub mod posker;

pub use kunci::{KunciAtomik, dengan_kunci};
pub use modul::PenyediaModul;
pub use posker::PenyediaPosker;
