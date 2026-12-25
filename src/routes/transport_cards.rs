use laravel::prelude::*;

use crate::http::handlers::transport_cards;

pub fn routes(route: &mut Router) {
    route.get("/transport-card", transport_cards::index);
    route.post("/transport-card", transport_cards::store);
    route.put("/transport-card/{transport_card}", transport_cards::update);
    route.delete("/transport-card/{transport_card}", transport_cards::destroy);
}
