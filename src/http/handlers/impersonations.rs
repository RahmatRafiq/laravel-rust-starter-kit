use laravel::auth::{Auth, Authenticated};
use laravel::inertia::{self, Inertia};
use laravel::prelude::*;

use crate::events::accounts::{ImpersonationStarted, ImpersonationStopped};
use crate::http::handlers::{dashboard, users};
use crate::models::{User, UserPolicy};

pub const SESSION_KEY: &str = "impersonator_id";

pub async fn store(
    Authenticated(admin): Authenticated<User>,
    target: User,
    auth: Auth<User>,
    inertia: Inertia,
    request: Request,
) -> laravel::Result<Redirect> {
    admin.authorize(UserPolicy::impersonate, &target).await?;

    if request.session()?.get::<u64>(SESSION_KEY).is_some() {
        laravel::abort!(403, "Already impersonating another user.");
    }

    auth.login(&target).await?;
    request.session()?.put(SESSION_KEY, admin.id);
    inertia.clear_history();

    laravel::event::dispatch(ImpersonationStarted {
        impersonator_id: admin.id,
        impersonator_email: admin.email,
        target_id: target.id,
        target_email: target.email.clone(),
    })
    .await?;

    inertia::flash("toast", format!("Now impersonating {}.", target.name))?;

    Ok(redirect!(dashboard::show))
}

pub async fn destroy(
    Authenticated(impersonated): Authenticated<User>,
    auth: Auth<User>,
    inertia: Inertia,
    request: Request,
) -> laravel::Result<Redirect> {
    let Some(impersonator_id) = request.session()?.pull::<u64>(SESSION_KEY) else {
        laravel::abort!(403, "You are not impersonating any user.");
    };

    let admin = User::find(impersonator_id).await?;
    let still_admin = match &admin {
        Some(user) => user.abilities().await?.is_admin(),
        None => false,
    };

    if !still_admin {
        laravel::event::dispatch(ImpersonationStopped {
            impersonator_id: admin.as_ref().map(|user| user.id),
            impersonator_email: admin.map(|user| user.email),
            target_id: Some(impersonated.id),
            target_email: Some(impersonated.email),
            reason: Some("impersonator_invalid".to_owned()),
        })
        .await?;

        auth.logout().await?;
        inertia.clear_history();

        return Ok(Redirect::to("/"));
    }

    let admin = admin.expect("admin user verified");

    auth.login(&admin).await?;
    inertia.clear_history();

    laravel::event::dispatch(ImpersonationStopped {
        impersonator_id: Some(admin.id),
        impersonator_email: Some(admin.email),
        target_id: Some(impersonated.id),
        target_email: Some(impersonated.email),
        reason: None,
    })
    .await?;

    inertia::flash("toast", format!("Stopped impersonating {}.", impersonated.name))?;

    Ok(redirect!(users::index))
}
