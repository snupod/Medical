//! Aksi domain gudang teregistrasi (`GudangBarang_Controller` dan `Opname_Controller`
//! aplikasi lama): master barang, halaman mutasi ledger, pengeluaran BHP dengan FEFO,
//! dan stok opname dengan mesin keadaan batal, proses, final.

use laravel::db::{self, values};
use laravel::inertia::{self, Page};
use laravel::model::create;
use laravel::numeric::Decimal;
use serde_json::json;

use super::{
    domain::{Pelanggaran, StatusOpname, bagi_feefo, sisa_kebutuhan},
    models::{GudangBarang, GudangMutasiStok, GudangStok, GudangStokOpname},
};

/// Masukan master barang gudang.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanGudangBarang {
    #[validate(required, max_length(30))]
    pub kode: String,
    #[validate(required, max_length(191))]
    pub nama: String,
    #[validate(max_length(20))]
    pub kategori: Option<String>,
    #[validate(max_length(20))]
    pub satuan: Option<String>,
    pub formularium: Option<i64>,
    pub aktif: Option<bool>,
}

/// Masukan pengeluaran BHP: kebutuhan kode ke jumlah.
#[laravel::input]
#[validate(anyone)]
pub struct ItemBhp {
    #[validate(required, max_length(30))]
    pub kode: String,
    #[validate(min_value(1))]
    pub qty: f64,
}

/// Masukan pengeluaran BHP.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanBhp {
    #[validate(required, max_items(100))]
    pub items: Vec<ItemBhp>,
    pub pendaftaran_id: Option<i64>,
    #[validate(max_length(60))]
    pub ruang: Option<String>,
}

/// Masukan opname baru.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanOpname {
    pub ruang_id: Option<i64>,
    #[validate(required, max_length(60))]
    pub ruang: String,
    #[validate(max_length(500))]
    pub catatan: Option<String>,
}

/// Satu baris hasil hitung opname.
#[laravel::input]
#[validate(anyone)]
pub struct ItemHasilOpname {
    #[validate(required)]
    pub gudang_stok_id: i64,
    #[validate(required, min_value(0))]
    pub qty_hasil: f64,
}

/// Masukan final opname.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanFinalOpname {
    pub hasil: Vec<ItemHasilOpname>,
}

/// Masukan batal opname.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanBatalOpname {
    #[validate(required, min_length(5), max_length(500))]
    pub alasan: String,
}

/// Halaman daftar master barang gudang.
pub async fn halaman_barang(cari: Option<String>) -> laravel::Result<Page> {
    let mut daftar = GudangBarang::query();
    if let Some(teks) = cari.as_deref().filter(|teks| !teks.is_empty()) {
        daftar = daftar.filter(db::any([
            GudangBarang::nama.like(format!("%{teks}%")),
            GudangBarang::kode.like(format!("%{teks}%")),
        ]));
    }
    let daftar = daftar.order_by(GudangBarang::id.desc()).paginate(25).await?;

    Ok(inertia::render(
        "module/gudang/barang/index",
        json!({
            "daftar": serde_json::to_value(&daftar).expect("daftar terserialisasi"),
            "filters": { "cari": cari.unwrap_or_default() },
        }),
    ))
}

/// Baris mutasi ledger pada prop halaman; nominalnya angka seperti cast `float` lama.
#[derive(serde::Serialize)]
struct MutasiTampil {
    id: i64,
    gudang_stok_id: i64,
    gudang_barang_id: i64,
    tipe: String,
    qty: f64,
    qty_sebelum: f64,
    qty_sesudah: f64,
    referensi_tipe: Option<String>,
    referensi_id: Option<i64>,
    catatan: Option<String>,
    user_input: Option<i64>,
    dibalik_oleh: Option<i64>,
    created_at: Option<laravel::time::Timestamp>,
    updated_at: Option<laravel::time::Timestamp>,
}

/// Halaman mutasi ledger satu barang gudang.
pub async fn halaman_mutasi(id: i64) -> laravel::Result<Page> {
    let barang = GudangBarang::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    let mutasi = GudangMutasiStok::query()
        .filter(GudangMutasiStok::gudang_barang_id.eq(id))
        .order_by(GudangMutasiStok::id.desc())
        .paginate(25)
        .await?
        .map(|m| MutasiTampil {
            id: m.id,
            gudang_stok_id: m.gudang_stok_id,
            gudang_barang_id: m.gudang_barang_id,
            tipe: m.tipe,
            qty: angka(&m.qty),
            qty_sebelum: angka(&m.qty_sebelum),
            qty_sesudah: angka(&m.qty_sesudah),
            referensi_tipe: m.referensi_tipe,
            referensi_id: m.referensi_id,
            catatan: m.catatan,
            user_input: m.user_input,
            dibalik_oleh: m.dibalik_oleh,
            created_at: m.created_at,
            updated_at: m.updated_at,
        });

    Ok(inertia::render(
        "module/gudang/barang/mutasi",
        json!({
            "barang": serde_json::to_value(&barang).expect("barang terserialisasi"),
            "mutasi": serde_json::to_value(&mutasi).expect("mutasi terserialisasi"),
        }),
    ))
}

/// Halaman daftar opname beserta pilihan ruangannya (master ruangan modul rawat_inap
/// dibaca lewat API publik modul itu bila tersedia; kolom `ruang` tetap teks seperti lama).
pub async fn halaman_opname(ruang: Option<String>) -> laravel::Result<Page> {
    let mut daftar = GudangStokOpname::query();
    if let Some(kode) = ruang.as_deref().filter(|kode| !kode.is_empty()) {
        daftar = daftar.filter(GudangStokOpname::ruang.eq(kode));
    }
    let daftar = daftar.order_by(GudangStokOpname::id.desc()).paginate(25).await?;

    Ok(inertia::render(
        "module/gudang/opname/index",
        json!({
            "daftar": serde_json::to_value(&daftar).expect("daftar terserialisasi"),
            "filters": { "ruang": ruang.unwrap_or_default() },
            "ruangans": serde_json::to_value(ruangan_aktif().await?).expect("ruangan terserialisasi"),
        }),
    ))
}

/// Detail opname: seluruh baris stok ruangannya yang masih ada isinya.
pub async fn detail_opname(id: i64) -> laravel::Result<Page> {
    let opname = GudangStokOpname::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    let barang: Vec<GudangStok> = GudangStok::query()
        .filter(GudangStok::ruang.eq(&opname.ruang))
        .filter(GudangStok::stok.gt(Decimal::default()))
        .get()
        .await?;
    let kode: Vec<GudangBarang> = GudangBarang::query()
        .filter(GudangBarang::id.is_in(barang.iter().map(|b| b.gudang_barang_id).collect::<Vec<_>>()))
        .get()
        .await?;
    let nama: std::collections::BTreeMap<i64, (String, String)> = kode
        .into_iter()
        .map(|b| (b.id, (b.kode.clone(), b.nama.clone())))
        .collect();

    let mut isi: Vec<serde_json::Value> = Vec::new();
    for stok in barang {
        let (kode_barang, nama_barang) = nama.get(&stok.gudang_barang_id).cloned().unwrap_or_default();
        isi.push(json!({
            "id": stok.id,
            "stok": angka(&stok.stok),
            "batch": stok.batch,
            "masa_berlaku": stok.masa_berlaku.map(|d| d.to_string()),
            "kode_barang": kode_barang,
            "nama_barang": nama_barang,
        }));
    }
    isi.sort_by(|a, b| {
        a["nama_barang"]
            .as_str()
            .unwrap_or("")
            .cmp(b["nama_barang"].as_str().unwrap_or(""))
    });

    Ok(inertia::render(
        "module/gudang/opname/show",
        json!({
            "opname": serde_json::to_value(&opname).expect("opname terserialisasi"),
            "barang": isi,
        }),
    ))
}

/// Simpan master barang gudang; kodenya wajib baru.
pub async fn tambah_barang(masukan: MasukanGudangBarang) -> laravel::Result<()> {
    if GudangBarang::query()
        .filter(GudangBarang::kode.eq(&masukan.kode))
        .exists()
        .await?
    {
        return Err(super::pengaturan_gudang::ke_galat_aturan(format!(
            "Kode {} sudah dipakai.",
            masukan.kode
        )));
    }

    create!(GudangBarang {
        kode: masukan.kode,
        nama: masukan.nama,
        kategori: masukan.kategori,
        satuan: masukan.satuan,
        formularium: masukan.formularium,
        aktif: masukan.aktif.unwrap_or(true),
    })
    .await?;

    Ok(())
}

/// Ubah master barang gudang; kode milik baris lain ditolak.
pub async fn perbarui_barang(id: i64, masukan: MasukanGudangBarang) -> laravel::Result<()> {
    let mut barang = GudangBarang::find(id).await?.ok_or_else(|| laravel::abort(404))?;
    let ganda = GudangBarang::query()
        .filter(GudangBarang::kode.eq(&masukan.kode))
        .filter(GudangBarang::id.ne(id))
        .exists()
        .await?;
    if ganda {
        return Err(super::pengaturan_gudang::ke_galat_aturan(format!(
            "Kode {} sudah dipakai.",
            masukan.kode
        )));
    }

    barang
        .update_values(values! {
            kode: masukan.kode,
            nama: masukan.nama,
            kategori: masukan.kategori,
            satuan: masukan.satuan,
            formularium: masukan.formularium,
            aktif: masukan.aktif.unwrap_or(true),
        })
        .await?;

    Ok(())
}

/// Keluarkan barang BHP per ruang dengan FEFO: tiap kode diambil dari batch berlaku
/// terdekat; kegagalan stok membatalkan kode tersebut dan menjawab pesan lama.
pub async fn keluarkan_bhp(petugas: i64, masukan: MasukanBhp) -> laravel::Result<usize> {
    let mut jumlah_mutasi = 0;

    for item in &masukan.items {
        if item.qty <= 0.0 {
            continue;
        }
        match keluarkan_satu(
            petugas,
            &item.kode,
            item.qty,
            masukan.pendaftaran_id,
            masukan.ruang.clone(),
        )
        .await
        {
            Ok(mutasi) => jumlah_mutasi += mutasi,
            Err(pelanggaran) => return Err(super::pengaturan_gudang::ke_galat(pelanggaran)),
        }
    }

    Ok(jumlah_mutasi)
}

/// Keluarkan satu kode barang dengan FEFO dalam satu transaksi; stok habis di tengah
/// jalan membatalkan seluruh transaksi kode itu.
async fn keluarkan_satu(
    petugas: i64,
    kode: &str,
    qty: f64,
    pendaftaran_id: Option<i64>,
    ruang: Option<String>,
) -> Result<usize, Pelanggaran> {
    let hasil: laravel::Result<usize> = db::transaction(async move |_| {
        let Some(barang) = GudangBarang::query()
            .filter(GudangBarang::kode.eq(kode))
            .first()
            .await?
        else {
            return Err(laravel::Error::msg(galat_stok_kurang(kode, qty, 0.0).pesan));
        };

        let baris = muat_baris_fefo(barang.id, ruang.as_deref()).await?;

        let pembagian = bagi_feefo(qty, &baris.iter().map(|b| angka(&b.stok)).collect::<Vec<_>>());
        let sisa = sisa_kebutuhan(qty, &pembagian);
        if sisa > 0.0 {
            return Err(laravel::Error::msg(galat_stok_kurang(kode, qty, qty - sisa).pesan));
        }

        keluarkan_batch(petugas, pendaftaran_id, barang.id, &baris, &pembagian).await
    })
    .await;

    hasil.map_err(|galat: laravel::Error| Pelanggaran::baru(galat.to_string()))
}

/// Muat baris stok satu barang (opsional per ruang) terurut FEFO: batch berlaku
/// terdekat lebih dulu; tanpa masa berlaku ditaruh di akhir.
async fn muat_baris_fefo(barang_id: i64, ruang: Option<&str>) -> laravel::Result<Vec<GudangStok>> {
    let mut cari = GudangStok::query()
        .filter(GudangStok::gudang_barang_id.eq(barang_id))
        .filter(GudangStok::stok.gt(Decimal::default()));
    if let Some(ruang) = ruang {
        cari = cari.filter(GudangStok::ruang.eq(ruang));
    }
    let mut baris: Vec<GudangStok> = cari.order_by(GudangStok::id).get().await?;
    baris.sort_by(|a, b| match (a.masa_berlaku, b.masa_berlaku) {
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (Some(_), None) => std::cmp::Ordering::Less,
        (Some(x), Some(y)) => x.cmp(&y),
    });

    Ok(baris)
}

/// Kurangi tiap baris menurut pembagian FEFO dan catat mutasi keluarnya.
async fn keluarkan_batch(
    petugas: i64,
    pendaftaran_id: Option<i64>,
    barang_id: i64,
    baris: &[GudangStok],
    pembagian: &[(usize, f64)],
) -> laravel::Result<usize> {
    let mut jumlah = 0;
    for &(urut, diambil) in pembagian {
        let stok = &baris[urut];
        let stok_angka = angka(&stok.stok);
        let mut salinan = stok.clone();
        salinan
            .update_values(values! { stok: desimal(stok_angka - diambil) })
            .await?;
        create!(GudangMutasiStok {
            gudang_stok_id: stok.id,
            gudang_barang_id: barang_id,
            tipe: "keluar".to_owned(),
            qty: desimal(diambil),
            qty_sebelum: desimal(stok_angka),
            qty_sesudah: desimal(stok_angka - diambil),
            referensi_tipe: Some(if pendaftaran_id.is_some() {
                "pendaftaran".to_owned()
            } else {
                "pemakaian_bhp".to_owned()
            }),
            referensi_id: pendaftaran_id,
            catatan: Some("Pemakaian BHP".to_owned()),
            user_input: Some(petugas),
        })
        .await?;
        jumlah += 1;
    }

    Ok(jumlah)
}

/// Buat opname baru untuk satu ruang.
pub async fn buat_opname(petugas: i64, masukan: MasukanOpname) -> laravel::Result<GudangStokOpname> {
    create!(GudangStokOpname {
        ruang_id: masukan.ruang_id,
        ruang: masukan.ruang,
        tanggal: super::pengaturan_gudang::hari_ini(),
        status: StatusOpname::Proses.teks().to_owned(),
        catatan: masukan.catatan,
        oleh: Some(petugas),
    })
    .await
}

/// Finalkan opname: selisih tiap baris menjadi mutasi penyesuaian; hanya sekali.
pub async fn finalkan_opname(id: i64, petugas: i64, hasil: &[ItemHasilOpname]) -> laravel::Result<()> {
    let mut opname = GudangStokOpname::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    periksa_boleh_diproses(&opname).map_err(super::pengaturan_gudang::ke_galat)?;
    if hasil.is_empty() {
        return Err(super::pengaturan_gudang::ke_galat_aturan(
            "Opname tidak dapat difinalkan tanpa daftar hitung.",
        ));
    }

    db::transaction(async move |_| {
        for baris in hasil {
            let Some(mut stok) = GudangStok::find(baris.gudang_stok_id).await? else {
                return Err(super::pengaturan_gudang::ke_galat_aturan(
                    "Satu atau lebih baris stok tidak ditemukan.",
                ));
            };
            let selisih = baris.qty_hasil - angka(&stok.stok);
            if selisih == 0.0 {
                continue;
            }

            let stok_sebelum = stok.stok.clone();
            stok.update_values(values! { stok: desimal(baris.qty_hasil) }).await?;
            create!(GudangMutasiStok {
                gudang_stok_id: stok.id,
                gudang_barang_id: stok.gudang_barang_id,
                tipe: "penyesuaian".to_owned(),
                qty: desimal(selisih.abs()),
                qty_sebelum: stok_sebelum,
                qty_sesudah: desimal(baris.qty_hasil),
                referensi_tipe: Some("gudang_opname".to_owned()),
                referensi_id: Some(opname.id),
                catatan: Some("Hasil opname".to_owned()),
                user_input: Some(petugas),
            })
            .await?;
        }

        opname
            .update_values(values! {
                status: StatusOpname::Final.teks().to_owned(),
                final_oleh: Some(petugas),
                final_pada: Some(crate::adaptor::waktu::sekarang()),
            })
            .await?;

        Ok(())
    })
    .await?;

    Ok(())
}

/// Batalkan opname yang masih proses; alasannya wajib nyata.
pub async fn batalkan_opname(id: i64, masukan: MasukanBatalOpname) -> laravel::Result<()> {
    let mut opname = GudangStokOpname::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    periksa_boleh_diproses(&opname).map_err(super::pengaturan_gudang::ke_galat)?;
    if masukan.alasan.trim().is_empty() {
        return Err(super::pengaturan_gudang::ke_galat_aturan(
            "Alasan pembatalan wajib diisi.",
        ));
    }

    opname
        .update_values(values! {
            status: StatusOpname::Batal.teks().to_owned(),
            catatan: Some(masukan.alasan),
        })
        .await?;

    Ok(())
}

/// Daftar ruangan aktif untuk dropdown opname; modul rawat_inap belum menulis ulang
/// tabelnya di v2, jadi daftarnya kosong sampai modul itu tersedia.
async fn ruangan_aktif() -> laravel::Result<Vec<serde_json::Value>> {
    Ok(Vec::new())
}

/// Opname yang sudah final atau batal tidak dapat diproses ulang.
fn periksa_boleh_diproses(opname: &GudangStokOpname) -> Result<(), Pelanggaran> {
    match StatusOpname::dari(&opname.status) {
        StatusOpname::Final => Err(Pelanggaran::baru("Opname sudah final dan tidak dapat diproses ulang.")),
        StatusOpname::Batal => Err(Pelanggaran::baru("Opname sudah dibatalkan.")),
        StatusOpname::Proses => Ok(()),
    }
}

/// Konversi nominal hitung (f64) ke desimal kolom; tak hingga/NaN menjadi nol.
fn desimal(nilai: f64) -> Decimal {
    Decimal::try_from(nilai).unwrap_or_default()
}

/// Baca nominal desimal kolom sebagai f64 untuk hitungan domain.
fn angka(nilai: &Decimal) -> f64 {
    nilai.to_f64().unwrap_or(0.0)
}

/// Pesan stok kurang yang sama dengan aplikasi lama.
fn galat_stok_kurang(kode: &str, diminta: f64, tersedia: f64) -> Pelanggaran {
    Pelanggaran::baru(format!(
        "Stok {kode} tidak cukup: diminta {diminta}, tersedia {tersedia}."
    ))
}
