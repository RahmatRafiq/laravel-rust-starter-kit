use laravel::auth::Passwords;
use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::events::auth::PasswordResetRequested;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

pub async fn create() -> Page {
    inertia::render("auth/ForgotPassword", ())
}

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    if let Err(error) = laravel::event::dispatch(PasswordResetRequested { email: form.email }).await {
        laravel::report(error);
    }

    inertia::flash(
        "toast",
        serde_json::json!({
            "type": "info",
            "message": "If that email has an account, we've sent it a reset link.",
        }),
    )?;

    Ok(Redirect::back())
}
