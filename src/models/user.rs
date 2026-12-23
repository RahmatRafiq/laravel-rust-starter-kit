use std::collections::BTreeSet;
use std::sync::Arc;

use laravel::auth::{Access, Authenticatable, MustVerifyEmail, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, Relation, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Permission, Post, Role};

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: u64,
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
    pub async fn abilities(&self) -> laravel::Result<Arc<Abilities>> {
        load_abilities(self.id).await
    }

    /// A new address is unproven, so changing it clears the verification.
    pub fn verified_at_for(&self, email: &str) -> Option<Timestamp> {
        if email == self.email {
            self.email_verified_at
        } else {
            None
        }
    }

    pub async fn is_last_admin(&self) -> laravel::Result<bool> {
        let admins = admin_ids().await?;

        Ok(admins.len() == 1 && admins.contains(&self.id))
    }
}

/// A user's roles and permissions. Memoized per request, so every policy and
/// shared prop can ask without re-querying; role changes made during a request
/// are only seen from the next one.
pub struct Abilities {
    roles: Vec<String>,
    permissions: Vec<Permission>,
}

impl Abilities {
    pub fn roles(&self) -> &[String] {
        &self.roles
    }

    pub fn is_admin(&self) -> bool {
        self.roles.iter().any(|role| role == Role::ADMIN)
    }

    pub fn can(&self, permission: &str) -> bool {
        self.is_admin() || self.permissions.iter().any(|held| held.name == permission)
    }

    pub fn permission_names(&self) -> Vec<&str> {
        self.permissions
            .iter()
            .map(|permission| permission.name.as_str())
            .collect()
    }

    /// Non-admins may only hand out permissions they already hold, so delegated
    /// role management can never be used to escalate privileges.
    pub fn holds(&self, permission_ids: &[u64]) -> bool {
        self.is_admin()
            || permission_ids
                .iter()
                .all(|id| self.permissions.iter().any(|held| held.id == *id))
    }
}

#[laravel::once]
async fn load_abilities(user_id: u64) -> laravel::Result<Arc<Abilities>> {
    let roles: Vec<String> = Role::query()
        .has_where(Role::users, User::id.eq(user_id))
        .order_by(Role::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|role| role.name)
        .collect();

    let mut permissions = Permission::query().order_by(Permission::name.asc());
    if !roles.iter().any(|role| role == Role::ADMIN) {
        permissions = permissions.has_where(Permission::roles, Role::users.exists_where(User::id.eq(user_id)));
    }

    Ok(Arc::new(Abilities {
        roles,
        permissions: permissions.get().await?,
    }))
}

#[laravel::once]
async fn admin_ids() -> laravel::Result<Arc<BTreeSet<u64>>> {
    let ids = User::query()
        .has_where(User::roles, Role::name.eq(Role::ADMIN))
        .get()
        .await?
        .into_iter()
        .map(|user| user.id)
        .collect();

    Ok(Arc::new(ids))
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        let abilities = user.abilities().await?;

        Ok(abilities.can(Permission::USERS_MANAGE) || abilities.can(Permission::USERS_MANAGE_ROLES))
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(user.abilities().await?.can(Permission::USERS_MANAGE))
    }

    pub async fn update(user: &User, target: &User) -> laravel::Result<Access> {
        let abilities = user.abilities().await?;

        Ok(if !abilities.can(Permission::USERS_MANAGE) {
            Access::deny("You are not authorized to manage users.")
        } else if admin_ids().await?.contains(&target.id) && !abilities.is_admin() {
            Access::deny("Only administrators may modify administrators.")
        } else {
            Access::allow()
        })
    }

    /// Barring self-deletion also protects the last administrator: only an
    /// admin may delete an admin, so the last one could only delete themselves.
    pub async fn delete(user: &User, target: &User) -> laravel::Result<Access> {
        if target.id == user.id {
            return Ok(Access::deny("Delete your own account from your profile settings."));
        }

        Self::update(user, target).await
    }

    pub async fn manage_roles(user: &User) -> laravel::Result<bool> {
        Ok(user.abilities().await?.can(Permission::USERS_MANAGE_ROLES))
    }

    pub async fn export(user: &User) -> laravel::Result<bool> {
        Ok(user.abilities().await?.can(Permission::USERS_EXPORT))
    }

    pub async fn impersonate(user: &User, target: &User) -> laravel::Result<Access> {
        if !Self::impersonation_enabled() {
            return Ok(Access::deny("Impersonation is only available in local development."));
        }

        let abilities = user.abilities().await?;

        Ok(if !abilities.is_admin() {
            Access::deny("Only administrators may impersonate users.")
        } else if target.id == user.id {
            Access::deny("You cannot impersonate yourself.")
        } else if admin_ids().await?.contains(&target.id) {
            Access::deny("Administrators cannot be impersonated.")
        } else {
            Access::allow()
        })
    }
}

impl UserPolicy {
    pub fn impersonation_enabled() -> bool {
        matches!(
            laravel::config().app.env,
            laravel::config::app::Environment::Local | laravel::config::app::Environment::Testing
        )
    }

    /// Role changes are refused as form errors on `role_ids` rather than a 403,
    /// so the reason shows next to the roles being edited.
    pub async fn role_change_error(
        user: &User,
        target: &User,
        requested: &[Role],
    ) -> laravel::Result<Option<&'static str>> {
        let abilities = user.abilities().await?;
        let current = target.roles().get().await?;
        let added: Vec<u64> = requested
            .iter()
            .filter(|role| !current.iter().any(|held| held.id == role.id))
            .map(|role| role.id)
            .collect();
        let adds_admin = requested.iter().any(|role| role.is_admin() && added.contains(&role.id));
        let removes_admin = current
            .iter()
            .any(|role| role.is_admin() && !requested.iter().any(|kept| kept.id == role.id));

        if (adds_admin || removes_admin) && !abilities.is_admin() {
            return Ok(Some("Only administrators may grant or revoke the admin role."));
        }

        if removes_admin && target.is_last_admin().await? {
            return Ok(Some("At least one administrator is required."));
        }

        let granted: Vec<u64> = Permission::query()
            .has_where(Permission::roles, Role::id.is_in(added))
            .get()
            .await?
            .into_iter()
            .map(|permission| permission.id)
            .collect();

        if !abilities.holds(&granted) {
            return Ok(Some(
                "You cannot assign roles with permissions you do not hold yourself.",
            ));
        }

        Ok(None)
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
