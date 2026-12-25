use laravel::http::Response;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::json;

use crate::models::TransportCard;
use crate::services::tacom::{Tacom, TacomError};

#[derive(Serialize)]
struct TransportCardBalance {
    balance: Decimal,
    fetched_at: Timestamp,
    card_number: String,
    last_used_at: Option<String>,
    holder_name: Option<String>,
}

pub async fn show(card: TransportCard, tacom: Inject<Tacom>) -> Response {
    match tacom.balance(&card).await {
        Ok(balance) => Json(TransportCardBalance {
            balance: balance.balance,
            fetched_at: laravel::now().timestamp(),
            card_number: balance.card_number,
            last_used_at: balance.last_used_at,
            holder_name: balance.holder_name,
        })
        .into_response(),
        Err(error) => unavailable(error),
    }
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
