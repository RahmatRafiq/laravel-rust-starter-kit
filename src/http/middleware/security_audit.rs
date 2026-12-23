use laravel::auth::Auth;
use laravel::errors;
use laravel::http::middleware::TokenMismatch;
use laravel::http::{Next, StatusCode, middleware};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::{cache, context};
use serde_json::json;

use crate::config::security::Security;
use crate::http::handlers::impersonations;
use crate::models::{SecurityEvent, SecurityEventKind, User};
use crate::support::attack_signatures;

const MAX_USER_AGENT_LEN: usize = 512;
const MAX_SUBJECT_LEN: usize = 255;

// Global middleware calls this too, because requests matching no route never reach the `web` group.
fn capture_client_context(request: &Request) {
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
}

#[middleware]
pub async fn detect_attacks(request: Request, next: Next) -> Response {
    capture_client_context(&request);
    record_signature_match(&request).await;

    let network = request.ip_network();
    let response = next.run(request).await;

    if response.status() == StatusCode::NOT_FOUND
        && let Err(error) = record_scan(&network).await
    {
        laravel::report(error);
    }

    response
}

async fn record_signature_match(request: &Request) {
    let detection = attack_signatures::inspect(
        request.path(),
        request.uri().query(),
        request.header("user-agent"),
        request.header("referer"),
    );
    let Some(detection) = detection else {
        return;
    };

    let subject: String = request.path().chars().take(MAX_SUBJECT_LEN).collect();
    let matches: Vec<&str> = detection.matches.iter().map(|kind| kind.as_str()).collect();

    SecurityEvent::record(detection.kind)
        .subject(subject)
        .metadata(json!({
            "rule": detection.kind.as_str(),
            "matches": matches,
            "location": detection.location.as_str(),
            "excerpt": detection.excerpt,
        }))
        .dispatch()
        .await;
}

async fn record_scan(network: &str) -> laravel::Result<()> {
    let (threshold, window_minutes) = {
        let config = laravel::config();
        let security = config.section::<Security>();
        (security.scan_threshold, security.scan_window_minutes.max(1))
    };
    if threshold == 0 {
        return Ok(());
    }

    let window = window_minutes.minutes();
    let limit = Limit::per(u32::try_from(threshold).unwrap_or(u32::MAX), window);
    if rate_limit::attempt(&format!("security:404:{network}"), limit)
        .await?
        .is_ok()
    {
        return Ok(());
    }

    if cache::add(&format!("security:scan_reported:{network}"), true, window).await? {
        SecurityEvent::record(SecurityEventKind::AttackScan)
            .subject(network)
            .metadata(json!({
                "not_found_count": threshold.saturating_add(1),
                "window_minutes": window_minutes,
            }))
            .dispatch()
            .await;
    }

    Ok(())
}

#[middleware]
pub async fn capture_security_context(request: Request, next: Next) -> Response {
    capture_client_context(&request);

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
