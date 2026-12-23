use laravel::auth::Auth;
use laravel::errors;
use laravel::http::middleware::TokenMismatch;
use laravel::http::{Next, StatusCode, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{SecurityEvent, SecurityEventKind, User};

#[middleware]
pub async fn record_authorization_denials(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let method = request.method().to_string();
    let path = request.path().to_owned();
    let route_uri = request.current_route().map(|route| route.uri().to_owned());
    let route_handler = request.current_route().map(|route| route.handler().to_owned());
    let ip = request.ip().to_string();
    let user_agent = request.header("user-agent").map(str::to_owned);

    let response = next.run(request).await;

    if response.status() == StatusCode::FORBIDDEN {
        let is_csrf = response.error().is_some_and(|error| error.is::<TokenMismatch>());

        if !is_csrf {
            let user_id = auth.user().await.ok().flatten().map(|user| user.id);
            let subject = format!("{method} {}", route_uri.as_deref().unwrap_or(&path));
            let reason = response.error().map(errors::public_message);

            if let Err(error) = SecurityEvent::record(SecurityEventKind::AuthzDenied)
                .user_id(user_id)
                .subject(subject)
                .ip(ip)
                .user_agent(user_agent)
                .metadata(json!({
                    "method": method,
                    "path": path,
                    "handler": route_handler,
                    "reason": reason,
                }))
                .dispatch()
                .await
            {
                laravel::report(error);
            }
        }
    }

    Ok(response)
}
