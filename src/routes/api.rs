use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::guards::ApiTokens;
use crate::http::controllers::{auth_controller as auth, docs_controller as docs, permission_controller as permissions, role_controller as roles, user_controller as users};

// Served under /api (the framework's API prefix); the versioned prefix is added here.
pub fn routes(route: &mut Router) {
    // Interactive docs (Swagger UI) - only when DOCS_ENABLED=true.
    route.get("/docs", docs::ui);
    route.get("/docs/init.js", docs::init_script);
    route.get("/docs/openapi.yaml", docs::spec);

    route.prefix("v1").group(|route| {
        // Public credential endpoints: strict per-IP throttle.
        route.prefix("auth").middleware(Throttle::per_minute(10).bucket("auth")).group(|route| {
            route.post("/register", auth::register);
            route.post("/login", auth::login);
            route.post("/refresh-token", auth::refresh);
            route.post("/logout", auth::logout);
        });

        // Everything below needs a valid, unexpired access token of an active account.
        route.middleware(Authenticate::via::<ApiTokens>()).middleware(Throttle::per_minute(120).bucket("api")).group(|route| {
            route.get("/auth/me", auth::me);
            route.post("/auth/change-password", auth::change_password);

            route.get("/users", users::index);
            route.post("/users", users::store);
            route.get("/users/{user}", users::show);
            route.put("/users/{user}", users::update);
            route.patch("/users/{user}/roles", users::assign_roles);
            route.delete("/users/{user}", users::destroy);

            route.get("/roles", roles::index);
            route.post("/roles", roles::store);
            route.get("/roles/{role}", roles::show);
            route.put("/roles/{role}", roles::update);
            route.patch("/roles/{role}/permissions", roles::assign_permissions);
            route.delete("/roles/{role}", roles::destroy);

            route.get("/permissions", permissions::index);
            route.post("/permissions", permissions::store);
            route.get("/permissions/{permission}", permissions::show);
            route.put("/permissions/{permission}", permissions::update);
            route.delete("/permissions/{permission}", permissions::destroy);
        });
    });
}
