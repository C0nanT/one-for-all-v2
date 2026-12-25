use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TokenMismatch;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, notify_expired_token, redirect_expired_token};
use crate::routes;
use crate::shared::User;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
                web.append(notify_expired_token);
            });
        })
        .with_errors(|errors, _| {
            errors.render(|_: &TokenMismatch, request, _| redirect_expired_token(request));
        })
}

pub fn create() -> Application {
    configure().create()
}
