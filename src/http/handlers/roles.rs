use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Permission, Role, RolePolicy, User};

#[derive(Serialize)]
struct RoleItem {
    id: i64,
    name: String,
    description: Option<String>,
    users_count: u64,
    permissions: Vec<Permission>,
}

#[laravel::input]
#[validate(authorize(RolePolicy::create))]
pub struct StoreRole {
    #[transform(lowercase)]
    #[validate(required, max_length(100), unique(Role::name))]
    name: String,
    description: Option<String>,
    #[serde(default)]
    #[validate(bail, max_items(100), each(exists(Permission::id)))]
    permission_ids: Vec<i64>,
}

#[laravel::input]
#[validate(authorize(RolePolicy::update, route("role")))]
pub struct UpdateRole {
    #[transform(lowercase)]
    #[validate(required, max_length(100), unique(Role::name, ignore = route("role")))]
    name: String,
    description: Option<String>,
    #[serde(default)]
    #[validate(bail, max_items(100), each(exists(Permission::id)))]
    permission_ids: Vec<i64>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(RolePolicy::view_any, ()).await?;

    let roles = Role::query()
        .with(Role::permissions)
        .with_count(Role::users)
        .order_by(Role::id.asc())
        .get()
        .await?;

    let roles: Vec<RoleItem> = roles
        .into_iter()
        .map(|role| {
            let users_count = role.users.count();
            let permissions = role.permissions.to_vec();

            RoleItem {
                id: role.id,
                name: role.name,
                description: role.description,
                users_count,
                permissions,
            }
        })
        .collect();

    let permissions = Permission::query().order_by(Permission::name.asc()).get().await?;

    Ok(inertia::render("roles/Index", props! { roles, permissions }))
}

pub async fn store(Valid(form): Valid<StoreRole>) -> laravel::Result<Redirect> {
    let role = create!(Role {
        name: &form.name,
        description: form.description.as_deref(),
    })
    .await?;

    if !form.permission_ids.is_empty() {
        role.permissions().sync(&form.permission_ids).await?;
    }

    inertia::flash("toast", "Role created.")?;

    Ok(Redirect::back())
}

pub async fn update(mut role: Role, Valid(form): Valid<UpdateRole>) -> laravel::Result<Redirect> {
    if role.name == "admin" && form.name != "admin" {
        invalid!(name => "The admin role cannot be renamed.");
    }

    update!(role {
        name: &form.name,
        description: form.description.as_deref(),
    })
    .await?;

    role.permissions().sync(&form.permission_ids).await?;

    inertia::flash("toast", "Role updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, role: Role) -> laravel::Result<Redirect> {
    user.authorize(RolePolicy::delete, &role).await?;

    role.delete().await?;

    inertia::flash("toast", "Role deleted.")?;

    Ok(Redirect::back())
}
