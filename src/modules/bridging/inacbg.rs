//! Aksi INA-CBG: grouping per tagihan terkunci dan muat katalog tarif dari berkas CSV
//! (perilaku `LayananGroupingInaCbg` + perintah impor katalog aplikasi lama).

use laravel::model::create;
use laravel::pagination::Paginator;
use serde::Serialize;

use crate::kernel::galat::{Galat, JenisGalat};

use super::models::{InacbgGrouping, InacbgTarif};

/// Konversi nominal hitung (f64) ke desimal kolom.
fn desimal(angka: f64) -> laravel::numeric::Decimal {
    laravel::numeric::Decimal::try_from(angka).unwrap_or_default()
}

/// Baca nominal desimal kolom sebagai f64 untuk DTO.
fn angka(nilai: &laravel::numeric::Decimal) -> f64 {
    nilai.to_f64().unwrap_or(0.0)
}

/// Baris grouping pada prop halaman.
#[derive(Serialize)]
pub struct BarisGrouping {
    pub id: i64,
    pub pendaftaran_id: i64,
    pub nomor_tagihan: Option<String>,
    pub inacbg: String,
    pub regional: String,
    pub kelas_rawat: u8,
    pub jenis_pelayanan: u8,
    pub tarif_inacbg: f64,
    pub total_tagihan: f64,
    pub sisa_pasien: f64,
    pub status: String,
}

/// Masukan grouping, sama dengan validasi halaman lama.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanGrouping {
    #[validate(required, min_value(1))]
    pub pembayaran_tagihan_id: i64,
    #[validate(required, max_length(50))]
    pub inacbg: String,
    #[validate(required, min_value(1), max_value(3))]
    pub kelas_rawat: u8,
    #[validate(required, min_value(1), max_value(2))]
    pub jenis_pelayanan: u8,
    #[validate(max_length(10))]
    pub regional: Option<String>,
}

/// Halaman daftar grouping terbaru; nomor tagihan dimuat sekali per halaman.
pub async fn halaman() -> laravel::Result<Paginator<BarisGrouping>> {
    let daftar = InacbgGrouping::query()
        .order_by(InacbgGrouping::id.desc())
        .paginate(25)
        .await?;
    let id_tagihan: Vec<i64> = daftar.items().iter().filter_map(|g| g.pembayaran_tagihan_id).collect();
    let nomor_map: std::collections::BTreeMap<i64, String> = if id_tagihan.is_empty() {
        Default::default()
    } else {
        crate::modules::kasir::Tagihan::query()
            .filter(crate::modules::kasir::Tagihan::id.is_in(&id_tagihan))
            .get()
            .await?
            .into_iter()
            .map(|t| (t.id, t.nomor))
            .collect()
    };

    Ok(daftar.map(|g| BarisGrouping {
        id: g.id,
        pendaftaran_id: g.pendaftaran_id,
        nomor_tagihan: g.pembayaran_tagihan_id.and_then(|id| nomor_map.get(&id).cloned()),
        inacbg: g.inacbg.clone(),
        regional: g.regional.clone(),
        kelas_rawat: g.kelas_rawat,
        jenis_pelayanan: g.jenis_pelayanan,
        tarif_inacbg: angka(&g.tarif_inacbg),
        total_tagihan: angka(&g.total_tagihan),
        sisa_pasien: angka(&g.sisa_pasien),
        status: g.status.clone(),
    }))
}

/// Kelompokkan tagihan terkunci ke kode CBG: tarif katalog dicari menurut kode + regional +
/// kelas + jenis; selisihnya menjadi tanggungan pasien. Kunjungan diambil dari penghubung
/// tagihan-kunjungan milik modul kasir lewat API publiknya.
pub async fn kelompokkan(oleh: Option<i64>, input: MasukanGrouping) -> Result<InacbgGrouping, Galat> {
    let tagihan = crate::modules::kasir::Tagihan::query()
        .filter(crate::modules::kasir::Tagihan::id.eq(input.pembayaran_tagihan_id))
        .first()
        .await
        .map_err(galat_sistem)?
        .ok_or_else(|| galat_aturan("Tagihan tidak ditemukan."))?;
    if !tagihan.terkunci {
        return Err(galat_aturan("Tagihan harus terkunci sebelum grouping."));
    }
    let pendaftaran_id = crate::modules::kasir::TagihanPendaftaran::query()
        .filter(crate::modules::kasir::TagihanPendaftaran::pembayaran_tagihan_id.eq(tagihan.id))
        .first()
        .await
        .map_err(galat_sistem)?
        .ok_or_else(|| galat_aturan("Tagihan belum menaungi kunjungan apa pun."))?
        .pendaftaran_id;

    let regional = input.regional.clone().unwrap_or_default();
    let tarif = InacbgTarif::query()
        .filter(InacbgTarif::inacbg.eq(&input.inacbg))
        .filter(InacbgTarif::regional.eq(&regional))
        .filter(InacbgTarif::kelas_rawat.eq(input.kelas_rawat))
        .filter(InacbgTarif::jenis_pelayanan.eq(input.jenis_pelayanan))
        .first()
        .await
        .map_err(galat_sistem)?;
    let Some(tarif) = tarif else {
        return Err(galat_aturan("Tarif INA-CBG untuk kombinasi ini tidak ada di katalog."));
    };

    let sisa = (tagihan.total.to_f64().unwrap_or(0.0) - angka(&tarif.tarif)).max(0.0);
    let grouping = create!(InacbgGrouping {
        pendaftaran_id,
        pembayaran_tagihan_id: Some(tagihan.id),
        inacbg: input.inacbg.clone(),
        regional,
        kelas_rawat: input.kelas_rawat,
        jenis_pelayanan: input.jenis_pelayanan,
        tarif_inacbg: tarif.tarif.clone(),
        total_tagihan: tagihan.total.clone(),
        sisa_pasien: desimal(sisa),
        komponen: serde_json::json!({ "tarif_original": tarif.tarif_original }),
        status: "selesai".to_owned(),
        grouping_oleh: oleh,
    })
    .await
    .map_err(galat_sistem)?;

    Ok(grouping)
}

/// Impor katalog tarif dari isi CSV: `inacbg,regional,kelas,jenis,tarif_original,tarif`.
/// Baris yang salah kolom dilaporkan pada jumlahnya, seperti katalog resmi yang dimuat apa
/// adanya.
pub async fn muat_katalog(berkas: &str, beri_sisa: bool) -> Result<(usize, usize), Galat> {
    let mut benar = 0;
    let mut salah = 0;
    let mut baris_terakhir: Vec<String> = Vec::new();

    for (nomor, baris) in berkas.lines().enumerate() {
        let bagian: Vec<&str> = baris.split(',').map(str::trim).collect();
        if nomor == 0 || bagian.len() < 6 {
            salah += 1;
            continue;
        }
        let baca = |i: usize| bagian.get(i).unwrap_or(&"").to_string();
        let hasil = create!(InacbgTarif {
            inacbg: baca(0),
            regional: baca(1),
            kode_tarif: Some(baca(2)).filter(|k| !k.is_empty()),
            kelas_rawat: baca(3).parse::<u8>().ok(),
            jenis_pelayanan: baca(4).parse::<u8>().ok(),
            tarif_original: baca(5).parse::<f64>().ok().map(desimal),
            tarif: desimal(baca(6).parse::<f64>().unwrap_or(0.0)),
        })
        .await;
        match hasil {
            Ok(_) => benar += 1,
            Err(galat) => {
                salah += 1;
                baris_terakhir = vec![format!("baris {}: {galat}", nomor + 1)];
            }
        }
    }

    let _ = beri_sisa;

    if salah > 0 && !baris_terakhir.is_empty() {
        return Err(galat_aturan(&format!(
            "Impor katalog gagal sebagian: {} baris gagal, contoh {}.",
            salah,
            baris_terakhir.join("; ")
        )));
    }

    Ok((benar, salah))
}

fn galat_aturan(pesan: &str) -> Galat {
    Galat::baru(JenisGalat::AturanBisnis, pesan.to_owned())
}

fn galat_sistem(galat: laravel::Error) -> Galat {
    Galat::baru(JenisGalat::Sistem, galat.to_string())
}
