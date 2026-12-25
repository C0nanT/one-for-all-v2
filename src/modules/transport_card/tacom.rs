use std::fmt;

use laravel::config::Section;
use laravel::container::singleton;
use laravel::crypt;
use laravel::http::StatusCode;
use laravel::http::client::{self, Error, PendingRequest, Response};
use laravel::numeric::Decimal;
use serde_json::{Value, json};

use crate::modules::transport_card::config::TacomConfig;
use crate::modules::transport_card::models::TransportCard;

pub struct Tacom {
    config: TacomConfig,
}

#[singleton]
async fn tacom(config: Section<TacomConfig>) -> laravel::Result<Tacom> {
    Ok(Tacom {
        config: (*config).clone(),
    })
}

pub struct TacomBalance {
    pub balance: Decimal,
    pub card_number: String,
    /// Passed on as Tacom sent it, since its format isn't documented.
    pub last_used_at: Option<String>,
    pub holder_name: Option<String>,
}

/// It is logged, so it never carries a client error, a response body, or any data of the card but its id.
#[derive(Debug, thiserror::Error)]
#[error(
    "Tacom balance of transport card {card_id} failed: step={step}, reason={reason}, status={}",
    .status.as_ref().map_or("none", StatusCode::as_str)
)]
pub struct TacomError {
    card_id: u64,
    step: Step,
    reason: Reason,
    status: Option<StatusCode>,
}

impl TacomError {
    pub(super) fn is_timeout(&self) -> bool {
        matches!(self.reason, Reason::Timeout)
    }
}

#[derive(Debug, Clone, Copy)]
enum Step {
    Decrypt,
    Login,
    Lookup,
}

impl fmt::Display for Step {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Decrypt => "decrypt",
            Self::Login => "login",
            Self::Lookup => "lookup",
        })
    }
}

#[derive(Debug, Clone, Copy)]
enum Reason {
    UnreadablePassword,
    Connection,
    Timeout,
    InvalidRequest,
    Refused,
    UnusableResponse,
}

impl fmt::Display for Reason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::UnreadablePassword => "unreadable password",
            Self::Connection => "connection failed",
            Self::Timeout => "timed out",
            Self::InvalidRequest => "invalid request",
            Self::Refused => "refused",
            Self::UnusableResponse => "unusable response",
        })
    }
}

impl Tacom {
    pub async fn balance(&self, card: &TransportCard) -> Result<TacomBalance, TacomError> {
        let password = crypt::decrypt_string(&card.password).map_err(|_| TacomError {
            card_id: card.id,
            step: Step::Decrypt,
            reason: Reason::UnreadablePassword,
            status: None,
        })?;
        let token = self.login(card, &password).await?;

        self.lookup(card, &token).await
    }

    async fn login(&self, card: &TransportCard, password: &str) -> Result<String, TacomError> {
        let request = self
            .request()
            .post("/authentication/v1/auth2/login")
            .json(json!({ "username": card.username, "password": password }));

        send(request, card.id, Step::Login, |body| {
            body["access_token"]
                .as_str()
                .filter(|token| !token.is_empty())
                .map(str::to_owned)
        })
        .await
    }

    async fn lookup(&self, card: &TransportCard, token: &str) -> Result<TacomBalance, TacomError> {
        let request = self
            .request()
            .get("/citsoa-recarga/v1/citsbe/recarga/solicitacaocarga/v2/findCartao/{card_number}/0/{cpf}")
            .url_parameters([("card_number", &card.card_number), ("cpf", &card.cpf)])
            .token(token);

        send(request, card.id, Step::Lookup, |body| {
            let balance = text(&body["saldo"])?.parse::<Decimal>().ok()?.round(2);
            // The most the stored balance can hold.
            if balance.abs() >= Decimal::from(100_000_000) {
                return None;
            }

            Some(TacomBalance {
                balance,
                card_number: text(&body["codExternoCartao"]).unwrap_or_else(|| card.card_number.clone()),
                last_used_at: text(&body["dataUsoCartao"]),
                holder_name: text(&body["dependenteTitular"]["dependente"]["nome"]),
            })
        })
        .await
    }

    fn request(&self) -> PendingRequest {
        // The card number and the CPF are part of the lookup's path...
        client::base_url(&self.config.base_url)
            .redact_url()
            .accept_json()
            .timeout(self.config.timeout)
    }
}

async fn send<T>(
    request: PendingRequest,
    card_id: u64,
    step: Step,
    read: impl FnOnce(&Value) -> Option<T>,
) -> Result<T, TacomError> {
    let failed = |reason, status| TacomError {
        card_id,
        step,
        reason,
        status,
    };

    let response: Response = request.await.map_err(|error| match error {
        Error::Connection(error) if error.is_timeout() => failed(Reason::Timeout, None),
        Error::Connection(_) => failed(Reason::Connection, None),
        _ => failed(Reason::InvalidRequest, None),
    })?;
    let status = Some(response.status());

    if !response.successful() {
        return Err(failed(Reason::Refused, status));
    }

    response
        .json::<Value>()
        .ok()
        .and_then(|body| read(&body))
        .ok_or_else(|| failed(Reason::UnusableResponse, status))
}

/// Tacom's contract isn't documented, so a field may be text or a number.
fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.trim().to_owned()).filter(|text| !text.is_empty()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}
