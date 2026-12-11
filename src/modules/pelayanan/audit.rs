//! Aksi audit bundle keselamatan pasien (perilaku `Audit_Bundle_Controller` +
//! `LayananAuditBundle`): hasil audit disimpan dengan jawaban yang disaring server dan skor
//! persen yang dihitung server. Kelola paket dan butirnya diberikan agar paket Kemenkes
//! tidak tergantung seeder; hasil audit sendiri selalu menjadi baris baru (lama tidak
//! idempoten).

use laravel::model::{create, update};
use laravel::pagination::Paginator;
use serde::Serialize;
use serde_json::{Value, json};

use crate::kernel::galat::{Galat, JenisGalat};
use crate::modules::akses::User;

use super::domain;
use super::models::{AuditBundle, AuditBundleHasil, AuditBundleItem};

/// Banyaknya hasil per halaman daftar, seperti aplikasi lama.
pub const BARIS_PER_HALAMAN: u64 = 25;

fn galat(pesan: impl Into<String>) -> laravel::Error {
    Galat::baru(JenisGalat::AturanBisnis, pesan).into()
}

/// Satu jawaban butir dari klien; nilai yang kurang dibaca false oleh aturan domain.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanJawaban {
    #[validate(required)]
    pub item_id: i64,
    pub ya: Option<bool>,
    pub tidak_aplikabel: Option<bool>,
}

/// Masukan pencatatan hasil audit.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanHasil {
    #[validate(required, exists(AuditBundle::id))]
    pub audit_bundle_id: i64,
    #[validate(required)]
    pub tanggal: String,
    #[validate(max_length(120))]
    pub lokasi: Option<String>,
    #[validate(max_length(60))]
    pub nomor_register: Option<String>,
    #[validate(max_length(2000))]
    pub catatan: Option<String>,
    #[validate(required, min_items(1))]
    pub jawaban: Vec<MasukanJawaban>,
}

/// Masukan kelola paket audit.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanPaket {
    #[validate(required, max_length(150))]
    pub nama: String,
    #[validate(required, max_length(40))]
    pub kode: String,
    #[validate(max_length(2000))]
    pub deskripsi: Option<String>,
    pub aktif: Option<bool>,
}

/// Masukan kelola butir satu paket.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanButir {
    #[validate(required, exists(AuditBundle::id))]
    pub audit_bundle_id: i64,
    #[validate(required)]
    pub pertanyaan: String,
    #[validate(max_value(127))]
    pub urutan: Option<i8>,
    pub aktif: Option<bool>,
}

/// Catat hasil audit satu paket: jawaban di luar paket diabaikan tetapi skor tetap murni dari
/// butir paketnya, dihitung server seperti lama.
pub async fn catat_hasil(pengguna: &User, masukan: MasukanHasil) -> laravel::Result<AuditBundleHasil> {
    let tanggal = masukan
        .tanggal
        .trim()
        .parse::<jiff::civil::Date>()
        .map_err(|_| galat("Tanggal tidak sah, gunakan YYYY-MM-DD."))?;

    let bundle = AuditBundle::find(masukan.audit_bundle_id)
        .await?
        .ok_or_else(|| galat("Paket audit tidak ditemukan."))?;

    let butir: Vec<AuditBundleItem> = AuditBundleItem::query()
        .filter(AuditBundleItem::audit_bundle_id.eq(bundle.id))
        .filter(AuditBundleItem::aktif.eq(true))
        .get()
        .await?;
    let item_sah: std::collections::BTreeSet<i64> = butir.iter().map(|b| b.id).collect();

    let saringan = domain::saring_jawaban_audit(&jawaban_mentah(&masukan.jawaban), &item_sah);
    let skor = domain::skor_audit(&saringan);
    let jawaban_sah: Vec<Value> = saringan
        .berlaku
        .iter()
        .map(|j| {
            json!({
                "item_id": j.item_id,
                "ya": j.ya,
                "tidak_aplikabel": j.tidak_aplikabel,
            })
        })
        .collect();

    create!(AuditBundleHasil {
        audit_bundle_id: bundle.id,
        tanggal,
        lokasi: masukan.lokasi.clone(),
        nomor_register: masukan.nomor_register.clone(),
        jawaban: json!(jawaban_sah),
        skor_persen: skor as i8,
        catatan: masukan.catatan.clone(),
        petugas_id: Some(pengguna.id),
    })
    .await
}

/// Larik jawaban klien menjadi nilai JSON untuk aturan domain yang sama dengan lama.
fn jawaban_mentah(jawaban: &[MasukanJawaban]) -> Value {
    Value::Array(
        jawaban
            .iter()
            .map(|j| {
                json!({
                    "item_id": j.item_id,
                    "ya": j.ya.unwrap_or(false),
                    "tidak_aplikabel": j.tidak_aplikabel.unwrap_or(false),
                })
            })
            .collect(),
    )
}

/// Baris daftar hasil pada halaman (`hasils.data[]`).
#[derive(Serialize)]
pub struct BarisHasil {
    pub id: i64,
    pub bundle: Option<String>,
    pub kode: Option<String>,
    /// `dd-mm-yyyy` seperti bentuk halaman lama.
    pub tanggal: String,
    pub lokasi: Option<String>,
    pub nomor_register: Option<String>,
    pub skor_persen: i8,
    pub catatan: Option<String>,
}

/// Halaman audit: paket aktif beserta butirnya dan daftar hasil terbaru, saring paket bila
/// `bundle_id` lebih dari nol.
pub async fn halaman(bundle_id: Option<i64>) -> laravel::Result<(Vec<Value>, Paginator<BarisHasil>)> {
    let daftar = daftar_paket_aktif().await?;

    let mut kueri = AuditBundleHasil::query()
        .order_by(AuditBundleHasil::tanggal.desc())
        .order_by(AuditBundleHasil::id.desc());
    if let Some(id) = bundle_id.filter(|id| *id > 0) {
        kueri = kueri.filter(AuditBundleHasil::audit_bundle_id.eq(id));
    }
    let hasils = kueri.paginate(BARIS_PER_HALAMAN).await?;
    let nama_paket = nama_paket_hasil(hasils.items()).await?;

    Ok((daftar, hasils.map(|h| baris_hasil(&h, &nama_paket))))
}

/// Daftar paket aktif beserta butirnya, bentuk `[{id, nama, kode, deskripsi, items}]`.
async fn daftar_paket_aktif() -> laravel::Result<Vec<Value>> {
    let paket: Vec<AuditBundle> = AuditBundle::query()
        .filter(AuditBundle::aktif.eq(true))
        .order_by(AuditBundle::nama)
        .order_by(AuditBundle::id)
        .get()
        .await?;
    let ids: Vec<i64> = paket.iter().map(|p| p.id).collect();
    let butir: Vec<AuditBundleItem> = if ids.is_empty() {
        Vec::new()
    } else {
        AuditBundleItem::query()
            .filter(AuditBundleItem::audit_bundle_id.is_in(&ids))
            .order_by(AuditBundleItem::urutan)
            .order_by(AuditBundleItem::id)
            .get()
            .await?
    };

    let mut per_paket: std::collections::BTreeMap<i64, Vec<Value>> = Default::default();
    for b in &butir {
        per_paket
            .entry(b.audit_bundle_id)
            .or_default()
            .push(json!({ "id": b.id, "pertanyaan": b.pertanyaan, "urutan": b.urutan, "aktif": b.aktif }));
    }
    let daftar: Vec<Value> = paket
        .iter()
        .map(|p| {
            json!({
                "id": p.id,
                "nama": p.nama,
                "kode": p.kode,
                "deskripsi": p.deskripsi,
                "items": per_paket.remove(&p.id).unwrap_or_default(),
            })
        })
        .collect();

    Ok(daftar)
}

/// Proyeksi satu hasil audit menjadi baris halaman, dengan nama/kode paket dari `nama_paket`.
fn baris_hasil(
    h: &AuditBundleHasil,
    nama_paket: &std::collections::BTreeMap<i64, (Option<String>, Option<String>)>,
) -> BarisHasil {
    BarisHasil {
        bundle: nama_paket.get(&h.audit_bundle_id).and_then(|p| p.0.clone()),
        kode: nama_paket.get(&h.audit_bundle_id).and_then(|p| p.1.clone()),
        tanggal: format!(
            "{:02}-{:02}-{:04}",
            h.tanggal.day(),
            h.tanggal.month(),
            h.tanggal.year()
        ),
        lokasi: h.lokasi.clone(),
        nomor_register: h.nomor_register.clone(),
        skor_persen: h.skor_persen,
        catatan: h.catatan.clone(),
        id: h.id,
    }
}

/// Peta paket → (nama, kode) untuk satu halaman hasil; satu kueri tanpa N+1.
async fn nama_paket_hasil(
    hasils: &[AuditBundleHasil],
) -> laravel::Result<std::collections::BTreeMap<i64, (Option<String>, Option<String>)>> {
    let mut ids: Vec<i64> = hasils.iter().map(|h| h.audit_bundle_id).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Ok(Default::default());
    }
    let paket: Vec<AuditBundle> = AuditBundle::query().filter(AuditBundle::id.is_in(&ids)).get().await?;

    Ok(paket
        .into_iter()
        .map(|p| (p.id, (Some(p.nama), Some(p.kode))))
        .collect())
}

/// Tambah paket audit baru; kode yang sudah dipakai ditolak (kolomnya unik).
pub async fn tambah_paket(masukan: MasukanPaket) -> laravel::Result<AuditBundle> {
    let ada = AuditBundle::query()
        .filter(AuditBundle::kode.eq(masukan.kode.clone()))
        .exists()
        .await?;
    if ada {
        return Err(galat(format!("Kode paket '{}' sudah dipakai.", masukan.kode)));
    }

    create!(AuditBundle {
        nama: masukan.nama.clone(),
        kode: masukan.kode.clone(),
        deskripsi: masukan.deskripsi.clone(),
        aktif: masukan.aktif.unwrap_or(true),
    })
    .await
}

/// Ubah paket audit yang ada.
pub async fn ubah_paket(baris: AuditBundle, masukan: MasukanPaket) -> laravel::Result<AuditBundle> {
    let dipakai = AuditBundle::query()
        .filter(AuditBundle::kode.eq(masukan.kode.clone()) & AuditBundle::id.ne(baris.id))
        .exists()
        .await?;
    if dipakai {
        return Err(galat(format!("Kode paket '{}' sudah dipakai.", masukan.kode)));
    }

    let mut baris = baris;
    update!(baris {
        nama: masukan.nama.clone(),
        kode: masukan.kode.clone(),
        deskripsi: masukan.deskripsi.clone(),
        aktif: masukan.aktif.unwrap_or(true),
    })
    .await?;

    Ok(baris)
}

/// Tambah butir pertanyaan pada satu paket.
pub async fn tambah_butir(masukan: MasukanButir) -> laravel::Result<AuditBundleItem> {
    AuditBundle::find(masukan.audit_bundle_id)
        .await?
        .ok_or_else(|| galat("Paket audit tidak ditemukan."))?;

    create!(AuditBundleItem {
        audit_bundle_id: masukan.audit_bundle_id,
        pertanyaan: masukan.pertanyaan.clone(),
        urutan: masukan.urutan.unwrap_or(0),
        aktif: masukan.aktif.unwrap_or(true),
    })
    .await
}

/// Ubah satu butir pertanyaan.
pub async fn ubah_butir(baris: AuditBundleItem, masukan: MasukanButir) -> laravel::Result<AuditBundleItem> {
    let mut baris = baris;
    update!(baris {
        pertanyaan: masukan.pertanyaan.clone(),
        urutan: masukan.urutan.unwrap_or(baris.urutan),
        aktif: masukan.aktif.unwrap_or(baris.aktif),
    })
    .await?;

    Ok(baris)
}

/// Hapus satu butir pertanyaan.
pub async fn hapus_butir(baris: AuditBundleItem) -> laravel::Result<()> {
    baris.delete().await
}
