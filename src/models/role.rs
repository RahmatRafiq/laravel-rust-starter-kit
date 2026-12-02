use laravel::auth::{Access, policy};
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Permission, User};

#[model]
pub struct Role {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub permissions: BelongsToMany<Permission>,
    #[belongs_to_many]
    pub users: BelongsToMany<User>,
}

impl Role {
    pub const ADMIN: &str = "admin";

    pub fn is_admin(&self) -> bool {
        self.name == Self::ADMIN
    }
}

pub struct RolePolicy;

#[policy]
impl RolePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.is_admin().await?
            || user.has_permission("roles.view").await?
            || user.has_permission("roles.manage").await?)
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        Self::can_manage(user).await
    }

    pub async fn update(user: &User, role: &Role) -> laravel::Result<Access> {
        if !Self::can_manage(user).await? {
            return Ok(Access::deny("You are not authorized to update roles."));
        }

        if role.is_admin() && !user.is_admin().await? {
            return Ok(Access::deny("Only administrators may modify the admin role."));
        }

        Ok(Access::allow())
    }

    pub async fn delete(user: &User, role: &Role) -> laravel::Result<Access> {
        if !Self::can_manage(user).await? {
            return Ok(Access::deny("You are not authorized to delete roles."));
        }

        if role.is_admin() {
            return Ok(Access::deny("The admin role cannot be deleted."));
        }

        Ok(Access::allow())
    }
}

impl RolePolicy {
    async fn can_manage(user: &User) -> laravel::Result<bool> {
        Ok(user.is_admin().await? || user.has_permission("roles.manage").await?)
    }
}

#[factory(Role)]
pub struct RoleFactory;

impl RoleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Role> {
        create!(Role {
            name: fake.unique().word().to_lowercase(),
            description: Some(fake.sentence()),
        })
    }
}
