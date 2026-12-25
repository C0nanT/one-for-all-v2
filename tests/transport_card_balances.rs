use std::io;
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use app::http::handlers::sessions;
use app::models::{TransportCard, User};
use app::services::tacom::TacomError;
use laravel::http::client::{self, FakeHandler, HttpFake};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{crypt, db};
use tracing_subscriber::fmt::format::FmtSpan;

const UNAVAILABLE: &str = "Unable to fetch transport card balance. Please try again later.";
const TOO_SLOW: &str = "The transport card service took too long to respond. Please try again later.";

async fn operator() -> laravel::Result<User> {
    create!(User::factory() {}).await
}

fn balance_path(card: &TransportCard) -> String {
    format!("/transport-card/{}/balance", card.id)
}

fn tacom_answering(card: impl Into<FakeHandler>) -> HttpFake {
    client::fake()
        .with("*/auth2/login", json!({ "access_token": "token-ficticio" }))
        .with("*/findCartao/*", card)
        .prevent_stray_requests()
}

async fn make_password_unreadable(card: &TransportCard) -> laravel::Result<()> {
    db::query!("UPDATE transport_cards SET password = 'ilegivel' WHERE id = {card.id}")
        .update()
        .await?;

    Ok(())
}

#[laravel::test]
async fn an_operator_sees_the_balance_of_a_card(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {}).await?;
    let _tacom = tacom_answering(json!({
        "saldo": 25.5,
        "codExternoCartao": "0099887766",
        "dataUsoCartao": "24/12/2026 08:15",
        "dependenteTitular": { "dependente": { "nome": "Fulana de Tal" } },
    }));

    app.get(balance_path(&card))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json(json!({
            "balance": "25.50",
            "card_number": "0099887766",
            "last_used_at": "24/12/2026 08:15",
            "holder_name": "Fulana de Tal",
        }))
        .assert_json_path_where("fetched_at", |fetched_at: String| !fetched_at.is_empty());

    Ok(())
}

fn custom_tacom() -> Application {
    app::testing::configure()
        .with_env("TACOM_BASE_URL", "https://tacom.example")
        .create()
}

#[laravel::test(app = custom_tacom)]
async fn tacom_receives_the_original_credentials_and_the_leading_zeros(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {
        username: "fulana",
        password: crypt::encrypt_string("  senha-ficticia  ")?,
        card_number: "0012345678",
        cpf: "00000000191",
    })
    .await?;
    let tacom = tacom_answering(json!({ "saldo": 10 }));

    app.get(balance_path(&card)).acting_as(&user).await.assert_ok();

    tacom
        .assert_sent_count(2)
        .assert_sent(|request| {
            request.method() == "POST"
                && request.url() == "https://tacom.example/authentication/v1/auth2/login"
                && request.data() == json!({ "username": "fulana", "password": "  senha-ficticia  " })
        })
        .assert_sent(|request| {
            request.method() == "GET"
                && request.url()
                    == "https://tacom.example/citsoa-recarga/v1/citsbe/recarga/solicitacaocarga/v2/findCartao/0012345678/0/00000000191"
                && request.has_header("authorization", "Bearer token-ficticio")
        });

    Ok(())
}

fn default_tacom() -> Application {
    app::testing::configure().with_env("TACOM_BASE_URL", "").create()
}

#[laravel::test(app = default_tacom)]
async fn the_base_url_has_a_default(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {}).await?;
    let tacom = tacom_answering(json!({ "saldo": 10 }));

    app.get(balance_path(&card)).acting_as(&user).await.assert_ok();

    tacom.assert_sent(|request| request.url() == "https://api.tacom.srv.br/authentication/v1/auth2/login");

    Ok(())
}

#[laravel::test]
async fn the_balance_may_be_a_number_or_text(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {}).await?;

    for (sent, expected) in [
        (json!(19.99), "19.99"),
        (json!("7.3"), "7.30"),
        (json!(0), "0.00"),
        (json!(-4.5), "-4.50"),
    ] {
        let _tacom = tacom_answering(json!({ "saldo": sent }));

        app.get(balance_path(&card))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_json_path("balance", expected);
    }

    Ok(())
}

#[laravel::test]
async fn fields_missing_from_tacom_have_fallbacks(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() { card_number: "0012345678" }).await?;

    for answer in [
        json!({ "saldo": 10 }),
        json!({ "saldo": 10, "codExternoCartao": null, "dataUsoCartao": null, "dependenteTitular": null }),
        json!({ "saldo": 10, "dependenteTitular": { "dependente": null } }),
    ] {
        let _tacom = tacom_answering(answer);

        app.get(balance_path(&card))
            .acting_as(&user)
            .await
            .assert_ok()
            .assert_json_path("card_number", "0012345678")
            .assert_json_path("last_used_at", json!(null))
            .assert_json_path("holder_name", json!(null));
    }

    Ok(())
}

#[laravel::test]
async fn a_failed_login_is_a_bad_gateway(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {}).await?;
    let logins: [(FakeHandler, &str); 6] = [
        (401.into(), "step=login, reason=refused, status=401"),
        (json!({}).into(), "step=login, reason=unusable response, status=200"),
        (
            json!({ "access_token": "" }).into(),
            "step=login, reason=unusable response, status=200",
        ),
        (
            json!({ "access_token": 123 }).into(),
            "step=login, reason=unusable response, status=200",
        ),
        ("<html>".into(), "step=login, reason=unusable response, status=200"),
        (
            client::failed_connection(),
            "step=login, reason=connection failed, status=none",
        ),
    ];

    for (login, logged) in logins {
        let tacom = client::fake().with("*/auth2/login", login).prevent_stray_requests();

        assert_unavailable(&app, &user, &card, logged).await;
        tacom.assert_sent_count(1);
    }

    Ok(())
}

#[laravel::test]
async fn a_failed_lookup_is_a_bad_gateway(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {}).await?;
    let lookups: [(FakeHandler, &str); 6] = [
        (500.into(), "step=lookup, reason=refused, status=500"),
        (json!({}).into(), "step=lookup, reason=unusable response, status=200"),
        (
            json!({ "saldo": null }).into(),
            "step=lookup, reason=unusable response, status=200",
        ),
        (
            json!({ "saldo": "indisponível" }).into(),
            "step=lookup, reason=unusable response, status=200",
        ),
        (
            json!({ "saldo": true }).into(),
            "step=lookup, reason=unusable response, status=200",
        ),
        (
            client::failed_connection(),
            "step=lookup, reason=connection failed, status=none",
        ),
    ];

    for (lookup, logged) in lookups {
        let _tacom = tacom_answering(lookup);

        assert_unavailable(&app, &user, &card, logged).await;
    }

    Ok(())
}

/// The body is generic, and the card's id, the step, and the status are only logged.
async fn assert_unavailable(app: &Application, user: &User, card: &TransportCard, logged: &str) {
    let log = Log::default();
    let recording = log.record();
    let response = app.get(balance_path(card)).acting_as(user).await;
    drop(recording);

    response
        .assert_status(502)
        .assert_exact_json(json!({ "message": UNAVAILABLE }))
        .assert_reported::<TacomError>();

    let log = log.text();
    let expected = format!("transport card {} failed: {logged}", card.id);
    assert!(log.contains(&expected), "expected `{expected}` in the log:\n{log}");
}

#[laravel::test]
async fn an_unreadable_password_fails_only_its_own_card(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let unreadable = create!(TransportCard::factory() {}).await?;
    let readable = create!(TransportCard::factory() {}).await?;
    make_password_unreadable(&unreadable).await?;
    let tacom = tacom_answering(json!({ "saldo": 10 }));

    assert_unavailable(
        &app,
        &user,
        &unreadable,
        "step=decrypt, reason=unreadable password, status=none",
    )
    .await;
    tacom.assert_nothing_sent();

    app.get(balance_path(&readable))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("balance", "10.00");

    Ok(())
}

/// The HTTP fake can't time out, so Tacom is a local port that accepts connections and never answers.
fn unresponsive_tacom() -> Application {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a local port is free");
    let address = listener.local_addr().expect("the listener has an address");
    // Dropping the listener would refuse the connection...
    std::mem::forget(listener);

    app::testing::configure()
        .with_env("TACOM_BASE_URL", format!("http://{address}"))
        .with_env("TACOM_TIMEOUT", "1")
        .create()
}

#[laravel::test(app = unresponsive_tacom)]
async fn a_slow_tacom_is_a_gateway_timeout(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {}).await?;

    app.get(balance_path(&card))
        .acting_as(&user)
        .await
        .assert_status(504)
        .assert_exact_json(json!({ "message": TOO_SLOW }))
        .assert_reported::<TacomError>();

    Ok(())
}

#[laravel::test]
async fn logs_and_traces_have_no_personal_data(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {
        username: "fulana",
        password: crypt::encrypt_string("senha-ficticia")?,
        card_number: "0012345678",
        cpf: "00000000191",
    })
    .await?;
    let answers: [FakeHandler; 4] = [
        json!({ "saldo": 10 }).into(),
        client::response()
            .status(500)
            .json(json!({ "erro": "0012345678 00000000191" }))
            .into(),
        json!({ "erro": "0012345678 00000000191" }).into(),
        client::failed_connection(),
    ];

    for answer in answers {
        let _tacom = tacom_answering(answer);
        let log = Log::default();
        let recording = log.record();
        let response = app.get(balance_path(&card)).acting_as(&user).await;
        drop(recording);

        let log = log.text();
        assert!(log.contains("http_client"), "expected the calls to be traced:\n{log}");
        for secret in ["senha-ficticia", "token-ficticio", "00000000191", "0012345678"] {
            assert!(!log.contains(secret), "found `{secret}` in the log:\n{log}");
        }
        if response.status() != 200 {
            response.assert_dont_see("00000000191").assert_dont_see("0012345678");
        }
    }

    Ok(())
}

#[laravel::test]
async fn the_page_opens_without_calling_tacom(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    create!(TransportCard::factory() {}).await?;
    let tacom = client::fake().prevent_stray_requests();

    app.get("/transport-card").acting_as(&user).await.assert_ok();

    tacom.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn a_missing_card_has_no_balance(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {}).await?;
    card.clone().delete().await?;
    let tacom = client::fake().prevent_stray_requests();

    app.get(balance_path(&card))
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_not_found();

    tacom.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_see_balances(app: Application) -> laravel::Result<()> {
    let card = create!(TransportCard::factory() {}).await?;
    let tacom = client::fake().prevent_stray_requests();

    app.get(balance_path(&card))
        .header("accept", "application/json")
        .await
        .assert_unauthorized()
        .assert_json_path_where("message", |message: String| !message.is_empty());
    app.get("/transport-card")
        .await
        .assert_redirect_to_route(sessions::create, ());

    tacom.assert_nothing_sent();

    Ok(())
}

/// Everything logged and traced on this thread, at every level.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Log {
    #[must_use]
    fn record(&self) -> tracing::subscriber::DefaultGuard {
        let log = self.clone();

        tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_max_level(tracing::Level::TRACE)
                .with_span_events(FmtSpan::FULL)
                .with_ansi(false)
                .with_writer(move || log.clone())
                .finish(),
        )
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().expect("the log isn't poisoned")).into_owned()
    }
}

impl io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("the log isn't poisoned").extend_from_slice(bytes);

        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
