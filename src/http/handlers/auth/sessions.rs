use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use serde_json::json;

use crate::events::auth::LoginSucceeded;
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

pub async fn store(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    let user = auth
        .attempt(&form.email, &form.password)
        .remember(form.remember)
        .throttle(Limit::per_minute(5))
        .await?;

    laravel::event::dispatch(LoginSucceeded {
        user_id: user.id,
        email: user.email,
        remember: form.remember,
    })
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
            .metadata(json!({ "reason": "logout" }))
            .dispatch()
            .await;
    }

    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
