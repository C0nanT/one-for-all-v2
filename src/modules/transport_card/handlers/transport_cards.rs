use laravel::crypt;
use laravel::db;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, Sometimes, ValidationRule};

use crate::modules::transport_card::models::{TransportCard, TransportCardBalance};
use crate::shared;

#[laravel::input(fills = TransportCard)]
#[validate(authenticated)]
pub struct StoreTransportCard {
    #[validate(required, max_length(80))]
    name: String,
    #[validate(max_length(500))]
    description: Option<String>,
    #[validate(required, max_length(255))]
    username: String,
    #[validate(required, max_length(255))]
    password: String,
    #[validate(required, Digits, max_length(50))]
    card_number: String,
    #[validate(required, Digits, max_length(14), label = "CPF")]
    cpf: String,
}

#[laravel::input(fills = TransportCard)]
#[validate(authenticated)]
pub struct UpdateTransportCard {
    #[validate(required, max_length(80))]
    name: Sometimes<String>,
    #[validate(max_length(500))]
    description: Sometimes<Option<String>>,
    #[validate(required, max_length(255))]
    username: Sometimes<String>,
    #[validate(required, max_length(255))]
    password: Sometimes<String>,
    #[validate(required, Digits, max_length(50))]
    card_number: Sometimes<String>,
    #[validate(required, Digits, max_length(14), label = "CPF")]
    cpf: Sometimes<String>,
}

/// Text, since a card number and a CPF may start with zeros.
struct Digits;

impl ValidationRule for Digits {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(text) if text.bytes().all(|byte| byte.is_ascii_digit()) => Ok(()),
            _ => Err(field.reject("The :attribute field must contain only digits.")),
        }
    }
}

pub async fn index() -> laravel::Result<Page> {
    head::merge(Head::new().title("Transport card"));

    let cards = TransportCard::query()
        .order_by(TransportCard::name)
        .order_by(TransportCard::id)
        .get()
        .await?;

    Ok(inertia::render("TransportCard", props! { cards }))
}

pub async fn store(Valid(mut input): Valid<StoreTransportCard>) -> laravel::Result<Redirect> {
    input.password = crypt::encrypt_string(&input.password)?;

    create!(TransportCard { ..input }).await?;

    inertia::flash("success", "Transport card added.")?;

    Ok(redirect!(index))
}

pub async fn update(
    mut card: TransportCard,
    Valid(mut input): Valid<UpdateTransportCard>,
) -> laravel::Result<Redirect> {
    if let Sometimes::Present(password) = &mut input.password {
        *password = crypt::encrypt_string(&*password)?;
    }

    let today = shared::today()?;

    db::transaction(async |_| {
        let previous = card.clone();

        update!(card { ..input }).await?;

        if card.tacom_identity() != previous.tacom_identity() {
            TransportCardBalance::query()
                .filter(TransportCardBalance::transport_card_id.eq(card.id))
                .filter(TransportCardBalance::day.eq(today))
                .delete()
                .await?;
        }

        Ok(())
    })
    .await?;

    inertia::flash("success", "Transport card saved.")?;

    Ok(redirect!(index))
}

pub async fn destroy(card: TransportCard) -> laravel::Result<Redirect> {
    card.delete().await?;

    inertia::flash("success", "Transport card deleted.")?;

    Ok(redirect!(index))
}
