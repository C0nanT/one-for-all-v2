use app::modules::home::handlers::sessions;
use app::shared::User;
use laravel::model::create;
use laravel::testing::prelude::*;

const NOTICE: &str = "Your session has expired. Please try again.";

#[laravel::test]
async fn an_action_after_the_session_expired_says_so_on_the_login_page(app: Application) {
    let action = app.post("/logout").header("x-inertia", "true").await;

    action.assert_status(303).assert_redirect_to_route(sessions::create, ());

    app.get("/login")
        .with_cookies_from(&action)
        .await
        .assert_inertia()
        .flash("error", NOTICE);
}

#[laravel::test]
async fn an_action_with_an_expired_token_says_so_on_the_page_it_came_from(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {}).await?;

    let action = app
        .post("/logout")
        .acting_as(&user)
        .from("/accounts-payable")
        .header("sec-fetch-site", "cross-site")
        .header("x-inertia", "true")
        .await;

    action.assert_status(303).assert_redirect_to("/accounts-payable");

    app.get("/accounts-payable")
        .acting_as(&user)
        .with_cookies_from(&action)
        .await
        .assert_inertia()
        .flash("error", NOTICE);

    Ok(())
}

#[laravel::test]
async fn the_expired_token_notice_reaches_the_login_page_when_the_session_is_gone(app: Application) {
    let action = app
        .post("/logout")
        .from("/accounts-payable")
        .header("sec-fetch-site", "cross-site")
        .header("x-inertia", "true")
        .await;

    let page = app.get("/accounts-payable").with_cookies_from(&action).await;
    page.assert_redirect_to_route(sessions::create, ());

    app.get("/login")
        .with_cookies_from(&page)
        .await
        .assert_inertia()
        .flash("error", NOTICE);
}

#[laravel::test]
async fn opening_a_page_without_a_session_shows_no_notice(app: Application) {
    let page = app.get("/accounts-payable").await;
    page.assert_redirect_to_route(sessions::create, ());

    app.get("/login")
        .with_cookies_from(&page)
        .await
        .assert_inertia()
        .missing_flash("error");
}
