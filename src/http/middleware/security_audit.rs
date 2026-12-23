use laravel::auth::Auth;
use laravel::context;
use laravel::errors;
use laravel::http::middleware::TokenMismatch;
use laravel::http::{Next, StatusCode, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::impersonations;
use crate::models::{SecurityEvent, SecurityEventKind, User};

const MAX_USER_AGENT_LEN: usize = 512;

#[middleware]
pub async fn capture_security_context(request: Request, next: Next) -> Response {
    context::add_hidden(SecurityEvent::IP_CONTEXT_KEY, request.ip().to_string());
    context::add_hidden(SecurityEvent::IP_NETWORK_CONTEXT_KEY, request.ip_network());

    if let Some(user_agent) = request.header("user-agent") {
        let user_agent: String = user_agent.chars().take(MAX_USER_AGENT_LEN).collect();
        context::add_hidden(SecurityEvent::USER_AGENT_CONTEXT_KEY, user_agent);
    }

    if let Some(request_id) = request.id() {
        context::add_hidden(SecurityEvent::REQUEST_ID_CONTEXT_KEY, request_id.to_owned());
    }

    context::add_hidden(SecurityEvent::METHOD_CONTEXT_KEY, request.method().to_string());

    if let Some(route) = request.current_route() {
        context::add_hidden(SecurityEvent::ROUTE_CONTEXT_KEY, route.uri().to_owned());
    }

    // Read before the handler runs, so starting impersonation isn't attributed to itself and stopping it is.
    if let Ok(session) = request.session()
        && let Some(impersonator_id) = session.get::<u64>(impersonations::SESSION_KEY)
    {
        context::add_hidden(SecurityEvent::IMPERSONATOR_CONTEXT_KEY, impersonator_id);
    }

    next.run(request).await
}

#[middleware]
pub async fn record_denied_requests(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let method = request.method().to_string();
    let path = request.path().to_owned();
    let route_uri = request.current_route().map(|route| route.uri().to_owned());
    let route_handler = request.current_route().map(|route| route.handler().to_owned());

    let response = next.run(request).await;

    let kind = match response.status() {
        StatusCode::FORBIDDEN if !response.error().is_some_and(|error| error.is::<TokenMismatch>()) => {
            SecurityEventKind::AuthzDenied
        }
        StatusCode::TOO_MANY_REQUESTS => SecurityEventKind::RequestThrottled,
        _ => return Ok(response),
    };

    let user_id = auth.user().await.ok().flatten().map(|user| user.id);
    let subject = format!("{method} {}", route_uri.as_deref().unwrap_or(&path));
    let reason = response.error().map(errors::public_message);

    SecurityEvent::record(kind)
        .user_id(user_id)
        .subject(subject)
        .metadata(json!({
            "method": method,
            "path": path,
            "handler": route_handler,
            "reason": reason,
        }))
        .dispatch()
        .await;

    Ok(response)
}
