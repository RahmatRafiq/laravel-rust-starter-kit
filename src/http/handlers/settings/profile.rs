use laravel::auth::{Auth, Authenticated, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::events::accounts::{AccountDeleted, EmailChanged};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("settings/Profile", ())
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let old_email = user.email.clone();
    let email_changed = form.email != old_email;

    update!(user {
        name: &form.name,
        email: &form.email,
        email_verified_at: user.verified_at_for(&form.email),
    })
    .await?;

    if email_changed {
        laravel::event::dispatch(EmailChanged {
            actor_id: user.id,
            user_id: user.id,
            name: user.name.clone(),
            old_email,
            new_email: user.email.clone(),
        })
        .await?;

        verification.send_link(&user).await?;
    }

    inertia::flash("toast", "Profile updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(_form): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    if user.is_last_admin().await? {
        invalid!(password => "You are the last administrator. Assign another administrator before deleting your account.");
    }

    let deleted = AccountDeleted {
        user_id: user.id,
        email: user.email.clone(),
    };

    auth.logout().await?;
    user.delete().await?;
    laravel::event::dispatch(deleted).await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
