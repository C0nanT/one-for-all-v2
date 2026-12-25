use laravel::testing::prelude::*;

#[laravel::test]
async fn a_missing_page_shows_the_error_page_without_technical_details(app: Application) {
    app.get("/does-not-exist")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("error", json!({ "status": 404, "message": "Not Found" }));
}
