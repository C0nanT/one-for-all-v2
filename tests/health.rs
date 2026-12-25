use laravel::testing::prelude::*;

#[laravel::test]
async fn the_health_check_answers_without_login(app: Application) {
    app.get("/up").await.assert_ok();
}
