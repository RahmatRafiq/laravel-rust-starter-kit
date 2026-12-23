use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::events::access::{RoleDeleted, RolePermissionsChanged};
use crate::http::table::TableQuery;
use crate::models::{Permission, Role, RolePolicy, User};

#[derive(Serialize)]
struct RoleItem {
    id: u64,
    name: String,
    description: Option<String>,
    users_count: u64,
    permissions: Vec<Permission>,
}

#[derive(Serialize)]
struct RoleFormData {
    id: u64,
    name: String,
    description: Option<String>,
    permission_ids: Vec<u64>,
}

const GRANT_DENIED: &str = "You cannot grant permissions you do not hold yourself.";

async fn load_permissions() -> laravel::Result<Vec<Permission>> {
    Permission::query().order_by(Permission::name.asc()).get().await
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
    permission_ids: Vec<u64>,
    #[serde(default)]
    inline: bool,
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
    permission_ids: Vec<u64>,
}

pub async fn index(Authenticated(user): Authenticated<User>, Query(table): Query<TableQuery>) -> laravel::Result<Page> {
    user.authorize(RolePolicy::view_any, ()).await?;

    let mut query = Role::query();

    if let Some(term) = table.search.as_deref() {
        query = query.filter(
            Role::name.contains(term)
                | Role::description.contains(term)
                | Role::permissions.exists_where(Permission::name.contains(term)),
        );
    }

    if let Some(order) = table.order(&["name", "description"]) {
        query = query.order_by(order);
    }

    let roles = query
        .with(Role::permissions)
        .with_count(Role::users)
        .order_by(Role::id.asc())
        .paginate(table.per_page)
        .await?
        .with_query_string()
        .map(|role| RoleItem {
            users_count: role.users.count(),
            permissions: role.permissions.to_vec(),
            id: role.id,
            name: role.name,
            description: role.description,
        });

    Ok(inertia::render("roles/Index", props! { roles, table }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(RolePolicy::create, ()).await?;

    let permissions = load_permissions().await?;

    Ok(inertia::render(
        "roles/Form",
        props! { role => None::<RoleFormData>, permissions },
    ))
}

pub async fn edit(Authenticated(user): Authenticated<User>, role: Role) -> laravel::Result<Page> {
    user.authorize(RolePolicy::update, &role).await?;

    let permission_ids = role
        .permissions()
        .get()
        .await?
        .into_iter()
        .map(|permission| permission.id)
        .collect();

    let role = RoleFormData {
        id: role.id,
        name: role.name,
        description: role.description,
        permission_ids,
    };

    let permissions = load_permissions().await?;

    Ok(inertia::render(
        "roles/Form",
        props! { role => Some(role), permissions },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreRole>,
) -> laravel::Result<Redirect> {
    if !user.abilities().await?.holds(&form.permission_ids) {
        invalid!(permission_ids => GRANT_DENIED);
    }

    let permissions = permission_names(&form.permission_ids).await?;

    let role = create!(Role {
        name: &form.name,
        description: form.description.as_deref(),
    })
    .await?;

    if !form.permission_ids.is_empty() {
        role.permissions().sync(&form.permission_ids).await?;

        laravel::event::dispatch(RolePermissionsChanged {
            actor_id: user.id,
            role_id: role.id,
            role: role.name,
            previous: Vec::new(),
            permissions,
        })
        .await?;
    }

    inertia::flash("toast", "Role created.")?;

    if form.inline {
        Ok(Redirect::back())
    } else {
        Ok(redirect!(index))
    }
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut role: Role,
    Valid(form): Valid<UpdateRole>,
) -> laravel::Result<Redirect> {
    if role.is_admin() && form.name != Role::ADMIN {
        invalid!(name => "The admin role cannot be renamed.");
    }

    let current_permissions = role.permissions().get().await?;
    let current: Vec<u64> = current_permissions.iter().map(|permission| permission.id).collect();
    let mut prev_names: Vec<String> = current_permissions
        .into_iter()
        .map(|permission| permission.name)
        .collect();
    prev_names.sort();

    let granted: Vec<u64> = form
        .permission_ids
        .iter()
        .copied()
        .filter(|id| !current.contains(id))
        .collect();

    if !user.abilities().await?.holds(&granted) {
        invalid!(permission_ids => GRANT_DENIED);
    }

    let mut prev_ids = current;
    prev_ids.sort_unstable();
    prev_ids.dedup();
    let mut next_ids = form.permission_ids.clone();
    next_ids.sort_unstable();
    next_ids.dedup();
    let permissions_changed = prev_ids != next_ids;
    let next_names = if permissions_changed {
        permission_names(&next_ids).await?
    } else {
        Vec::new()
    };

    update!(role {
        name: &form.name,
        description: form.description.as_deref(),
    })
    .await?;

    role.permissions().sync(&form.permission_ids).await?;

    if permissions_changed {
        laravel::event::dispatch(RolePermissionsChanged {
            actor_id: user.id,
            role_id: role.id,
            role: role.name.clone(),
            previous: prev_names,
            permissions: next_names,
        })
        .await?;
    }

    inertia::flash("toast", "Role updated.")?;

    Ok(redirect!(index))
}

async fn permission_names(ids: &[u64]) -> laravel::Result<Vec<String>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    Ok(Permission::query()
        .filter(Permission::id.is_in(ids.iter().copied()))
        .order_by(Permission::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|permission| permission.name)
        .collect())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, role: Role) -> laravel::Result<Redirect> {
    user.authorize(RolePolicy::delete, &role).await?;

    let role_id = role.id;
    let name = role.name.clone();
    let mut permissions: Vec<String> = role
        .permissions()
        .get()
        .await?
        .into_iter()
        .map(|permission| permission.name)
        .collect();
    permissions.sort();

    role.delete().await?;

    laravel::event::dispatch(RoleDeleted {
        actor_id: user.id,
        role_id,
        role: name,
        permissions,
    })
    .await?;

    inertia::flash(
        "toast",
        serde_json::json!({ "type": "deleted", "message": "Role deleted." }),
    )?;

    Ok(Redirect::back())
}
