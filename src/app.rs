use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::http::middleware::security_headers;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing.api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            // Every response - including errors - carries the hardening headers.
            middleware.append(security_headers);
        })
}

pub fn create() -> Application {
    configure().create()
}
