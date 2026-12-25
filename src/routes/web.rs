use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::modules::{accounts_payable, home, transport_card};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(home::guest_routes);

    route.middleware(home::notify_expired_session).group(|route| {
        route.middleware(Authenticate).group(|route| {
            home::routes(route);
            accounts_payable::routes(route);
            transport_card::routes(route);
        });
    });

    route.fallback(async || laravel::abort(404));
}
