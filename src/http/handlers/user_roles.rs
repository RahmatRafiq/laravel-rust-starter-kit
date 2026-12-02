use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Role, User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::manage_roles))]
pub struct UpdateUserRoles {
    #[serde(default)]
    #[validate(bail, max_items(50), each(exists(Role::id)))]
    role_ids: Vec<i64>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    target: User,
    Valid(form): Valid<UpdateUserRoles>,
) -> laravel::Result<Redirect> {
    let requested = Role::query()
        .filter(Role::id.is_in(form.role_ids.iter().copied()))
        .get()
        .await?;

    if let Some(error) = UserPolicy::role_change_error(&user, &target, &requested).await? {
        invalid!(role_ids => error);
    }

    target.roles().sync(&form.role_ids).await?;

    inertia::flash("toast", "User roles updated.")?;

    Ok(Redirect::back())
}
