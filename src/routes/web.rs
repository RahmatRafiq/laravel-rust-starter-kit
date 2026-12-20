use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::auth::{
    email_verification_links, password_reset_links, password_resets, registrations, sessions,
};
use crate::http::handlers::{
    categories, dashboard, impersonations, permissions, post_exports, post_imports, posts, purged_posts,
    restored_posts, roles, security_events, security_severities, settings, user_exports, user_imports, user_roles,
    users, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);

        route.get("/login", sessions::create);
        route.post("/login", sessions::store);

        route.get("/forgot-password", password_reset_links::create);
        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(Throttle::per_minute(6).bucket("password-reset"));

        route.get("/reset-password/{token}", password_resets::create);
        route
            .post("/reset-password", password_resets::store)
            .middleware(Throttle::per_minute(6).bucket("password-reset"));
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/verify-email", email_verification_links::create);
        route
            .post("/verify-email", email_verification_links::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", email_verification_links::show)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.get("/settings", async || Redirect::to("/settings/profile"));
        route.get("/settings/profile", settings::profile::edit);
        route.patch("/settings/profile", settings::profile::update);
        route.delete("/settings/profile", settings::profile::destroy);

        route.get("/settings/password", settings::password::edit);
        route.put("/settings/password", settings::password::update);

        route.get("/settings/appearance", settings::appearance::edit);

        route.delete("/impersonation", impersonations::destroy);
        route.post("/logout", sessions::destroy);
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);

            route.get("/posts", posts::index);
            route.get("/posts/export", post_exports::index);
            route.post("/posts/import", post_imports::store);
            route.get("/posts/create", posts::create);
            route.post("/posts", posts::store);
            route.get("/posts/{post}/edit", posts::edit);
            route.patch("/posts/{post}", posts::update);
            route.delete("/posts/{post}", posts::destroy);
            route.post("/posts/{post}/restore", restored_posts::store);
            route.delete("/posts/{post}/force", purged_posts::destroy);

            route.get("/categories", categories::index);
            route.get("/categories/create", categories::create);
            route.post("/categories", categories::store);
            route.get("/categories/{category}/edit", categories::edit);
            route.patch("/categories/{category}", categories::update);
            route.delete("/categories/{category}", categories::destroy);

            route.get("/roles", roles::index);
            route.get("/roles/create", roles::create);
            route.post("/roles", roles::store);
            route.get("/roles/{role}/edit", roles::edit);
            route.patch("/roles/{role}", roles::update);
            route.delete("/roles/{role}", roles::destroy);
            route.post("/permissions", permissions::store);

            route.get("/users", users::index);
            route.get("/users/export", user_exports::index);
            route.post("/users/import", user_imports::store);
            route.get("/users/create", users::create);
            route.post("/users", users::store);
            route.get("/users/{user}/edit", users::edit);
            route.patch("/users/{user}", users::update);
            route.delete("/users/{user}", users::destroy);
            route.put("/users/{user}/roles", user_roles::update);
            route.post("/users/{user}/impersonate", impersonations::store);

            route.get("/security", security_events::index);
            route.put("/security/severities", security_severities::update);
            route.delete("/security/severities", security_severities::destroy);
        });

    route.fallback(async || laravel::abort(404));
}
