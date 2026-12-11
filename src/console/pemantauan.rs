//! Command `pemantauan:kesehatan`: membungkus aksi [`super::kesehatan::periksa`] dan mencetak
//! ringkasannya sebagai teks.

use laravel::console::{Console, command};

use super::kesehatan;

/// Periksa kesehatan aplikasi: database, cache, antrean job, dan jejak bridging yang gagal.
#[command("pemantauan:kesehatan")]
pub async fn pemantauan_kesehatan(
    /// Banyaknya jejak gagal yang ditampilkan (terbaru dahulu).
    #[arg(long, default_value_t = kesehatan::BATIS_JEJAK)]
    batis: u64,
    console: &mut Console,
) -> laravel::Result<()> {
    console.step("Memeriksa kesehatan aplikasi...");
    let mut laporan = kesehatan::periksa().await?;
    laporan.jejak_gagal.truncate(batis as usize);

    console.info(format!(
        "Database: {}",
        if laporan.database_ok { "sehat" } else { "tidak menjawab" }
    ));
    console.info(format!(
        "Cache: {}",
        if laporan.cache_ok {
            "sehat"
        } else {
            "tidak bisa tulis-baca"
        }
    ));

    match laporan.antrean_pending {
        Some(pending) => console.info(format!("Antrean: {pending} job menunggu.")),
        None if laporan.antrean_pesan.is_empty() => console.info("Antrean: tidak ada job menunggu."),
        None => console.warn(format!("Antrean: {}", laporan.antrean_pesan)),
    }

    if laporan.jejak_gagal.is_empty() {
        console.info("Jejak bridging: tidak ada kegagalan terakhir.");
    } else {
        console.warn(format!(
            "Jejak bridging: {} kegagalan terakhir:",
            laporan.jejak_gagal.len()
        ));
        let baris: Vec<[String; 4]> = laporan
            .jejak_gagal
            .iter()
            .map(|b| {
                [
                    b.sistem.clone(),
                    b.endpoint.clone().unwrap_or_else(|| "-".to_owned()),
                    b.kode_http.map(|k| k.to_string()).unwrap_or_else(|| "-".to_owned()),
                    b.waktu.clone().unwrap_or_else(|| "-".to_owned()),
                ]
            })
            .collect();
        console.table(["Sistem", "Endpoint", "HTTP", "Waktu"], baris);
    }

    console.info("Hasil per komponen tersimpan pada jejak kesehatan bridging (terbaru dahulu).");

    if laporan.sehat() {
        console.success("Pemeriksaan selesai — infrastruktur sehat.");
    } else {
        console.warn("Pemeriksaan selesai — ada bagian yang tidak sehat; periksa baris di atas.");
    }

    Ok(())
}
