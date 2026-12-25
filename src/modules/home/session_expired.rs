use laravel::http::{Next, Request, Response, middleware};
use laravel::inertia;
use laravel::prelude::*;

use crate::modules::home::handlers::sessions;
use crate::shared::User;

const NOTICE: &str = "Your session has expired. Please try again.";
const EXPIRED_TOKEN: &str = "expired_token";

/// Sends an Inertia action with an expired CSRF token back to its page.
pub fn redirect_expired_token(request: &Request) -> Option<Redirect> {
    request.header("X-Inertia")?;

    Some(Redirect::back().status(303).with(EXPIRED_TOKEN, true))
}

/// The token fails before Inertia's middleware runs, so the notice is only flashed on the next request.
#[middleware]
pub async fn notify_expired_token(request: Request, next: Next) -> laravel::Result<Response> {
    if request.session()?.pull::<bool>(EXPIRED_TOKEN).is_some() {
        inertia::flash("error", NOTICE)?;
    }

    Ok(next.run(request).await)
}

/// `Authenticate` sends every guest to the login page silently, which suits opening a page but not
/// an action that was lost.
#[middleware]
pub async fn notify_expired_session(request: Request, next: Next) -> laravel::Result<Response> {
    let is_action = !request.method().is_safe() && request.header("X-Inertia").is_some();

    if is_action && request.user::<User>().await?.is_none() {
        inertia::flash("error", NOTICE)?;

        return Ok(redirect!(sessions::create).status(303).into_response());
    }

    Ok(next.run(request).await)
}
