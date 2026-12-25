use app::modules::home::handlers::sessions;
use app::shared::User;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn assert_protected_page(app: &Application, path: &str, component: &str) -> laravel::Result<()> {
    let user = create!(User::factory() {}).await?;

    app.get(path).await.assert_redirect_to_route(sessions::create, ());
    app.get(path)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component(component);

    Ok(())
}

#[laravel::test]
async fn the_dashboard_needs_a_login(app: Application) -> laravel::Result<()> {
    assert_protected_page(&app, "/", "Dashboard").await
}

#[laravel::test]
async fn accounts_payable_needs_a_login(app: Application) -> laravel::Result<()> {
    assert_protected_page(&app, "/accounts-payable", "AccountsPayable").await
}

#[laravel::test]
async fn the_transport_card_page_needs_a_login(app: Application) -> laravel::Result<()> {
    assert_protected_page(&app, "/transport-card", "TransportCard").await
}
