//! Monitor apotek: pasien aktif yang dipanggil operator dan tampilan salinan resepnya.
//!
//! Identitas `no_rawat` pada monitor lama berasal dari episode pelayanan; selama modul
//! `pelayanan` belum tersambung, monitor mengenali resep lewat id domain apotek dan halaman
//! viewer menampilkan resep domain (`apotek_reseps`) beserta itemnya.

use laravel::model::create;
use serde_json::{Value, json};

use super::models::{Resep, StatusMonitorApotek};

/// Atur pasien aktif monitor; tanpa `no_rawat` pasien aktif dikosongkan seperti lama.
pub async fn atur(
    no_rawat: Option<String>,
    signature: Option<String>,
    statements: Option<Value>,
) -> laravel::Result<()> {
    laravel::db::transaction(async move |_| {
        let mut baris = StatusMonitorApotek::query()
            .order_by(StatusMonitorApotek::id)
            .first()
            .await?;
        if baris.is_none() {
            baris = Some(
                create!(StatusMonitorApotek {
                    no_rawat: None,
                    signature: None,
                    statements: None
                })
                .await?,
            );
        }
        let mut baris = baris.expect("baris monitor ada");
        laravel::model::update!(baris {
            no_rawat: no_rawat.clone(),
            signature: signature.clone(),
            statements: statements.clone(),
        })
        .await?;
        Ok(())
    })
    .await
}

/// Data pasien aktif monitor beserta tanda tangannya, bila id resep dikenali.
pub async fn pasien_aktif(no_rawat: Option<String>) -> laravel::Result<Option<Value>> {
    let baris = StatusMonitorApotek::query()
        .order_by(StatusMonitorApotek::id)
        .first()
        .await?;
    let tersimpan = no_rawat.or_else(|| baris.as_ref().and_then(|b| b.no_rawat.clone()));
    let Some(teks) = tersimpan else {
        return Ok(None);
    };
    let Ok(resep_id) = teks.parse::<i64>() else {
        return Ok(None);
    };
    let Some(resep) = Resep::find(resep_id).await? else {
        return Ok(None);
    };
    Ok(Some(patient_json(&resep, &baris).await?))
}

/// Prop `patient` halaman viewer: identitas pasien dan item resepnya.
async fn patient_json(resep: &Resep, monitor: &Option<StatusMonitorApotek>) -> laravel::Result<Value> {
    let pasien = match resep.pasien_id {
        Some(id) => crate::modules::pasien::Pasien::find(id).await?,
        None => None,
    };
    let dokter = match resep.dokter_id {
        Some(id) => crate::modules::sdm_payroll::Dokter::find(id).await?,
        None => None,
    };
    let items: Vec<Value> = super::models::ResepItem::query()
        .filter(super::models::ResepItem::apotek_resep_id.eq(resep.id))
        .order_by(super::models::ResepItem::id)
        .get()
        .await?
        .iter()
        .map(|i| {
            json!({
                "nama_obat": i.nama_barang,
                "jumlah_diberikan": i.qty.to_f64().unwrap_or(0.0),
                "instruksi": i.instruksi,
                "signa": i.signa,
                "satuan_gudang": i.satuan,
            })
        })
        .collect();

    let mut patient = json!({
        "no_rawat": resep.id.to_string(),
        "nama": pasien.as_ref().map(|p| p.nama.clone()).unwrap_or_else(|| "-".to_owned()),
        "no_rm": pasien.as_ref().map(|p| p.no_rm.clone()).unwrap_or_else(|| "-".to_owned()),
        "alamat": pasien.as_ref().and_then(|p| p.alamat.clone()).unwrap_or_else(|| "-".to_owned()),
        "telepon": pasien.as_ref().and_then(|p| p.telepon.clone()).unwrap_or_else(|| "-".to_owned()),
        "tanggal_lahir": pasien.as_ref().map(|p| p.tanggal_lahir.map(|t| t.to_string())).unwrap_or(None),
        "dokter": dokter.map(|d| d.nama).unwrap_or_else(|| "-".to_owned()),
        "poli": "-",
        "created_at": resep.tanggal.to_string(),
        "obats": items,
    });
    if let Some(monitor) = monitor
        && monitor.no_rawat.as_deref() == Some(resep.id.to_string().as_str())
    {
        patient["signature"] = monitor.signature.clone().map(Value::String).unwrap_or(Value::Null);
        patient["statements"] = monitor.statements.clone().unwrap_or(Value::Null);
    }
    Ok(patient)
}
