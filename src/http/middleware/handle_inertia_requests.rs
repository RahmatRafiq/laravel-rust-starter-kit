use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Role, RolePolicy, User, UserPolicy};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let roles = match &user {
            Some(user) => Role::query()
                .has_where(Role::users, User::id.eq(user.id))
                .order_by(Role::name.asc())
                .get()
                .await?
                .into_iter()
                .map(|role| role.name)
                .collect(),
            None => Vec::new(),
        };
        let permissions = match &user {
            Some(user) => user.permission_names().await?,
            None => Vec::new(),
        };
        let can_view_roles = request.can(RolePolicy::view_any, ()).await?;
        let can_manage_roles = request.can(RolePolicy::create, ()).await?;
        let can_manage_users = request.can(UserPolicy::view_any, ()).await?;
        let can_manage_user_roles = request.can(UserPolicy::manage_roles, ()).await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({
                "user": user,
                "roles": roles,
                "permissions": {
                    "roles": {
                        "view": can_view_roles,
                        "manage": can_manage_roles,
                    },
                    "users": {
                        "manage": can_manage_users,
                        "manage_roles": can_manage_user_roles,
                    },
                    "list": permissions,
                },
            }),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
