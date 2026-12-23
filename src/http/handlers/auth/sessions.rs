use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;
use laravel::rate_limit::Limit;

use crate::events::accounts::ImpersonationStopped;
use crate::events::auth::LoginSucceeded;
use crate::http::handlers::{dashboard, impersonations};
use crate::models::User;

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
        // Looking up who was involved is only for the audit trail, so it must not stop the logout.
        let impersonated: Option<User> = request.user().await.unwrap_or_else(|error| {
            laravel::report(error);
            None
        });
        let impersonator = User::find(impersonator_id).await.unwrap_or_else(|error| {
            laravel::report(error);
            None
        });

        laravel::event::dispatch(ImpersonationStopped {
            impersonator_id: impersonator.as_ref().map(|user| user.id),
            impersonator_email: impersonator.map(|user| user.email),
            target_id: impersonated.as_ref().map(|user| user.id),
            target_email: impersonated.map(|user| user.email),
            reason: Some("logout".to_owned()),
        })
        .await?;
    }

    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
