use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::json;

use crate::models::{Role, SecurityEvent, SecurityEventKind, User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::manage_roles))]
pub struct UpdateUserRoles {
    #[serde(default)]
    #[validate(bail, max_items(50), each(exists(Role::id)))]
    role_ids: Vec<u64>,
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    target: User,
    form: ValidRequest<UpdateUserRoles>,
) -> laravel::Result<Redirect> {
    let requested = Role::query()
        .filter(Role::id.is_in(form.role_ids.iter().copied()))
        .get()
        .await?;

    if let Some(error) = UserPolicy::role_change_error(&user, &target, &requested).await? {
        invalid!(role_ids => error);
    }

    let mut previous_roles: Vec<String> = target.roles().get().await?.into_iter().map(|role| role.name).collect();
    previous_roles.sort();

    let mut next_roles: Vec<String> = requested.into_iter().map(|role| role.name).collect();
    next_roles.sort();

    target.roles().sync(&form.role_ids).await?;

    SecurityEvent::record(SecurityEventKind::RoleAssigned)
        .user(&user)
        .target_user(&target)
        .subject(&target.email)
        .request(form.request())
        .metadata(json!({
            "previous_roles": previous_roles,
            "roles": next_roles,
        }))
        .dispatch()
        .await?;

    inertia::flash("toast", "User roles updated.")?;

    Ok(Redirect::back())
}
