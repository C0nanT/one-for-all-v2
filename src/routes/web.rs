use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{dashboard, sessions};
use crate::http::middleware::notify_expired_session;
use crate::routes::{accounts_payable, transport_cards};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(notify_expired_session).group(|route| {
        route.middleware(Authenticate).group(|route| {
            route.get("/", dashboard::show);
            route.post("/logout", sessions::destroy);
            accounts_payable::routes(route);
            transport_cards::routes(route);
        });
    });

    route.fallback(async || laravel::abort(404));
}
