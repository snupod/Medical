use app::modules::akses::User;
use app::testing::hitung_query;
use laravel::testing::prelude::*;

// Berkas ini sengaja hanya berisi satu test: kueri pertama di proses ini harus pasti berjalan
// sebelum pencatat dipasang. Di berkas dengan beberapa test paralel, urutannya tidak pasti.
#[laravel::test]
async fn sukses_testing_hitung_query_dipasang_setelah_kueri_berjalan(_app: Application) -> laravel::Result<()> {
    // Span kueri ini dibuang karena belum ada pencatat, dan bisa tercatat "mati" di tembolok tracing.
    User::find(1).await?;

    let hitung = hitung_query::mulai();
    User::find(1).await?;

    assert_eq!(hitung.total(), 1, "kueri setelah pencatat dipasang tetap terhitung");

    Ok(())
}
