use laravel::prelude::*;

use crate::http::handlers::transport_cards;

pub fn routes(route: &mut Router) {
    route.get("/transport-card", transport_cards::index);
}
