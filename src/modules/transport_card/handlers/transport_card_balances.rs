use laravel::db;
use laravel::http::Response;
use laravel::model::row;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{Timestamp, Unit};
use serde::Serialize;
use serde_json::json;

use crate::modules::transport_card::models::{TransportCard, TransportCardBalance};
use crate::modules::transport_card::tacom::{Tacom, TacomError};
use crate::shared;

#[derive(Serialize)]
struct BalanceResponse {
    balance: Decimal,
    fetched_at: Timestamp,
    cached: bool,
    card_number: String,
    last_used_at: Option<String>,
    holder_name: Option<String>,
}

/// Answers with today's balance, asking Tacom only when there is none.
pub async fn show(card: TransportCard, tacom: Inject<Tacom>) -> laravel::Result<Response> {
    let saved = TransportCardBalance::query()
        .filter(TransportCardBalance::transport_card_id.eq(card.id))
        .filter(TransportCardBalance::day.eq(shared::today()?))
        .first()
        .await?;

    let Some(saved) = saved else {
        return fetch(&card, &tacom).await;
    };

    Ok(Json(BalanceResponse {
        balance: saved.balance,
        fetched_at: saved.fetched_at,
        cached: true,
        card_number: saved.card_number,
        last_used_at: saved.last_used_at,
        holder_name: saved.holder_name,
    })
    .into_response())
}

pub async fn update(card: TransportCard, tacom: Inject<Tacom>) -> laravel::Result<Response> {
    fetch(&card, &tacom).await
}

async fn fetch(card: &TransportCard, tacom: &Tacom) -> laravel::Result<Response> {
    let fetched = match tacom.balance(card).await {
        Ok(fetched) => fetched,
        Err(error) => return Ok(unavailable(error)),
    };

    let balance = BalanceResponse {
        balance: fetched.balance,
        // The column keeps microseconds, and the cached answer must be the same as this one.
        fetched_at: laravel::now().timestamp().round(Unit::Microsecond)?,
        cached: false,
        card_number: fetched.card_number,
        last_used_at: fetched.last_used_at,
        holder_name: fetched.holder_name,
    };
    save(card, &balance).await?;

    Ok(Json(balance).into_response())
}

async fn save(card: &TransportCard, balance: &BalanceResponse) -> laravel::Result<()> {
    let day = shared::today()?;

    db::transaction(async |_| {
        let current = TransportCard::query()
            .filter(TransportCard::id.eq(card.id))
            .lock_for_update()
            .first()
            .await?;

        // The card may have been edited or deleted while Tacom was answering...
        if current.is_none_or(|current| current.tacom_identity() != card.tacom_identity()) {
            return Ok(());
        }

        TransportCardBalance::upsert(
            row!([TransportCardBalance {
                transport_card_id: card.id,
                day: day,
                balance: balance.balance.clone(),
                card_number: balance.card_number.clone(),
                last_used_at: balance.last_used_at.clone(),
                holder_name: balance.holder_name.clone(),
                fetched_at: balance.fetched_at,
            }]),
            (TransportCardBalance::transport_card_id, TransportCardBalance::day),
            (
                TransportCardBalance::balance,
                TransportCardBalance::card_number,
                TransportCardBalance::last_used_at,
                TransportCardBalance::holder_name,
                TransportCardBalance::fetched_at,
            ),
        )
        .await?;

        Ok(())
    })
    .await
}

/// A returned error would show the step and the status to the operator in debug mode.
fn unavailable(error: TacomError) -> Response {
    let (status, message) = if error.is_timeout() {
        (
            StatusCode::GATEWAY_TIMEOUT,
            "The transport card service took too long to respond. Please try again later.",
        )
    } else {
        (
            StatusCode::BAD_GATEWAY,
            "Unable to fetch transport card balance. Please try again later.",
        )
    };

    laravel::report(error);

    (status, Json(json!({ "message": message }))).into_response()
}
