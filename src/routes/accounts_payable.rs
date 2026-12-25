use laravel::prelude::*;

use crate::http::handlers::accounts_payable;

pub fn routes(route: &mut Router) {
    route.get("/accounts-payable", accounts_payable::index);
    route.post("/accounts-payable", accounts_payable::store);
}
