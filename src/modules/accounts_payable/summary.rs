use laravel::numeric::Decimal;
use serde::Serialize;
use std::collections::HashMap;

use crate::modules::accounts_payable::models::PayableAccountPayment;

/// What the month cost and who paid it.
#[derive(Serialize)]
pub(super) struct Summary {
    total: Decimal,
    payers: Vec<PayerShare>,
}

#[derive(Serialize)]
struct PayerShare {
    id: u64,
    name: String,
    amount: Decimal,
    /// Of what was paid by someone, with one decimal place.
    percentage: Decimal,
}

impl Summary {
    pub(super) fn new<'a>(payments: impl IntoIterator<Item = &'a PayableAccountPayment>) -> Self {
        let mut total = Decimal::from(0);
        let mut by_payer: HashMap<u64, (&str, Decimal)> = HashMap::new();

        for payment in payments {
            total = &total + &payment.amount;

            if let Some(payer) = payment.payer.as_ref() {
                let (_, amount) = by_payer.entry(payer.id).or_insert((&payer.name, Decimal::from(0)));
                *amount = &*amount + &payment.amount;
            }
        }

        let paid_by_someone: Decimal = by_payer.values().map(|(_, amount)| amount).sum();
        let percentage = |amount: &Decimal| {
            if paid_by_someone.is_zero() {
                Decimal::from(0)
            } else {
                &(amount * &Decimal::from(100)) / &paid_by_someone
            }
        };

        let mut payers: Vec<PayerShare> = by_payer
            .into_iter()
            .map(|(id, (name, amount))| PayerShare {
                id,
                name: name.to_owned(),
                percentage: percentage(&amount).round(1).with_scale(1),
                amount: amount.with_scale(2),
            })
            .collect();
        payers.sort_by(|a, b| {
            b.amount
                .cmp(&a.amount)
                .then_with(|| a.name.cmp(&b.name))
                .then(a.id.cmp(&b.id))
        });

        Self {
            total: total.with_scale(2),
            payers,
        }
    }
}
