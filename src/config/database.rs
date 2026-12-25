use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://postgres@127.0.0.1/laravel"),
        )
        .apply_env(env);

    // Only set while the v1 data is being imported...
    if let Some(url) = env.get::<String>("V1_DATABASE_URL") {
        database.add_connection("v1", ConnectionConfig::new(url).max_connections(1));
    }

    database
}
