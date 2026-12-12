//! CRUD data medis datamaster (`/datamaster/medis/*`): alergi, ICD, diet, makanan,
//! sarana, spesialis, radiologi, HTT, penggunaan obat, kategori tindakan, dan group lab.
//! Semua berpola sama dengan poli: daftar berpaginasi + pencarian, tambah, ubah, hapus,
// dijaga autentikasi dan izin `master_data.view`. Pesan flash dwibahasa dari cookie `bahasa`.

use laravel::auth::Authenticate;
use laravel::db::values;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;
use laravel::routing::{Params, Router};
use laravel::validation::{ValidRequest, invalid};

use crate::kernel::bahasa::Bahasa;
use crate::modules::akses::{User, can};

use super::models::{
    Alergi, GroupLab, HttPemeriksaan, HttSubpemeriksaan, Icd9, Icd10, JenisDiet, KategoriTindakan, Makanan,
    PenggunaanObat, RadiologiJenis, RadiologiPemeriksaan, Sarana, Spesialis, Tindakan,
};

/// Kata kunci pencarian `?search=`.
#[laravel::query]
pub struct Pencarian {
    pub search: Option<String>,
}

/// Satu pilihan dropdown induk (id + label) untuk form relasi.
#[derive(serde::Serialize)]
pub struct Opsi {
    pub id: i64,
    pub label: String,
}

macro_rules! crud_medis {
    (
        $model:ident, $slug:literal, $label:expr, $label_en:expr, $halaman:expr,
        $daftar:ident, $simpan:ident, $ubah:ident, $hapus:ident, $masukan:ident,
        [$($field:ident),+ $(,)?], unik: $unik:ident, cari: [$($cari:ident),+ $(,)?]
    ) => {
        #[laravel::input]
        #[validate(anyone)]
        pub struct $masukan {
            $(#[validate(required, max_length(255))]
            pub $field: String,)+
        }

        pub async fn $daftar(request: Request) -> laravel::Result<Page> {
            let kata = request.query::<Pencarian>().await?.search.unwrap_or_default();
            let mut daftar = $model::query().order_by($model::id.desc());

            if !kata.is_empty() {
                let pola = format!("%{kata}%");
                daftar = daftar.filter(laravel::db::any([
                    $($model::$cari.like(pola.clone())),+
                ]));
            }

            let baris = daftar.paginate(10).await?;

            let mut props: Props = props! {};
            props.insert("baris".to_owned(), serde_json::to_value(&baris).expect("terserialisasi"));
            props.insert("filters".to_owned(), serde_json::json!({ "search": kata }));
            Ok(inertia::render($halaman, props))
        }

        pub async fn $simpan(
            _pengguna: Authenticated<User>,
            masukan: ValidRequest<$masukan>,
        ) -> laravel::Result<Redirect> {
            let (input, request) = masukan.into_parts();
            let bahasa = crate::adaptor::bahasa::dari_request(&request);

            if $model::query()
                .filter($model::$unik.eq(&input.$unik))
                .first()
                .await?
                .is_some()
            {
                let pesan = match bahasa {
                    Bahasa::Id => format!("Data {} sudah ada.", $label),
                    Bahasa::En => format!("This {} already exists.", $label_en),
                };
                invalid!($unik => pesan);
            }

            laravel::model::create!($model {
                $($field: input.$field.clone(),)+
            })
            .await?;

            let pesan = match bahasa {
                Bahasa::Id => format!("Data {} berhasil ditambahkan", $label),
                Bahasa::En => format!("{} added successfully", $label_en),
            };
            Ok(Redirect::back().with("success", pesan))
        }

        pub async fn $ubah(
            _pengguna: Authenticated<User>,
            Params(id): Params<i64>,
            masukan: ValidRequest<$masukan>,
        ) -> laravel::Result<Redirect> {
            let (input, request) = masukan.into_parts();
            let bahasa = crate::adaptor::bahasa::dari_request(&request);
            let mut baris = $model::find(id).await?.ok_or_else(|| laravel::abort(404))?;

            if $model::query()
                .filter($model::$unik.eq(&input.$unik))
                .filter($model::id.ne(id))
                .first()
                .await?
                .is_some()
            {
                let pesan = match bahasa {
                    Bahasa::Id => format!("Data {} sudah ada.", $label),
                    Bahasa::En => format!("This {} already exists.", $label_en),
                };
                invalid!($unik => pesan);
            }

            baris
                .update_values(values! {
                    $($field: input.$field.clone(),)+
                })
                .await?;

            let pesan = match bahasa {
                Bahasa::Id => format!("Data {} berhasil diupdate", $label),
                Bahasa::En => format!("{} updated successfully", $label_en),
            };
            Ok(Redirect::back().with("success", pesan))
        }

        pub async fn $hapus(
            _pengguna: Authenticated<User>,
            Params(id): Params<i64>,
            request: Request,
        ) -> laravel::Result<Redirect> {
            let bahasa = crate::adaptor::bahasa::dari_request(&request);
            $model::find(id)
                .await?
                .ok_or_else(|| laravel::abort(404))?
                .delete()
                .await?;

            let pesan = match bahasa {
                Bahasa::Id => format!("Data {} berhasil dihapus", $label),
                Bahasa::En => format!("{} deleted successfully", $label_en),
            };
            Ok(Redirect::back().with("success", pesan))
        }
    };
}

crud_medis!(
    Alergi, "alergi", "Alergi", "Allergy",
    "module/master/medis/alergi/index", daftar_alergi, simpan_alergi, ubah_alergi, hapus_alergi,
    AlergiMasukan, [kode, jenis_alergi, nama], unik: kode, cari: [kode, nama]
);
crud_medis!(
    Icd10, "icd10", "ICD-10", "ICD-10",
    "module/master/medis/icd10/index", daftar_icd10, simpan_icd10, ubah_icd10, hapus_icd10,
    Icd10Masukan, [kode, nama, perlu_rujuk], unik: kode, cari: [kode, nama]
);
crud_medis!(
    Icd9, "icd9", "ICD-9", "ICD-9",
    "module/master/medis/icd9/index", daftar_icd9, simpan_icd9, ubah_icd9, hapus_icd9,
    Icd9Masukan, [kode, nama], unik: kode, cari: [kode, nama]
);
crud_medis!(
    JenisDiet, "jenis-diet", "Jenis Diet", "Diet Type",
    "module/master/medis/jenis-diet/index", daftar_jenis_diet, simpan_jenis_diet, ubah_jenis_diet,
    hapus_jenis_diet, JenisDietMasukan, [nama], unik: nama, cari: [nama]
);
crud_medis!(
    Makanan, "makanan", "Makanan", "Food",
    "module/master/medis/makanan/index", daftar_makanan, simpan_makanan, ubah_makanan, hapus_makanan,
    MakananMasukan, [nama], unik: nama, cari: [nama]
);
crud_medis!(
    Sarana, "sarana", "Sarana", "Facility",
    "module/master/medis/sarana/index", daftar_sarana, simpan_sarana, ubah_sarana, hapus_sarana,
    SaranaMasukan, [nama, kode], unik: kode, cari: [nama, kode]
);
crud_medis!(
    Spesialis, "spesialis", "Spesialis", "Specialist",
    "module/master/medis/spesialis/index", daftar_spesialis, simpan_spesialis, ubah_spesialis,
    hapus_spesialis, SpesialisMasukan, [nama, kode], unik: kode, cari: [nama, kode]
);
crud_medis!(
    RadiologiJenis, "radiologi-jenis", "Radiologi Jenis", "Radiology Type",
    "module/master/medis/radiologi-jenis/index", daftar_radiologi_jenis, simpan_radiologi_jenis,
    ubah_radiologi_jenis, hapus_radiologi_jenis, RadiologiJenisMasukan, [nama], unik: nama, cari: [nama]
);
crud_medis!(
    HttPemeriksaan, "htt-pemeriksaan", "HTT Pemeriksaan", "HTT Examination",
    "module/master/medis/htt-pemeriksaan/index", daftar_htt, simpan_htt, ubah_htt, hapus_htt,
    HttPemeriksaanMasukan, [nama_pemeriksaan], unik: nama_pemeriksaan, cari: [nama_pemeriksaan]
);
crud_medis!(
    PenggunaanObat, "penggunaan-obat", "Penggunaan Obat", "Medication Use",
    "module/master/medis/penggunaan-obat/index", daftar_penggunaan_obat, simpan_penggunaan_obat,
    ubah_penggunaan_obat, hapus_penggunaan_obat, PenggunaanObatMasukan, [nama], unik: nama, cari: [nama]
);
crud_medis!(
    KategoriTindakan, "kategori-tindakan", "Kategori Tindakan", "Action Category",
    "module/master/medis/kategori-tindakan/index", daftar_kategori_tindakan, simpan_kategori_tindakan,
    ubah_kategori_tindakan, hapus_kategori_tindakan, KategoriTindakanMasukan, [nama], unik: nama, cari: [nama]
);
crud_medis!(
    GroupLab, "group-lab", "Group Lab", "Lab Group",
    "module/master/medis/group-lab/index", daftar_group_lab, simpan_group_lab, ubah_group_lab,
    hapus_group_lab, GroupLabMasukan, [nama], unik: nama, cari: [nama]
);

// ---- Model berelasi: pemeriksaan radiologi (induk jenis), sub HTT (induk HTT) ----

/// Masukan pemeriksaan radiologi.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanRadiologiPemeriksaan {
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(required)]
    pub id_jenis: i64,
}

/// Masukan subpemeriksaan HTT.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanHttSub {
    #[validate(required, max_length(255))]
    pub nama: String,
    #[validate(required)]
    pub htt_pemeriksaan_id: i64,
}

pub async fn daftar_radiologi_pemeriksaan(request: Request) -> laravel::Result<Page> {
    let kata = request.query::<Pencarian>().await?.search.unwrap_or_default();
    let mut daftar = RadiologiPemeriksaan::query().order_by(RadiologiPemeriksaan::nama);

    if !kata.is_empty() {
        let pola = format!("%{kata}%");
        daftar = daftar.filter(RadiologiPemeriksaan::nama.like(pola));
    }

    let baris = daftar.paginate(10).await?;
    let jenis = RadiologiJenis::query()
        .order_by(RadiologiJenis::nama)
        .get()
        .await?
        .into_iter()
        .map(|j| Opsi {
            id: j.id,
            label: j.nama,
        })
        .collect::<Vec<_>>();

    let mut props: Props = props! {};
    props.insert(
        "baris".to_owned(),
        serde_json::to_value(&baris).expect("terserialisasi"),
    );
    props.insert("filters".to_owned(), serde_json::json!({ "search": kata }));
    props.insert(
        "induk".to_owned(),
        serde_json::to_value(&jenis).expect("terserialisasi"),
    );
    Ok(inertia::render(
        "module/master/medis/radiologi-pemeriksaan/index",
        props,
    ))
}

pub async fn simpan_radiologi_pemeriksaan(
    _pengguna: Authenticated<User>,
    masukan: ValidRequest<MasukanRadiologiPemeriksaan>,
) -> laravel::Result<Redirect> {
    let (input, request) = masukan.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);

    laravel::model::create!(RadiologiPemeriksaan {
        nama: input.nama.clone(),
        id_jenis: input.id_jenis,
    })
    .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih(
            "Pemeriksaan Radiologi berhasil ditambahkan",
            "Radiology Examination added successfully",
        ),
    ))
}

pub async fn ubah_radiologi_pemeriksaan(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    masukan: ValidRequest<MasukanRadiologiPemeriksaan>,
) -> laravel::Result<Redirect> {
    let (input, request) = masukan.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    let mut baris = RadiologiPemeriksaan::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    baris
        .update_values(values! {
            nama: input.nama.clone(),
            id_jenis: input.id_jenis,
        })
        .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih(
            "Pemeriksaan Radiologi berhasil diupdate",
            "Radiology Examination updated successfully",
        ),
    ))
}

pub async fn hapus_radiologi_pemeriksaan(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    RadiologiPemeriksaan::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih(
            "Pemeriksaan Radiologi berhasil dihapus",
            "Radiology Examination deleted successfully",
        ),
    ))
}

pub async fn daftar_htt_sub(request: Request) -> laravel::Result<Page> {
    let kata = request.query::<Pencarian>().await?.search.unwrap_or_default();
    let mut daftar = HttSubpemeriksaan::query().order_by(HttSubpemeriksaan::nama);

    if !kata.is_empty() {
        let pola = format!("%{kata}%");
        daftar = daftar.filter(HttSubpemeriksaan::nama.like(pola));
    }

    let baris = daftar.paginate(10).await?;
    let induk = HttPemeriksaan::query()
        .order_by(HttPemeriksaan::nama_pemeriksaan)
        .get()
        .await?
        .into_iter()
        .map(|j| Opsi {
            id: j.id,
            label: j.nama_pemeriksaan,
        })
        .collect::<Vec<_>>();

    let mut props: Props = props! {};
    props.insert(
        "baris".to_owned(),
        serde_json::to_value(&baris).expect("terserialisasi"),
    );
    props.insert("filters".to_owned(), serde_json::json!({ "search": kata }));
    props.insert(
        "induk".to_owned(),
        serde_json::to_value(&induk).expect("terserialisasi"),
    );
    Ok(inertia::render("module/master/medis/htt-subpemeriksaan/index", props))
}

pub async fn simpan_htt_sub(
    _pengguna: Authenticated<User>,
    masukan: ValidRequest<MasukanHttSub>,
) -> laravel::Result<Redirect> {
    let (input, request) = masukan.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);

    laravel::model::create!(HttSubpemeriksaan {
        nama: input.nama.clone(),
        htt_pemeriksaan_id: input.htt_pemeriksaan_id,
    })
    .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih(
            "Subpemeriksaan HTT berhasil ditambahkan",
            "HTT Sub-examination added successfully",
        ),
    ))
}

pub async fn ubah_htt_sub(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    masukan: ValidRequest<MasukanHttSub>,
) -> laravel::Result<Redirect> {
    let (input, request) = masukan.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    let mut baris = HttSubpemeriksaan::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    baris
        .update_values(values! {
            nama: input.nama.clone(),
            htt_pemeriksaan_id: input.htt_pemeriksaan_id,
        })
        .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih(
            "Subpemeriksaan HTT berhasil diupdate",
            "HTT Sub-examination updated successfully",
        ),
    ))
}

pub async fn hapus_htt_sub(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    HttSubpemeriksaan::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih(
            "Subpemeriksaan HTT berhasil dihapus",
            "HTT Sub-examination deleted successfully",
        ),
    ))
}

// ---- Tindakan: kode + kategori opsional + tarif desimal ----

/// Masukan tindakan; tarif dikirim angka lalu diubah ke desimal.
#[laravel::input]
#[validate(anyone)]
pub struct MasukanTindakan {
    #[validate(required, max_length(255))]
    pub kode: String,
    #[validate(required, max_length(255))]
    pub nama: String,
    pub kategori_id: Option<i64>,
    #[validate(required)]
    pub tarif_dokter: f64,
    #[validate(required)]
    pub tarif_perawat: f64,
    #[validate(required)]
    pub tarif_total: f64,
}

pub async fn daftar_tindakan(request: Request) -> laravel::Result<Page> {
    let kata = request.query::<Pencarian>().await?.search.unwrap_or_default();
    let mut daftar = Tindakan::query().order_by(Tindakan::nama);

    if !kata.is_empty() {
        let pola = format!("%{kata}%");
        daftar = daftar.filter(laravel::db::any([
            Tindakan::nama.like(pola.clone()),
            Tindakan::kode.like(pola),
        ]));
    }

    let baris = daftar.paginate(10).await?;
    let kategoris = KategoriTindakan::query()
        .order_by(KategoriTindakan::nama)
        .get()
        .await?
        .into_iter()
        .map(|k| Opsi {
            id: k.id,
            label: k.nama,
        })
        .collect::<Vec<_>>();

    let mut props: Props = props! {};
    props.insert(
        "baris".to_owned(),
        serde_json::to_value(&baris).expect("terserialisasi"),
    );
    props.insert("filters".to_owned(), serde_json::json!({ "search": kata }));
    props.insert(
        "kategoris".to_owned(),
        serde_json::to_value(&kategoris).expect("terserialisasi"),
    );
    Ok(inertia::render("module/master/medis/tindakan/index", props))
}

pub async fn simpan_tindakan(
    _pengguna: Authenticated<User>,
    masukan: ValidRequest<MasukanTindakan>,
) -> laravel::Result<Redirect> {
    let (input, request) = masukan.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);

    if Tindakan::query()
        .filter(Tindakan::kode.eq(&input.kode))
        .first()
        .await?
        .is_some()
    {
        invalid!(kode => bahasa.pilih("Kode Tindakan sudah dipakai.", "This action code is already in use."));
    }

    laravel::model::create!(Tindakan {
        kode: input.kode.clone(),
        nama: input.nama.clone(),
        kategori_id: input.kategori_id,
        tarif_dokter: laravel::numeric::Decimal::try_from(input.tarif_dokter).unwrap_or_default(),
        tarif_perawat: laravel::numeric::Decimal::try_from(input.tarif_perawat).unwrap_or_default(),
        tarif_total: laravel::numeric::Decimal::try_from(input.tarif_total).unwrap_or_default(),
    })
    .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih("Tindakan berhasil ditambahkan", "Action added successfully"),
    ))
}

pub async fn ubah_tindakan(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    masukan: ValidRequest<MasukanTindakan>,
) -> laravel::Result<Redirect> {
    let (input, request) = masukan.into_parts();
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    let mut baris = Tindakan::find(id).await?.ok_or_else(|| laravel::abort(404))?;

    if Tindakan::query()
        .filter(Tindakan::kode.eq(&input.kode))
        .filter(Tindakan::id.ne(id))
        .first()
        .await?
        .is_some()
    {
        invalid!(kode => bahasa.pilih("Kode Tindakan sudah dipakai.", "This action code is already in use."));
    }

    baris
        .update_values(values! {
            kode: input.kode.clone(),
            nama: input.nama.clone(),
            kategori_id: input.kategori_id,
            tarif_dokter: laravel::numeric::Decimal::try_from(input.tarif_dokter).unwrap_or_default(),
            tarif_perawat: laravel::numeric::Decimal::try_from(input.tarif_perawat).unwrap_or_default(),
            tarif_total: laravel::numeric::Decimal::try_from(input.tarif_total).unwrap_or_default(),
        })
        .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih("Tindakan berhasil diupdate", "Action updated successfully"),
    ))
}

pub async fn hapus_tindakan(
    _pengguna: Authenticated<User>,
    Params(id): Params<i64>,
    request: Request,
) -> laravel::Result<Redirect> {
    let bahasa = crate::adaptor::bahasa::dari_request(&request);
    Tindakan::find(id)
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .delete()
        .await?;

    Ok(Redirect::back().with(
        "success",
        bahasa.pilih("Tindakan berhasil dihapus", "Action deleted successfully"),
    ))
}

/// Rute data medis datamaster, dijaga autentikasi dan izin `master_data.view`.
pub fn routes(route: &mut Router) {
    routes_umum(route);
    routes_relasi(route);
    routes_tindakan(route);
}

fn routes_umum(route: &mut Router) {
    route
        .prefix("/datamaster/medis")
        .middleware(Authenticate)
        .middleware(can("master_data.view".to_owned()))
        .group(|route| {
            route.get("alergi", daftar_alergi);
            route.post("alergi", simpan_alergi);
            route.put("alergi/{id}", ubah_alergi);
            route.delete("alergi/{id}", hapus_alergi);
            route.get("icd10", daftar_icd10);
            route.post("icd10", simpan_icd10);
            route.put("icd10/{id}", ubah_icd10);
            route.delete("icd10/{id}", hapus_icd10);
            route.get("icd9", daftar_icd9);
            route.post("icd9", simpan_icd9);
            route.put("icd9/{id}", ubah_icd9);
            route.delete("icd9/{id}", hapus_icd9);
            route.get("jenis-diet", daftar_jenis_diet);
            route.post("jenis-diet", simpan_jenis_diet);
            route.put("jenis-diet/{id}", ubah_jenis_diet);
            route.delete("jenis-diet/{id}", hapus_jenis_diet);
            route.get("makanan", daftar_makanan);
            route.post("makanan", simpan_makanan);
            route.put("makanan/{id}", ubah_makanan);
            route.delete("makanan/{id}", hapus_makanan);
            route.get("sarana", daftar_sarana);
            route.post("sarana", simpan_sarana);
            route.put("sarana/{id}", ubah_sarana);
            route.delete("sarana/{id}", hapus_sarana);
            route.get("spesialis", daftar_spesialis);
            route.post("spesialis", simpan_spesialis);
            route.put("spesialis/{id}", ubah_spesialis);
            route.delete("spesialis/{id}", hapus_spesialis);
        });
}

fn routes_relasi(route: &mut Router) {
    route
        .prefix("/datamaster/medis")
        .middleware(Authenticate)
        .middleware(can("master_data.view".to_owned()))
        .group(|route| {
            route.get("radiologi-jenis", daftar_radiologi_jenis);
            route.post("radiologi-jenis", simpan_radiologi_jenis);
            route.put("radiologi-jenis/{id}", ubah_radiologi_jenis);
            route.delete("radiologi-jenis/{id}", hapus_radiologi_jenis);
            route.get("radiologi-pemeriksaan", daftar_radiologi_pemeriksaan);
            route.post("radiologi-pemeriksaan", simpan_radiologi_pemeriksaan);
            route.put("radiologi-pemeriksaan/{id}", ubah_radiologi_pemeriksaan);
            route.delete("radiologi-pemeriksaan/{id}", hapus_radiologi_pemeriksaan);
            route.get("htt-pemeriksaan", daftar_htt);
            route.post("htt-pemeriksaan", simpan_htt);
            route.put("htt-pemeriksaan/{id}", ubah_htt);
            route.delete("htt-pemeriksaan/{id}", hapus_htt);
            route.get("penggunaan-obat", daftar_penggunaan_obat);
            route.post("penggunaan-obat", simpan_penggunaan_obat);
            route.put("penggunaan-obat/{id}", ubah_penggunaan_obat);
            route.delete("penggunaan-obat/{id}", hapus_penggunaan_obat);
            route.get("htt-subpemeriksaan", daftar_htt_sub);
            route.post("htt-subpemeriksaan", simpan_htt_sub);
            route.put("htt-subpemeriksaan/{id}", ubah_htt_sub);
            route.delete("htt-subpemeriksaan/{id}", hapus_htt_sub);
        });
}

fn routes_tindakan(route: &mut Router) {
    route
        .prefix("/datamaster/medis")
        .middleware(Authenticate)
        .middleware(can("master_data.view".to_owned()))
        .group(|route| {
            route.get("kategori-tindakan", daftar_kategori_tindakan);
            route.post("kategori-tindakan", simpan_kategori_tindakan);
            route.put("kategori-tindakan/{id}", ubah_kategori_tindakan);
            route.delete("kategori-tindakan/{id}", hapus_kategori_tindakan);
            route.get("tindakan", daftar_tindakan);
            route.post("tindakan", simpan_tindakan);
            route.put("tindakan/{id}", ubah_tindakan);
            route.delete("tindakan/{id}", hapus_tindakan);
            route.get("group-lab", daftar_group_lab);
            route.post("group-lab", simpan_group_lab);
            route.put("group-lab/{id}", ubah_group_lab);
            route.delete("group-lab/{id}", hapus_group_lab);
        });
}
