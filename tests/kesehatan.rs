use laravel::testing::prelude::*;

#[laravel::test]
async fn sukses_pemeriksaan_kesehatan(app: Application) {
    app.get("/up").await.assert_ok();
}
