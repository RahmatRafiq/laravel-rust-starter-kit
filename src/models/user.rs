use std::collections::BTreeSet;

use laravel::auth::{Access, Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, Relation, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Permission, Post, Role};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
    #[has_many]
    pub posts: HasMany<Post>,
}

impl User {
    pub async fn has_role(&self, name: &str) -> laravel::Result<bool> {
        Role::query()
            .has_where(Role::users, User::id.eq(self.id))
            .filter(Role::name.eq(name))
            .exists()
            .await
    }

    pub async fn is_admin(&self) -> laravel::Result<bool> {
        self.has_role(Role::ADMIN).await
    }

    pub async fn has_permission(&self, name: &str) -> laravel::Result<bool> {
        Permission::query()
            .filter(Permission::name.eq(name))
            .has_where(Permission::roles, Role::users.exists_where(User::id.eq(self.id)))
            .exists()
            .await
    }

    pub async fn permission_names(&self) -> laravel::Result<Vec<String>> {
        let permissions = if self.is_admin().await? {
            Permission::query().order_by(Permission::name.asc()).get().await?
        } else {
            Permission::query()
                .has_where(Permission::roles, Role::users.exists_where(User::id.eq(self.id)))
                .order_by(Permission::name.asc())
                .get()
                .await?
        };

        Ok(permissions.into_iter().map(|permission| permission.name).collect())
    }

    /// Non-admins may only hand out permissions they already hold, so delegated
    /// role management can never be used to escalate privileges.
    pub async fn holds_permissions(&self, permission_ids: &[i64]) -> laravel::Result<bool> {
        if permission_ids.is_empty() || self.is_admin().await? {
            return Ok(true);
        }

        let wanted: BTreeSet<i64> = permission_ids.iter().copied().collect();
        let held = Permission::query()
            .filter(Permission::id.is_in(wanted.iter().copied()))
            .has_where(Permission::roles, Role::users.exists_where(User::id.eq(self.id)))
            .count()
            .await?;

        Ok(held == wanted.len() as u64)
    }

    pub async fn admin_count() -> laravel::Result<u64> {
        User::query()
            .has_where(User::roles, Role::name.eq(Role::ADMIN))
            .count()
            .await
    }

    pub async fn is_last_admin(&self) -> laravel::Result<bool> {
        Ok(self.is_admin().await? && User::admin_count().await? <= 1)
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

/// A user's account-management permissions, loaded once so listing many users
/// doesn't re-query roles for every row.
pub struct UserAccess {
    user_id: i64,
    admin: bool,
    manages: bool,
}

impl UserAccess {
    pub async fn for_user(user: &User) -> laravel::Result<Self> {
        let admin = user.is_admin().await?;

        Ok(Self {
            user_id: user.id,
            admin,
            manages: admin || user.has_permission("users.manage").await?,
        })
    }

    pub fn manages(&self) -> bool {
        self.manages
    }

    pub fn update(&self, target_is_admin: bool) -> Access {
        if !self.manages {
            Access::deny("You are not authorized to manage users.")
        } else if target_is_admin && !self.admin {
            Access::deny("Only administrators may modify administrators.")
        } else {
            Access::allow()
        }
    }

    /// Barring self-deletion also protects the last administrator: only an
    /// admin may delete an admin, so the last one could only delete themselves.
    pub fn delete(&self, target: &User, target_is_admin: bool) -> Access {
        if target.id == self.user_id {
            Access::deny("Delete your own account from your profile settings.")
        } else {
            self.update(target_is_admin)
        }
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(UserAccess::for_user(user).await?.manages())
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(UserAccess::for_user(user).await?.manages())
    }

    pub async fn update(user: &User, target: &User) -> laravel::Result<Access> {
        Ok(UserAccess::for_user(user).await?.update(target.is_admin().await?))
    }

    pub async fn delete(user: &User, target: &User) -> laravel::Result<Access> {
        Ok(UserAccess::for_user(user)
            .await?
            .delete(target, target.is_admin().await?))
    }

    pub async fn manage_roles(user: &User) -> laravel::Result<bool> {
        Ok(user.is_admin().await? || user.has_permission("users.manage_roles").await?)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn admin(self) -> Self {
        self.after_creating(|user| async move {
            let role = Role::first_or_create(
                Role::name.eq(Role::ADMIN),
                create!(Role {
                    name: Role::ADMIN,
                    description: Some("Full administrative access"),
                }),
            )
            .await?;

            user.roles().attach(&role).await?;

            Ok(())
        })
    }
}
