use app::modules::home::handlers::sessions;
use app::modules::transport_card::handlers::transport_cards;
use app::modules::transport_card::models::TransportCard;
use app::shared::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{crypt, db};

async fn operator() -> laravel::Result<User> {
    create!(User::factory() {}).await
}

fn valid_card() -> serde_json::Value {
    json!({
        "name": "Cartão da Fulana",
        "description": "Linha 10",
        "username": "fulana",
        "password": "senha-ficticia",
        "card_number": "0012345678",
        "cpf": "00000000191",
    })
}

fn valid_card_with(field: &str, value: serde_json::Value) -> serde_json::Value {
    let mut card = valid_card();
    card[field] = value;
    card
}

#[laravel::test]
async fn an_operator_registers_a_card(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    app.post("/transport-card")
        .acting_as(&user)
        .from("/transport-card")
        .form([
            ("name", "Cartão da Fulana"),
            ("description", "Linha 10"),
            ("username", "fulana"),
            ("password", "senha-ficticia"),
            ("card_number", " 0012345678 "),
            ("cpf", " 00000000191 "),
        ])
        .await
        .assert_redirect_to_route(transport_cards::index, ());

    app.get("/transport-card")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("TransportCard")
        .has_count("cards", 1)
        .equals("cards.0.name", "Cartão da Fulana")
        .equals("cards.0.description", "Linha 10")
        .equals("cards.0.username", "fulana")
        .equals("cards.0.card_number", "0012345678")
        .equals("cards.0.cpf", "00000000191");

    Ok(())
}

#[laravel::test]
async fn the_description_is_optional_and_repeated_cards_are_accepted(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    for _ in 0..2 {
        app.post("/transport-card")
            .acting_as(&user)
            .json(valid_card_with("description", json!("")))
            .await
            .assert_valid(&[]);
    }

    app.assert_database_count("transport_cards", 2).await;
    app.assert_database_missing("transport_cards", json!({ "description": "" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn cards_are_listed_by_name(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    for name in ["Cartão C", "Cartão A", "Cartão B"] {
        create!(TransportCard::factory() { name: name }).await?;
    }

    app.get("/transport-card")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("cards.0.name", "Cartão A")
        .equals("cards.1.name", "Cartão B")
        .equals("cards.2.name", "Cartão C");

    Ok(())
}

#[laravel::test]
async fn every_field_but_the_description_is_required(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    app.post("/transport-card")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_status(422)
        .assert_invalid(&["name", "username", "password", "card_number", "cpf"])
        .assert_valid(&["description"]);

    app.assert_database_empty("transport_cards").await;

    Ok(())
}

#[laravel::test]
async fn fields_have_a_maximum_length(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let limits = [
        ("name", "a", 80),
        ("description", "a", 500),
        ("username", "a", 255),
        ("password", "a", 255),
        ("card_number", "1", 50),
        ("cpf", "1", 14),
    ];

    for (field, character, limit) in limits {
        app.post("/transport-card")
            .acting_as(&user)
            .json(valid_card_with(field, json!(character.repeat(limit + 1))))
            .await
            .assert_status(422)
            .assert_invalid(&[field]);

        app.post("/transport-card")
            .acting_as(&user)
            .json(valid_card_with(field, json!(character.repeat(limit))))
            .await
            .assert_valid(&[]);
    }

    Ok(())
}

#[laravel::test]
async fn the_card_number_and_the_cpf_accept_only_digits(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {}).await?;

    for (field, value) in [
        ("card_number", "12.34-5"),
        ("card_number", "12 34"),
        ("cpf", "000.000.001-91"),
        ("cpf", "٠٠٠٠٠٠٠٠١٩١"),
    ] {
        app.post("/transport-card")
            .acting_as(&user)
            .json(valid_card_with(field, json!(value)))
            .await
            .assert_status(422)
            .assert_invalid_messages(&[(field, "only digits")]);

        app.put(format!("/transport-card/{}", card.id))
            .acting_as(&user)
            .json(json!({ field: value }))
            .await
            .assert_status(422)
            .assert_invalid_messages(&[(field, "only digits")]);
    }

    Ok(())
}

#[laravel::test]
async fn the_password_is_stored_encrypted_and_untrimmed(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    app.post("/transport-card")
        .acting_as(&user)
        .json(valid_card_with("password", json!("  senha-ficticia  ")))
        .await
        .assert_valid(&[]);

    let card = TransportCard::query().first_or_fail().await?;
    assert!(!card.password.contains("senha-ficticia"));
    assert_eq!(crypt::decrypt_string(&card.password)?, "  senha-ficticia  ");

    Ok(())
}

#[laravel::test]
async fn no_response_contains_the_password(app: Application) -> laravel::Result<()> {
    let user = operator().await?;

    app.post("/transport-card")
        .acting_as(&user)
        .from("/transport-card")
        .json(valid_card())
        .await
        .assert_dont_see("senha-ficticia");
    let card = TransportCard::query().first_or_fail().await?;

    let page = app.get("/transport-card").acting_as(&user).await;
    page.assert_ok()
        .assert_dont_see("senha-ficticia")
        .assert_dont_see(&card.password);
    page.assert_inertia().missing("cards.0.password");

    app.put(format!("/transport-card/{}", card.id))
        .acting_as(&user)
        .from("/transport-card")
        .form([("name", ""), ("password", "outra-senha")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_dont_see("outra-senha")
        .assert_dont_see(&card.password);

    Ok(())
}

#[laravel::test]
async fn editing_changes_only_the_fields_sent(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {
        description: "Linha 10",
        username: "fulana",
        card_number: "0012345678",
        cpf: "00000000191",
    })
    .await?;

    app.put(format!("/transport-card/{}", card.id))
        .acting_as(&user)
        .form([("name", "Cartão novo"), ("card_number", "0087654321")])
        .await
        .assert_redirect_to_route(transport_cards::index, ());

    app.assert_database_has(
        "transport_cards",
        json!({
            "id": card.id,
            "name": "Cartão novo",
            "description": "Linha 10",
            "username": "fulana",
            "password": card.password,
            "card_number": "0087654321",
            "cpf": "00000000191",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn editing_can_clear_the_description(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() { description: "Linha 10" }).await?;

    app.put(format!("/transport-card/{}", card.id))
        .acting_as(&user)
        .form([("description", "")])
        .await
        .assert_valid(&[]);

    app.assert_database_has("transport_cards", json!({ "id": card.id, "description": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn an_empty_password_is_refused_when_editing(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {}).await?;

    for password in [json!(""), json!(null)] {
        app.put(format!("/transport-card/{}", card.id))
            .acting_as(&user)
            .json(json!({ "password": password }))
            .await
            .assert_status(422)
            .assert_invalid(&["password"]);
    }

    app.assert_database_has("transport_cards", json!({ "id": card.id, "password": card.password }))
        .await;

    Ok(())
}

#[laravel::test]
async fn a_card_with_an_unreadable_password_is_listed_and_can_be_fixed(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {}).await?;
    db::query!("UPDATE transport_cards SET password = 'ilegivel' WHERE id = {card.id}")
        .update()
        .await?;

    app.get("/transport-card")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("cards", 1);

    app.put(format!("/transport-card/{}", card.id))
        .acting_as(&user)
        .form([("password", " senha-nova ")])
        .await
        .assert_valid(&[]);

    let card = TransportCard::find_or_fail(card.id).await?;
    assert_eq!(crypt::decrypt_string(&card.password)?, " senha-nova ");

    Ok(())
}

#[laravel::test]
async fn deleting_a_card_is_permanent(app: Application) -> laravel::Result<()> {
    let user = operator().await?;
    let card = create!(TransportCard::factory() {}).await?;
    let kept = create!(TransportCard::factory() {}).await?;
    let path = format!("/transport-card/{}", card.id);

    app.delete(&path)
        .acting_as(&user)
        .await
        .assert_redirect_to_route(transport_cards::index, ());

    app.assert_database_missing("transport_cards", json!({ "id": card.id }))
        .await;
    app.assert_database_has("transport_cards", json!({ "id": kept.id }))
        .await;
    app.delete(&path).acting_as(&user).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_change_cards(app: Application) -> laravel::Result<()> {
    let card = create!(TransportCard::factory() {}).await?;
    let path = format!("/transport-card/{}", card.id);

    for request in [app.post("/transport-card"), app.put(&path), app.delete(&path)] {
        request.await.assert_redirect_to_route(sessions::create, ());
    }

    app.assert_database_count("transport_cards", 1).await;

    Ok(())
}
