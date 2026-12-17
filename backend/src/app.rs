use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::models::User;
use crate::routes;
use crate::social::Yandex;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_services(|app| {
            app.social().extend("yandex", |_config| Yandex);
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
