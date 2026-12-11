use app::modules::akses::User;
use app::testing::hitung_query;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn sukses_testing_hitung_query_menghitung_tanpa_kendali_transaksi(_app: Application) -> laravel::Result<()> {
    let hitung = hitung_query::mulai();

    User::find(1).await?;
    assert_eq!(hitung.total(), 1, "satu SELECT");

    let user = create!(User {
        name: "Uji Hitung",
        email: "hitung@example.com",
        password: "rahasia",
    })
    .await?;
    assert_eq!(hitung.total(), 2, "bertambah satu INSERT");

    let (id, nama) = (user.id, "Berubah");
    db::transaction(async |tx| {
        db::query!(tx, "UPDATE users SET name = {nama} WHERE id = {id}")
            .update()
            .await?;
        Ok(())
    })
    .await?;
    assert_eq!(hitung.total(), 3, "BEGIN dan COMMIT tidak dihitung, UPDATE dihitung");

    Ok(())
}

#[laravel::test]
async fn sukses_testing_hitung_query_membedakan_kueri_perbaris_dari_satu_kueri(
    _app: Application,
) -> laravel::Result<()> {
    const JUMLAH: usize = 5;

    for i in 0..JUMLAH {
        create!(User {
            name: "Uji Hitung",
            email: format!("hitung-{i}@example.com"),
            password: "rahasia",
        })
        .await?;
    }

    // Pola N+1: satu kueri untuk tiap baris, jadi jumlahnya naik mengikuti jumlah data.
    let hitung = hitung_query::mulai();
    let pengguna = User::all().await?;
    for user in &pengguna {
        User::find(user.id).await?;
    }
    assert_eq!(hitung.total(), 1 + JUMLAH);

    // Pemuatan sekaligus: jumlahnya tetap satu berapa pun barisnya.
    let hitung = hitung_query::mulai();
    assert_eq!(User::all().await?.len(), JUMLAH);
    assert_eq!(hitung.total(), 1);

    Ok(())
}
