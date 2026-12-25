use laravel::prelude::*;

use crate::http::handlers::{accounts_payable, payable_account_payments};

pub fn routes(route: &mut Router) {
    route.get("/accounts-payable", accounts_payable::index);
    route.post("/accounts-payable", accounts_payable::store);
    route.post(
        "/accounts-payable/{payable_account}/payments",
        payable_account_payments::store,
    );
}
