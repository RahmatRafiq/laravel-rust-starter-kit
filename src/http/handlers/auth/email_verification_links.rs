use laravel::auth::{Authenticated, EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::url::InvalidSignature;

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn create(Authenticated(user): Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(dashboard::show, ()).into_response();
    }

    inertia::render("auth/VerifyEmail", props! { "email" => &user.email }).into_response()
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show, ()));
    }

    verification.send_link(&user).await?;

    inertia::flash("toast", format!("A new verification link was sent to {}.", user.email))?;

    Ok(Redirect::back())
}

#[laravel::auth::page(verify_email)]
pub async fn show(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() {
            inertia::flash(
                "toast",
                serde_json::json!({
                    "type": "error",
                    "message": "That verification link has expired or is invalid. Please request a new one.",
                }),
            )?;

            return Ok(redirect!(create));
        }

        return Err(error);
    }

    inertia::flash("toast", "Your email is verified.")?;

    Ok(Redirect::intended(dashboard::show, ()))
}
