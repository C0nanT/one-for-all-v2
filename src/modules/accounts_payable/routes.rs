use laravel::prelude::*;

use crate::modules::accounts_payable::handlers::{accounts_payable, payable_account_notes, payable_account_payments};

pub fn routes(route: &mut Router) {
    route.get("/accounts-payable", accounts_payable::index);
    route.post("/accounts-payable", accounts_payable::store);
    route.put("/accounts-payable/{payable_account}", accounts_payable::update);
    route.delete("/accounts-payable/{payable_account}", accounts_payable::destroy);
    route.post(
        "/accounts-payable/{payable_account}/payments",
        payable_account_payments::store,
    );
    route
        .put(
            "/accounts-payable/{payable_account}/payments/{payable_account_payment}",
            payable_account_payments::update,
        )
        .scope_bindings();
    route
        .delete(
            "/accounts-payable/{payable_account}/payments/{payable_account_payment}",
            payable_account_payments::destroy,
        )
        .scope_bindings();
    route.post("/payable-account-notes", payable_account_notes::store);
    route.put(
        "/payable-account-notes/{payable_account_note}",
        payable_account_notes::update,
    );
    route.delete(
        "/payable-account-notes/{payable_account_note}",
        payable_account_notes::destroy,
    );
}
