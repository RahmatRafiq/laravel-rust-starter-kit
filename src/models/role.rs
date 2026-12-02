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
        let abilities = user.abilities().await?;

        Ok(abilities.can(Permission::ROLES_VIEW) || abilities.can(Permission::ROLES_MANAGE))
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(user.abilities().await?.can(Permission::ROLES_MANAGE))
    }

    pub async fn update(user: &User, role: &Role) -> laravel::Result<Access> {
        let abilities = user.abilities().await?;

        Ok(if !abilities.can(Permission::ROLES_MANAGE) {
            Access::deny("You are not authorized to update roles.")
        } else if role.is_admin() && !abilities.is_admin() {
            Access::deny("Only administrators may modify the admin role.")
        } else {
            Access::allow()
        })
    }

    pub async fn delete(user: &User, role: &Role) -> laravel::Result<Access> {
        Ok(if !user.abilities().await?.can(Permission::ROLES_MANAGE) {
            Access::deny("You are not authorized to delete roles.")
        } else if role.is_admin() {
            Access::deny("The admin role cannot be deleted.")
        } else {
            Access::allow()
        })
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
