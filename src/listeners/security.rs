// These stay synchronous: the recorder reads the client IP and user agent from the request's context.

use laravel::auth::events::{LoginFailed, LoginThrottled, PasswordReset, Registered};
use laravel::event::{Event, listener};
use serde_json::json;

use crate::events::auth::{LoginSucceeded, PasswordResetRequested};
use crate::models::{SecurityEvent, SecurityEventKind, User};

#[listener]
pub async fn record_login_succeeded(event: Event<LoginSucceeded>) {
    SecurityEvent::record(SecurityEventKind::AuthLoginSucceeded)
        .user_id(Some(event.user_id))
        .subject(&event.email)
        .metadata(json!({ "remember": event.remember }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_login_failed(event: Event<LoginFailed<User>>) {
    SecurityEvent::record(SecurityEventKind::AuthLoginFailed)
        .user_id(event.user.as_ref().map(|user| user.id))
        .subject(&event.login)
        .metadata(json!({ "email": &event.login }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_login_throttled(event: Event<LoginThrottled>) {
    let retry_after_seconds = event.retry_after.as_secs_f64().ceil() as u64;

    SecurityEvent::record(SecurityEventKind::AuthRateLimited)
        .subject(&event.login)
        .metadata(json!({ "email": &event.login, "retry_after_seconds": retry_after_seconds }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_registered(event: Event<Registered<User>>) {
    SecurityEvent::record(SecurityEventKind::AuthRegistered)
        .user(&event.user)
        .subject(&event.user.email)
        .dispatch()
        .await;
}

#[listener]
pub async fn record_password_reset_requested(event: Event<PasswordResetRequested>) {
    SecurityEvent::record(SecurityEventKind::AuthPasswordResetRequested)
        .subject(&event.email)
        .metadata(json!({ "email": &event.email }))
        .dispatch()
        .await;
}

#[listener]
pub async fn record_password_reset(event: Event<PasswordReset<User>>) {
    SecurityEvent::record(SecurityEventKind::AuthPasswordReset)
        .user(&event.user)
        .subject(&event.user.email)
        .dispatch()
        .await;
}
