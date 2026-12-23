use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::http::handlers::{dashboard, impersonations};
use crate::models::{SecurityEvent, SecurityEventKind, User};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/Login", ())
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip_network());

    if let Err(error) = rate_limit::check(&key, limit).await? {
        SecurityEvent::record(SecurityEventKind::AuthRateLimited)
            .subject(&login.email)
            .request(login.request())
            .metadata(json!({ "email": &login.email }))
            .dispatch()
            .await?;

        return Err(error.into());
    }

    let user = match auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        Ok(user) => user,
        Err(error) => {
            rate_limit::hit(&key, limit).await?;
            SecurityEvent::record(SecurityEventKind::AuthLoginFailed)
                .subject(&login.email)
                .request(login.request())
                .metadata(json!({ "email": &login.email }))
                .dispatch()
                .await?;

            return Err(error);
        }
    };

    rate_limit::clear(&key).await?;

    SecurityEvent::record(SecurityEventKind::AuthLoginSucceeded)
        .user(&user)
        .subject(&user.email)
        .request(login.request())
        .metadata(json!({ "remember": login.remember }))
        .dispatch()
        .await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia, request: Request) -> laravel::Result<Redirect> {
    if let Some(impersonator_id) = request.session()?.pull::<u64>(impersonations::SESSION_KEY) {
        let impersonated: Option<User> = request.user().await?;
        let actor_exists = User::find(impersonator_id).await?.is_some();

        SecurityEvent::record(SecurityEventKind::ImpersonationStopped)
            .user_id(actor_exists.then_some(impersonator_id))
            .target_user_id(impersonated.as_ref().map(|user| user.id))
            .subject(
                impersonated
                    .as_ref()
                    .map(|user| user.email.as_str())
                    .unwrap_or("logout"),
            )
            .request(&request)
            .metadata(json!({ "reason": "logout" }))
            .dispatch()
            .await?;
    }

    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
