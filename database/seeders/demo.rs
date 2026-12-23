use laravel::model::{create, row};

use crate::models::{Category, Permission, Post, Role, User};

pub async fn seed_permissions_and_roles() -> laravel::Result<()> {
    let permissions = [
        (Permission::ROLES_VIEW, "View roles and permissions"),
        (Permission::ROLES_MANAGE, "Create, update, and delete roles"),
        (Permission::USERS_MANAGE, "Create, update, and delete users"),
        (Permission::USERS_MANAGE_ROLES, "Assign roles to users"),
        (Permission::USERS_EXPORT, "Export users to CSV"),
        (Permission::POSTS_MANAGE, "Edit, soft-delete, and restore any post"),
        (Permission::POSTS_FORCE_DELETE, "Permanently delete trashed posts"),
        (Permission::POSTS_EXPORT, "Export posts to CSV"),
        (Permission::SECURITY_VIEW, "View security audit events"),
        (Permission::SECURITY_MANAGE, "Configure security event severities"),
    ]
    .map(|(name, description)| {
        row!(Permission {
            name,
            description: Some(description),
        })
    });

    Permission::upsert(permissions, [Permission::name], [Permission::description]).await?;

    let roles = [
        (Role::ADMIN, "Full administrative access to all resources"),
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

    Ok(())
}

/// Creates the demo accounts (password: `password`) and returns `(admin, member)`.
pub async fn seed_demo_users() -> laravel::Result<(Option<User>, Option<User>)> {
    let permission_ids: Vec<u64> = Permission::query()
        .get()
        .await?
        .iter()
        .map(|permission| permission.id)
        .collect();

    let mut admin_user = None;
    if let Some(admin_role) = Role::first_where(Role::name.eq(Role::ADMIN)).await? {
        admin_role.permissions().sync(&permission_ids).await?;

        let admin = User::first_or_create(
            User::email.eq("admin@example.com"),
            create!(User::factory() {
                name: "Admin User",
                email: "admin@example.com",
            }),
        )
        .await?;
        attach_role_once(&admin, &admin_role).await?;
        admin_user = Some(admin);
    }

    if let Some(editor_role) = Role::first_where(Role::name.eq("editor")).await? {
        let editor_permission_ids: Vec<u64> = Permission::query()
            .filter(Permission::name.is_in([Permission::ROLES_VIEW, Permission::POSTS_MANAGE]))
            .get()
            .await?
            .iter()
            .map(|permission| permission.id)
            .collect();
        editor_role.permissions().sync(&editor_permission_ids).await?;
    }

    let mut member_user = None;
    if let Some(member_role) = Role::first_where(Role::name.eq("member")).await? {
        let member = User::first_or_create(
            User::email.eq("test@example.com"),
            create!(User::factory() {
                name: "Test User",
                email: "test@example.com",
            }),
        )
        .await?;
        attach_role_once(&member, &member_role).await?;
        member_user = Some(member);
    }

    Ok((admin_user, member_user))
}

async fn attach_role_once(user: &User, role: &Role) -> laravel::Result<()> {
    if !user.roles().query().filter(Role::id.eq(role.id)).exists().await? {
        user.roles().attach(role).await?;
    }

    Ok(())
}

pub async fn seed_demo_posts(admin: &User, member: &User) -> laravel::Result<()> {
    let categories = ["Rust", "Laravel", "Inertia", "Frontend"].map(|name| row!(Category { name }));
    Category::upsert(categories, [Category::name], [Category::name]).await?;

    if Post::query().count().await? > 0 {
        return Ok(());
    }

    let categories = Category::query().order_by(Category::id.asc()).get().await?;
    let sample_titles = [
        "Getting Started with Laravel for Rust",
        "Typed Validation and Form Requests",
        "Building Inertia v3 Pages with React 19",
        "Role-Based Access Control via Policies",
        "Soft Deletes, Restore, and Force Delete",
        "Designing Reusable TanStack DataTables",
        "Searchable Combobox with Inline Creation",
        "Queue Workers and Background Jobs",
        "PostgreSQL Migrations and Schema Builder",
        "Session Encryption and CSRF Protection",
        "Rate Limiting Authentication Endpoints",
        "Deploying Laravel for Rust to Production",
        "Archived: Legacy Authentication Notes",
        "Archived: Draft Release Checklist",
        "Archived: Old Migration Guide",
    ];

    for (index, title) in sample_titles.iter().enumerate() {
        let author = if index % 3 == 0 { member } else { admin };
        let category = categories.get(index % categories.len());
        let is_trashed = index >= 12;
        let published = !is_trashed && index % 4 != 3;

        create!(Post {
            user_id: author.id,
            category_id: category.map(|item| item.id),
            title: *title,
            body: format!(
                "Demo content for \"{title}\". Expand any row in the DataTable to inspect full details, category metadata, and soft-delete timestamps."
            ),
            published,
            deleted_at: is_trashed.then(laravel::now),
        })
        .await?;
    }

    Ok(())
}
