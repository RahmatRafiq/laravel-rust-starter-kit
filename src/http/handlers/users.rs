use std::collections::HashMap;

use laravel::auth::{Authenticated, EmailVerification, Passwords};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::events::accounts::{EmailChanged, UserCreated, UserDeleted, UserUpdated};
use crate::http::table::TableQuery;
use crate::models::{Role, User, UserPolicy};

#[derive(Serialize)]
struct RoleOption {
    id: u64,
    name: String,
}

impl From<&Role> for RoleOption {
    fn from(role: &Role) -> Self {
        Self {
            id: role.id,
            name: role.name.clone(),
        }
    }
}

#[derive(Serialize, Default)]
struct UserAbilities {
    update: bool,
    delete: bool,
    impersonate: bool,
}

#[derive(Serialize)]
struct UserRow {
    id: u64,
    name: String,
    email: String,
    email_verified_at: Option<Timestamp>,
    created_at: Timestamp,
    roles: Vec<RoleOption>,
    can: UserAbilities,
}

#[derive(Serialize)]
struct UserFormData {
    id: u64,
    name: String,
    email: String,
}

#[laravel::input]
#[validate(authorize(UserPolicy::create))]
pub struct StoreUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[serde(default)]
    verified: bool,
}

#[laravel::input]
#[validate(authorize(UserPolicy::update, route("user")))]
pub struct UpdateUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = route("user")))]
    email: String,
}

pub async fn index(Authenticated(user): Authenticated<User>, Query(table): Query<TableQuery>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::view_any, ()).await?;

    let mut query = User::query();

    if let Some(term) = table.search.as_deref() {
        query = query.filter(
            User::name.contains(term)
                | User::email.contains(term)
                | User::roles.exists_where(Role::name.contains(term)),
        );
    }

    if let Some(order) = table.order(&["name", "email", "created_at"]) {
        query = query.order_by(order);
    }

    let users = query
        .with(User::roles)
        .order_by(User::id.asc())
        .paginate(table.per_page)
        .await?
        .with_query_string();

    let mut abilities = HashMap::new();
    for target in users.items() {
        abilities.insert(
            target.id,
            UserAbilities {
                update: user.can(UserPolicy::update, target).await?,
                delete: user.can(UserPolicy::delete, target).await?,
                impersonate: user.can(UserPolicy::impersonate, target).await?,
            },
        );
    }

    let users = users.map(|target| UserRow {
        can: abilities.remove(&target.id).unwrap_or_default(),
        roles: target.roles.iter().map(RoleOption::from).collect(),
        id: target.id,
        name: target.name,
        email: target.email,
        email_verified_at: target.email_verified_at,
        created_at: target.created_at,
    });

    let can = serde_json::json!({
        "create": user.can(UserPolicy::create, ()).await?,
        "manage_roles": user.can(UserPolicy::manage_roles, ()).await?,
        "export": user.can(UserPolicy::export, ()).await?,
    });
    let roles: Vec<RoleOption> = Role::query()
        .order_by(Role::name.asc())
        .get()
        .await?
        .iter()
        .map(RoleOption::from)
        .collect();

    Ok(inertia::render("users/Index", props! { users, roles, table, can }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::create, ()).await?;

    Ok(inertia::render("users/Form", props! { user => None::<UserFormData> }))
}

/// New users get an unguessable password and a link to choose their own, so
/// the administrator never knows it.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    passwords: Passwords<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<StoreUser>,
) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: str::password(32),
        email_verified_at: form.verified.then(laravel::now),
    })
    .await?;

    laravel::event::dispatch(UserCreated {
        actor_id: actor.id,
        user_id: user.id,
        name: user.name.clone(),
        email: user.email.clone(),
        verified: form.verified,
    })
    .await?;

    passwords.send_reset_link(&form.email).await?;
    verification.send_link(&user).await?;

    inertia::flash(
        "toast",
        format!("User created. A password setup link was sent to {}.", form.email),
    )?;

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, target: User) -> laravel::Result<Page> {
    user.authorize(UserPolicy::update, &target).await?;

    let target = UserFormData {
        id: target.id,
        name: target.name,
        email: target.email,
    };

    Ok(inertia::render("users/Form", props! { user => Some(target) }))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut target: User,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    let old_email = target.email.clone();
    let email_changed = form.email != old_email;
    let email_verified_at = target.verified_at_for(&form.email);
    let changed: Vec<String> = [
        ("name", form.name != target.name),
        ("email", email_changed),
        ("email_verified_at", email_verified_at != target.email_verified_at),
    ]
    .into_iter()
    .filter(|(_, differs)| *differs)
    .map(|(field, _)| field.to_owned())
    .collect();

    update!(target {
        name: &form.name,
        email: &form.email,
        email_verified_at: email_verified_at,
    })
    .await?;

    if !changed.is_empty() {
        laravel::event::dispatch(UserUpdated {
            actor_id: actor.id,
            user_id: target.id,
            email: target.email.clone(),
            changed,
        })
        .await?;
    }

    if email_changed {
        laravel::event::dispatch(EmailChanged {
            actor_id: actor.id,
            user_id: target.id,
            name: target.name.clone(),
            old_email,
            new_email: target.email.clone(),
        })
        .await?;

        verification.send_link(&target).await?;
    }

    inertia::flash("toast", "User updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::delete, &target).await?;

    let deleted_user_id = target.id;
    let deleted_name = target.name.clone();
    let deleted_email = target.email.clone();

    target.delete().await?;

    laravel::event::dispatch(UserDeleted {
        actor_id: user.id,
        user_id: deleted_user_id,
        name: deleted_name,
        email: deleted_email,
    })
    .await?;

    inertia::flash(
        "toast",
        serde_json::json!({ "type": "deleted", "message": "User deleted." }),
    )?;

    Ok(Redirect::back())
}
