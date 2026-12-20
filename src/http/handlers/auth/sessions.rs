use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::http::handlers::dashboard;
use crate::models::{SecurityEvent, User};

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
    let key = format!("login:{}|{}", login.email, login.request().ip());

    if let Err(error) = rate_limit::check(&key, limit).await? {
        SecurityEvent::record(SecurityEvent::AUTH_RATE_LIMITED)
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
            SecurityEvent::record(SecurityEvent::AUTH_LOGIN_FAILED)
                .subject(&login.email)
                .request(login.request())
                .metadata(json!({ "email": &login.email }))
                .dispatch()
                .await?;

            return Err(error);
        }
    };

    rate_limit::clear(&key).await?;

    SecurityEvent::record(SecurityEvent::AUTH_LOGIN_SUCCESS)
        .user(&user)
        .subject(&user.email)
        .request(login.request())
        .metadata(json!({ "remember": login.remember }))
        .dispatch()
        .await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
