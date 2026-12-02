use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Role, User, UserPolicy};

#[derive(Serialize)]
struct RoleOption {
    id: i64,
    name: String,
    description: Option<String>,
}

#[derive(Serialize)]
struct UserWithRoles {
    id: i64,
    name: String,
    email: String,
    roles: Vec<RoleOption>,
}

#[laravel::input]
#[validate(authorize(UserPolicy::manage_roles))]
pub struct UpdateUserRoles {
    #[serde(default)]
    #[validate(bail, max_items(50), each(exists(Role::id)))]
    role_ids: Vec<i64>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::manage_roles, ()).await?;

    let users = User::query().with(User::roles).order_by(User::id.asc()).get().await?;

    let users: Vec<UserWithRoles> = users
        .into_iter()
        .map(|item| UserWithRoles {
            id: item.id,
            name: item.name,
            email: item.email,
            roles: item
                .roles
                .iter()
                .map(|role| RoleOption {
                    id: role.id,
                    name: role.name.clone(),
                    description: role.description.clone(),
                })
                .collect(),
        })
        .collect();

    let roles: Vec<RoleOption> = Role::query()
        .order_by(Role::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|role| RoleOption {
            id: role.id,
            name: role.name,
            description: role.description,
        })
        .collect();

    Ok(inertia::render("users/Roles", props! { users, roles }))
}

pub async fn update(target: User, Valid(form): Valid<UpdateUserRoles>) -> laravel::Result<Redirect> {
    target.roles().sync(&form.role_ids).await?;

    inertia::flash("toast", "User roles updated.")?;

    Ok(Redirect::back())
}
