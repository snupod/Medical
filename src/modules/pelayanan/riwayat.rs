//! Pencatatan riwayat pasien untuk linimasa CPPT: modul `pasien` memilik tabelnya, modul ini
//! menulis lewat API publiknya ([`pasien::catat_riwayat`]).

use serde_json::{Value, json};

use crate::kernel::pelaku::Pelaku;
use crate::modules::pasien;

/// Catat satu peristiwa pelayanan (`tipe` mis. `so_perawat_tambah`) beserta isi datanya.
/// Nama dokter, perawat, dan klinik diisi langsung pada dokumen supaya linimasa CPPT tidak
/// perlu melengkapi dari data lain.
pub async fn catat(
    pelaku: &Pelaku,
    tipe: &str,
    no_rm: &str,
    nama: &str,
    no_rawat: &str,
    data: Value,
    pelengkap: &[(&str, Option<String>)],
) -> laravel::Result<()> {
    let mut dokumen = json!({
        "type": tipe,
        "no_rawat": no_rawat,
        "timestamp": laravel::now().to_string(),
        "data": data,
    });
    let objek = dokumen.as_object_mut().expect("dokumen riwayat objek");
    for (kunci, nilai) in pelengkap {
        if let Some(isi) = nilai {
            objek.insert((*kunci).to_owned(), json!(isi));
            if let Some(isi_data) = objek.get_mut("data").and_then(Value::as_object_mut) {
                isi_data.insert((*kunci).to_owned(), json!(isi));
            }
        }
    }

    pasien::catat_riwayat(Some(pelaku), no_rm, nama, &dokumen)
        .await
        .map(|_| ())
}
