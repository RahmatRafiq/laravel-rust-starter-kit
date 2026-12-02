use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Role, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let (roles, permissions) = match &user {
            Some(user) => (
                Role::query()
                    .has_where(Role::users, User::id.eq(user.id))
                    .order_by(Role::name.asc())
                    .get()
                    .await?
                    .into_iter()
                    .map(|role| role.name)
                    .collect::<Vec<_>>(),
                user.permission_names().await?,
            ),
            None => (Vec::new(), Vec::new()),
        };

        // Navigation flags are derived from the permissions loaded above instead
        // of running each policy, which would re-query roles on every request.
        // They mirror RolePolicy and UserPolicy; the policies still guard every route.
        let admin = roles.iter().any(|role| role == Role::ADMIN);
        let has = |name: &str| admin || permissions.iter().any(|permission| permission == name);

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({
                "user": user,
                "roles": roles,
                "permissions": {
                    "roles": {
                        "view": has("roles.view") || has("roles.manage"),
                        "manage": has("roles.manage"),
                    },
                    "users": {
                        "manage": has("users.manage"),
                        "manage_roles": has("users.manage_roles"),
                    },
                    "list": permissions,
                },
            }),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
