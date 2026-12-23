use laravel::auth::Authenticated;
use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::events::access::PermissionCreated;
use crate::models::{Permission, RolePolicy, User};

#[laravel::input]
#[validate(authorize(RolePolicy::create))]
pub struct StorePermission {
    #[transform(lowercase)]
    #[validate(required, max_length(100), unique(Permission::name))]
    name: String,
    description: Option<String>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StorePermission>,
) -> laravel::Result<Redirect> {
    let permission = create!(Permission {
        name: &form.name,
        description: form.description.as_deref(),
    })
    .await?;

    laravel::event::dispatch(PermissionCreated {
        actor_id: user.id,
        permission_id: permission.id,
        name: permission.name,
    })
    .await?;

    inertia::flash("toast", "Permission created.")?;

    Ok(Redirect::back())
}
