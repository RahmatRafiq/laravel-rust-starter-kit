use laravel::auth::{Authenticated, Passwords};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::table::TableQuery;
use crate::models::{Role, User, UserAccess, UserPolicy};

#[derive(Serialize)]
struct UserAbilities {
    update: bool,
    delete: bool,
}

#[derive(Serialize)]
struct UserRow {
    id: i64,
    name: String,
    email: String,
    email_verified_at: Option<Timestamp>,
    created_at: Timestamp,
    roles: Vec<String>,
    can: UserAbilities,
}

#[derive(Serialize)]
struct UserFormData {
    id: i64,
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

    let access = UserAccess::for_user(&user).await?;
    let users = query
        .with(User::roles)
        .order_by(User::id.asc())
        .paginate(table.per_page)
        .await?
        .with_query_string()
        .map(|item| {
            let is_admin = item.roles.iter().any(Role::is_admin);

            UserRow {
                can: UserAbilities {
                    update: access.update(is_admin).allowed(),
                    delete: access.delete(&item, is_admin).allowed(),
                },
                roles: item.roles.iter().map(|role| role.name.clone()).collect(),
                id: item.id,
                name: item.name,
                email: item.email,
                email_verified_at: item.email_verified_at,
                created_at: item.created_at,
            }
        });

    Ok(inertia::render("users/Index", props! { users, table }))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::create, ()).await?;

    Ok(inertia::render("users/Form", props! { user => None::<UserFormData> }))
}

/// New users get an unguessable password and a link to choose their own, so
/// the administrator never knows it.
pub async fn store(passwords: Passwords<User>, Valid(form): Valid<StoreUser>) -> laravel::Result<Redirect> {
    create!(User {
        name: &form.name,
        email: &form.email,
        password: str::password(32),
    })
    .await?;

    passwords.send_reset_link(&form.email).await?;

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

pub async fn update(mut target: User, Valid(form): Valid<UpdateUser>) -> laravel::Result<Redirect> {
    update!(target {
        name: &form.name,
        email: &form.email,
    })
    .await?;

    inertia::flash("toast", "User updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::delete, &target).await?;

    target.delete().await?;

    inertia::flash(
        "toast",
        serde_json::json!({ "type": "deleted", "message": "User deleted." }),
    )?;

    Ok(Redirect::back())
}
