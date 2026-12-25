use laravel::config::session::{Driver, Session};
use laravel::config::{self, Env};
use laravel::time::ToSpan;

const THIRTY_DAYS_IN_MINUTES: i64 = 43_200;

#[config::section]
fn session(env: &Env) -> Session {
    let lifetime = env.get("SESSION_LIFETIME").unwrap_or(THIRTY_DAYS_IN_MINUTES);

    Session {
        driver: env.get("SESSION_DRIVER").unwrap_or(Driver::Database),
        lifetime: lifetime.minutes().into(),
        ..Session::from_env(env)
    }
}
