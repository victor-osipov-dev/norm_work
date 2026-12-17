use laravel::config;
use laravel::config::database::Database;
use laravel::config::Env;

#[config::section]
fn database(env: &Env) -> Database {
    Database::from_env(env)
}
