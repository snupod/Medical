//! Titik kait lintas modul. Sinyal antrean hadir/dilayani/selesai dikirim sebagai event
//! [`AntrianPelayananDiperbarui`] dan penerbitan rujukan sebagai event
//! [`RujukanPelayananDikirim`]; keduanya didengarkan modul `bridging` (Antrean dan PCare
//! BPJS). Data pendaftaran diubah lewat model publik modul `pendaftaran`, bukan SQL langsung
//! ke tabelnya.

use crate::modules::pendaftaran::{Pendaftaran, PendaftaranStatus};

use super::events::{AntrianPelayananDiperbarui, RujukanPelayananDikirim};

/// Kirim kejadian antrian pelayanan (`hadir` | `dilayani` | `selesai_perawat` |
/// `selesai_dokter` | `selesai_bidan`) untuk modul lain; kegagalannya dilaporkan, bukan
/// menggagalkan alur klinik (perilaku lama: kirim tanpa menunggu balasan).
pub async fn umumkan_antrian(nomor_register: &str, kejadian: &str) {
    let event = AntrianPelayananDiperbarui {
        nomor_register: nomor_register.to_owned(),
        no_rawat: nomor_register.to_owned(),
        kejadian: kejadian.to_owned(),
    };
    if let Err(galat) = event.dispatch().await {
        laravel::report(galat);
    }
}

/// Umumkan rujukan baru (`no_rawat` dan fasilitas tujuannya) untuk modul lain; kegagalan
/// dispatch dilaporkan, tidak menggagalkan penyimpanan rujukan (polanya sama dengan
/// [`umumkan_antrian`]).
pub async fn kirim_rujukan_pcare(no_rawat: &str, tujuan: &str) {
    let event = RujukanPelayananDikirim {
        nomor_register: no_rawat.to_owned(),
        tujuan: tujuan.to_owned(),
    };
    if let Err(galat) = event.dispatch().await {
        laravel::report(galat);
    }
}

/// Tulis status pendaftaran menjadi selesai saat bidan menyelesaikan kunjungan (lama
/// `Pendaftaran_status` 4, atau 3 bila barisnya baru dibuat).
pub async fn tulis_status_pendaftaran_selesai(nomor_register: &str) {
    let Some(baris) = Pendaftaran::query()
        .filter(Pendaftaran::nomor_register.eq(nomor_register))
        .first()
        .await
        .ok()
        .flatten()
    else {
        return;
    };

    match PendaftaranStatus::query()
        .filter(PendaftaranStatus::register_id.eq(baris.id))
        .first()
        .await
    {
        Ok(Some(mut status)) => {
            if let Err(galat) = status
                .update_values(laravel::db::values! { status_pendaftaran: "4".to_owned() })
                .await
            {
                laravel::report(galat);
            }
        }
        Ok(None) => {
            if let Err(galat) = create_status_pendaftaran(&baris, nomor_register, "3").await {
                laravel::report(galat);
            }
        }
        Err(galat) => laravel::report(galat),
    }
}

/// Buat baris status pendaftaran baru dengan status yang diminta.
async fn create_status_pendaftaran(baris: &Pendaftaran, nomor_register: &str, status: &str) -> laravel::Result<()> {
    use laravel::model::create;

    create!(PendaftaranStatus {
        nomor_rm: baris.nomor_rm.clone(),
        pasien_id: baris.pasien_id,
        nomor_register: nomor_register.to_owned(),
        register_id: Some(baris.id),
        tanggal_kujungan: baris.tanggal_kujungan.clone(),
        status_panggil: "0".to_owned(),
        status_pendaftaran: status.to_owned(),
    })
    .await
    .map(|_| ())
}

/// Hapus data kunjungan pada modul `pendaftaran` saat kunjungan dibatalkan dari pelayanan,
/// perilaku `pendaftaranbatal` lama yang menghapus baris pendaftarannya.
pub async fn hapus_kunjungan_pendaftaran(nomor_register: &str) {
    if let Err(galat) = Pendaftaran::query()
        .filter(Pendaftaran::nomor_register.eq(nomor_register))
        .delete()
        .await
    {
        laravel::report(galat);
    }
}
