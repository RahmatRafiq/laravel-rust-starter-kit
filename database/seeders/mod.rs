use laravel::db::seeder;
use laravel::model::{create, row};

use crate::models::{Permission, Role, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let permissions = [
        ("roles.view", "View roles and permissions"),
        ("roles.manage", "Create, update, and delete roles"),
        ("users.manage_roles", "Assign roles to users"),
    ]
    .map(|(name, description)| {
        row!(Permission {
            name,
            description: Some(description),
        })
    });

    Permission::upsert(permissions, [Permission::name], [Permission::description]).await?;

    let roles = [
        ("admin", "Full administrative access to all resources"),
        ("editor", "Can view roles and manage editorial content"),
        ("member", "Standard authenticated user"),
    ]
    .map(|(name, description)| {
        row!(Role {
            name,
            description: Some(description),
        })
    });

    Role::upsert(roles, [Role::name], [Role::description]).await?;

    let all_permissions = Permission::query().get().await?;
    let all_permission_ids: Vec<i64> = all_permissions.iter().map(|permission| permission.id).collect();

    if let Some(admin_role) = Role::first_where(Role::name.eq("admin")).await? {
        admin_role.permissions().sync(&all_permission_ids).await?;

        let admin = User::first_or_create(
            User::email.eq("admin@example.com"),
            create!(User::factory() {
                name: "Admin User",
                email: "admin@example.com",
            }),
        )
        .await?;

        if !admin.has_role("admin").await? {
            admin.roles().attach(&admin_role).await?;
        }
    }

    if let Some(editor_role) = Role::first_where(Role::name.eq("editor")).await?
        && let Some(roles_view) = Permission::first_where(Permission::name.eq("roles.view")).await?
    {
        editor_role.permissions().sync([roles_view.id]).await?;
    }

    if let Some(member_role) = Role::first_where(Role::name.eq("member")).await? {
        let user = User::first_or_create(
            User::email.eq("test@example.com"),
            create!(User::factory() {
                name: "Test User",
                email: "test@example.com",
            }),
        )
        .await?;

        if !user.has_role("member").await? {
            user.roles().attach(&member_role).await?;
        }
    }

    Ok(())
}
