use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::impersonations;
use crate::models::{RolePolicy, SecurityEventPolicy, User, UserPolicy};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let abilities = match &user {
            Some(user) => Some(user.abilities().await?),
            None => None,
        };

        let impersonator_id = request
            .session()
            .ok()
            .and_then(|session| session.get::<u64>(impersonations::SESSION_KEY));
        let impersonating = match impersonator_id {
            Some(id) => User::find(id).await?.map(|admin| {
                json!({
                    "id": admin.id,
                    "name": admin.name,
                    "email": admin.email,
                })
            }),
            None => None,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => json!({
                "user": user,
                "impersonating": impersonating,
                "roles": abilities.as_ref().map(|abilities| abilities.roles()).unwrap_or_default(),
                "permissions": {
                    "roles": {
                        "view": request.can(RolePolicy::view_any, ()).await?,
                        "manage": request.can(RolePolicy::create, ()).await?,
                    },
                    "users": {
                        "view": request.can(UserPolicy::view_any, ()).await?,
                    },
                    "security": {
                        "view": request.can(SecurityEventPolicy::view_any, ()).await?,
                        "manage": request.can(SecurityEventPolicy::manage, ()).await?,
                    },
                    "list": abilities.as_ref().map(|abilities| abilities.permission_names()).unwrap_or_default(),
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
