use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Permission, Role, User, UserPolicy};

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

pub async fn update(
    Authenticated(user): Authenticated<User>,
    target: User,
    Valid(form): Valid<UpdateUserRoles>,
) -> laravel::Result<Redirect> {
    let current = target.roles().get().await?;
    let requested = Role::query()
        .filter(Role::id.is_in(form.role_ids.iter().copied()))
        .get()
        .await?;

    let added: Vec<&Role> = requested
        .iter()
        .filter(|role| !current.iter().any(|held| held.id == role.id))
        .collect();
    let removes_admin = current
        .iter()
        .any(|role| role.is_admin() && !requested.iter().any(|kept| kept.id == role.id));
    let adds_admin = added.iter().any(|role| role.is_admin());

    if (adds_admin || removes_admin) && !user.is_admin().await? {
        invalid!(role_ids => "Only administrators may grant or revoke the admin role.");
    }

    if removes_admin && target.is_last_admin().await? {
        invalid!(role_ids => "At least one administrator is required.");
    }

    let added_ids: Vec<i64> = added.iter().map(|role| role.id).collect();
    let granted: Vec<i64> = Permission::query()
        .has_where(Permission::roles, Role::id.is_in(added_ids))
        .get()
        .await?
        .into_iter()
        .map(|permission| permission.id)
        .collect();

    if !user.holds_permissions(&granted).await? {
        invalid!(role_ids => "You cannot assign roles with permissions you do not hold yourself.");
    }

    target.roles().sync(&form.role_ids).await?;

    inertia::flash("toast", "User roles updated.")?;

    Ok(Redirect::back())
}
