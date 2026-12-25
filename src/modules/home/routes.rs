use laravel::prelude::*;

use crate::modules::home::handlers::{dashboard, sessions};

pub fn guest_routes(route: &mut Router) {
    route.get("/login", sessions::create);
    route.post("/login", sessions::store);
}

pub fn routes(route: &mut Router) {
    route.get("/", dashboard::show);
    route.post("/logout", sessions::destroy);
}
