use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Role;

#[model]
pub struct Permission {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
}

impl Permission {
    pub const ROLES_VIEW: &str = "roles.view";
    pub const ROLES_MANAGE: &str = "roles.manage";
    pub const USERS_MANAGE: &str = "users.manage";
    pub const USERS_MANAGE_ROLES: &str = "users.manage_roles";
    pub const POSTS_MANAGE: &str = "posts.manage";
    pub const POSTS_FORCE_DELETE: &str = "posts.force_delete";
    pub const SECURITY_VIEW: &str = "security.view";
    pub const SECURITY_MANAGE: &str = "security.manage";
    pub const USERS_EXPORT: &str = "users.export";
    pub const POSTS_EXPORT: &str = "posts.export";
}

#[factory(Permission)]
pub struct PermissionFactory;

impl PermissionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Permission> {
        create!(Permission {
            name: format!("permission.{}", fake.unique().word().to_lowercase()),
            description: Some(fake.sentence()),
        })
    }
}
