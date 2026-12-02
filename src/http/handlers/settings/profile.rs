use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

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
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    let email_verified_at = if form.email != user.email {
        None::<Timestamp>
    } else {
        user.email_verified_at
    };

    update!(user {
        name: &form.name,
        email: &form.email,
        email_verified_at,
    })
    .await?;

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

    auth.logout().await?;
    user.delete().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
