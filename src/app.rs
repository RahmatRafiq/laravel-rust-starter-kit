use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{
    HandleInertiaRequests, capture_security_context, detect_attacks, example_middleware, record_denied_requests,
};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.append(detect_attacks);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(capture_security_context)
                    .append(record_denied_requests)
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
