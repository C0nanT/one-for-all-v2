use app::modules::home::handlers::{dashboard, sessions};
use app::shared::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};

// Hashes of "secret-password" made outside this application: PHP's `password_hash` and `crypt`...
const V1_HASH: &str = "$2y$04$a00sXhTyLarJluVqJv6oIe39zZcRUDrmRAo3aeIuOn4SVlee0IjP2";
const PGCRYPTO_HASH: &str = "$2a$04$abcdefghijklmnopqrstuuq8DwlpszTVmH1ckl/VPV38Vwtq3col2";

fn app_with_stored_sessions() -> Application {
    app::testing::configure()
        .with_envs([("SESSION_DRIVER", "database"), ("SESSION_LIFETIME", "")])
        .create()
}

fn app_over_https() -> Application {
    app::testing::configure()
        .with_envs([("APP_URL", "https://one-for-all.test"), ("SESSION_SECURE_COOKIE", "")])
        .create()
}

async fn operator() -> laravel::Result<User> {
    create!(User::factory() {
        email: "operator@example.com",
        password: "secret-password",
    })
    .await
}

fn log_in(app: &Application, password: &str) -> TestRequest {
    app.post("/login")
        .from("/login")
        .form([("email", "operator@example.com"), ("password", password)])
}

fn session_id(response: &TestResponse) -> String {
    response
        .cookie(&laravel::config().session.cookie)
        .expect("the response sets the session cookie")
}

fn session_cookie_header(response: &TestResponse) -> String {
    let name = format!("{}=", laravel::config().session.cookie);

    response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|cookie| cookie.to_str().ok())
        .find(|cookie| cookie.starts_with(&name))
        .expect("the response sets the session cookie")
        .to_owned()
}

#[laravel::test]
async fn logging_in_leads_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    let response = log_in(&app, "secret-password").await;

    response
        .assert_redirect_to_route(dashboard::show, ())
        .assert_authenticated_as(&user);

    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard");

    Ok(())
}

#[laravel::test]
async fn logging_in_returns_to_the_requested_page(app: Application) -> laravel::Result<()> {
    operator().await?;

    let guest = app.get("/?month=2026-01").await;
    guest.assert_redirect_to_route(sessions::create, ());

    log_in(&app, "secret-password")
        .with_cookies_from(&guest)
        .await
        .assert_redirect_to("/?month=2026-01");

    Ok(())
}

#[laravel::test]
async fn an_unknown_email_and_a_wrong_password_give_the_same_error(app: Application) -> laravel::Result<()> {
    operator().await?;

    let wrong_password = log_in(&app, "wrong-password").await;
    let unknown_email = app
        .post("/login")
        .from("/login")
        .form([("email", "nobody@example.com"), ("password", "secret-password")])
        .await;

    for response in [&wrong_password, &unknown_email] {
        response.assert_redirect_back_with_errors(&["email"]).assert_guest();
    }
    assert_eq!(wrong_password.session("errors"), unknown_email.session("errors"));

    Ok(())
}

#[laravel::test]
async fn logging_in_needs_a_valid_email_and_a_password(app: Application) {
    app.post("/login")
        .from("/login")
        .form([("email", "operator"), ("password", "")])
        .await
        .assert_redirect_back_with_errors(&["email", "password"])
        .assert_guest();
}

#[laravel::test]
async fn the_sixth_attempt_in_a_minute_is_blocked_for_that_email_and_origin(app: Application) -> laravel::Result<()> {
    app.freeze_time();
    let user = operator().await?;

    for _ in 0..5 {
        log_in(&app, "wrong-password").await.assert_guest();
    }

    log_in(&app, "secret-password")
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "Too many login attempts. Please try again in 12 seconds.")])
        .assert_guest();

    log_in(&app, "secret-password")
        .with_ip([203, 0, 113, 7])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_created_by_sql_can_log_in(app: Application) -> laravel::Result<()> {
    for (email, hash) in [("v1@example.com", V1_HASH), ("pgcrypto@example.com", PGCRYPTO_HASH)] {
        db::query!(
            "INSERT INTO users (name, email, password, created_at, updated_at)
             VALUES ('Fulano de Tal', {email}, {hash}, now(), now())"
        )
        .insert()
        .await?;

        app.post("/login")
            .form([("email", email), ("password", "secret-password")])
            .await
            .assert_redirect_to_route(dashboard::show, ())
            .assert_authenticated();
    }

    Ok(())
}

#[laravel::test(app = app_with_stored_sessions)]
async fn a_session_lasts_thirty_days_without_use(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    let login = log_in(&app, "secret-password").await;
    let id = session_id(&login);
    app.assert_database_has("sessions", json!({ "id": id, "user_id": user.id }))
        .await;

    let cookie = laravel::config().session.cookie.clone();

    for _ in 0..2 {
        app.travel(29.days());
        app.get("/").cookie(&cookie, &id).await.assert_ok();
    }

    app.travel(31.days());
    app.get("/")
        .cookie(&cookie, &id)
        .await
        .assert_redirect_to_route(sessions::create, ());

    Ok(())
}

#[laravel::test(app = app_over_https)]
async fn the_session_cookie_is_protected_over_https(app: Application) -> laravel::Result<()> {
    operator().await?;

    let response = log_in(&app, "secret-password").await;

    let cookie = session_cookie_header(&response);
    for attribute in ["; HttpOnly", "; SameSite=Lax", "; Secure"] {
        assert!(cookie.contains(attribute), "`{attribute}` is missing");
    }

    let remembers = response
        .headers()
        .get_all("set-cookie")
        .iter()
        .any(|cookie| cookie.as_bytes().starts_with(b"remember"));
    assert!(!remembers, "the login sets a remember cookie");

    Ok(())
}

#[laravel::test(app = app_with_stored_sessions)]
async fn logging_out_ends_only_the_current_session(app: Application) -> laravel::Result<()> {
    operator().await?;

    let phone = log_in(&app, "secret-password").await;
    let computer = log_in(&app, "secret-password").await;

    app.post("/logout")
        .with_cookies_from(&phone)
        .await
        .assert_redirect_to_route(sessions::create, ())
        .assert_guest();

    app.assert_database_missing("sessions", json!({ "id": session_id(&phone) }))
        .await;
    app.get("/")
        .with_cookies_from(&phone)
        .await
        .assert_redirect_to_route(sessions::create, ());
    app.get("/").with_cookies_from(&computer).await.assert_ok();

    Ok(())
}

#[laravel::test(app = app_with_stored_sessions)]
async fn changing_the_password_by_sql_ends_the_sessions_of_that_user(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let other = create!(User::factory() { password: "secret-password" }).await?;

    let session = log_in(&app, "secret-password").await;
    let other_session = app
        .post("/login")
        .form([("email", other.email.as_str()), ("password", "secret-password")])
        .await;
    app.get("/").with_cookies_from(&session).await.assert_ok();

    db::query!("UPDATE users SET password = {V1_HASH}, updated_at = now() WHERE id = {user.id}")
        .update()
        .await?;

    app.get("/")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to_route(sessions::create, ());
    app.get("/").with_cookies_from(&other_session).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/").await.assert_redirect_to_route(sessions::create, ());
    app.post("/logout").await.assert_redirect_to_route(sessions::create, ());
    app.get("/")
        .header("accept", "application/json")
        .await
        .assert_unauthorized();

    app.get("/login").await.assert_ok().assert_inertia().component("Login");
}

#[laravel::test]
async fn logged_in_users_are_sent_from_the_login_page_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to_route(dashboard::show, ());

    Ok(())
}

#[laravel::test]
async fn a_change_without_a_csrf_token_is_refused(app: Application) -> laravel::Result<()> {
    operator().await?;
    let session = log_in(&app, "secret-password").await;

    // The test client passes the origin check as a same-origin browser, unless the header says otherwise...
    app.post("/logout")
        .with_cookies_from(&session)
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_forbidden()
        .assert_header("x-csrf-error", "token-mismatch");

    app.get("/").with_cookies_from(&session).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn there_is_no_registration(app: Application) {
    for path in ["/register", "/sign-up", "/users"] {
        app.get(path).await.assert_not_found();
        app.post(path)
            .form([("email", "new@example.com"), ("password", "secret-password")])
            .await
            .assert_not_found();
    }
}

#[laravel::test]
async fn pages_never_receive_a_password_or_its_hash(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    let failed = log_in(&app, "typed-password").follow_redirects().await;
    failed.assert_ok().assert_dont_see("typed-password");

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_dont_see(user.password.as_str());

    Ok(())
}
