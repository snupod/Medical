//! Aturan data induk yang murni.

/// Seragamkan nama data umum seperti aplikasi lama (`ucfirst(strtolower(..))`): huruf
/// kapital hanya pada huruf pertama, sisanya kecil.
pub fn seragamkan(teks: &str) -> String {
    let kecil = teks.to_lowercase();
    let mut huruf = kecil.chars();
    match huruf.next() {
        Some(pertama) => pertama.to_uppercase().collect::<String>() + huruf.as_str(),
        None => kecil,
    }
}
