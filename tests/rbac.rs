use app::models::{Permission, Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn role_names(user: &User) -> laravel::Result<Vec<String>> {
    Ok(user.roles().get().await?.into_iter().map(|role| role.name).collect())
}

#[laravel::test]
async fn guests_are_redirected_from_rbac_pages_to_login(app: Application) {
    app.get("/roles").await.assert_redirect_to("/login");
    app.get("/roles/create").await.assert_redirect_to("/login");
    app.get("/users").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn regular_users_cannot_access_roles_or_user_role_management(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let role = Role::factory().create().await?;

    app.get("/roles").acting_as(&user).await.assert_forbidden();
    app.get("/roles/create").acting_as(&user).await.assert_forbidden();
    app.get(format!("/roles/{}/edit", role.id))
        .acting_as(&user)
        .await
        .assert_forbidden();
    app.get("/users").acting_as(&user).await.assert_forbidden();

    app.post("/roles")
        .acting_as(&user)
        .json(json!({ "name": "moderator", "permission_ids": [] }))
        .await
        .assert_forbidden();

    app.patch(format!("/roles/{}", role.id))
        .acting_as(&user)
        .json(json!({ "name": "updated", "permission_ids": [] }))
        .await
        .assert_forbidden();

    app.delete(format!("/roles/{}", role.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    app.post("/permissions")
        .acting_as(&user)
        .json(json!({ "name": "posts.publish" }))
        .await
        .assert_forbidden();

    app.put(format!("/users/{}/roles", user.id))
        .acting_as(&user)
        .json(json!({ "role_ids": [role.id] }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn users_with_roles_view_permission_can_view_roles_but_not_manage_them(app: Application) -> laravel::Result<()> {
    let view_permission = create!(Permission { name: "roles.view" }).await?;
    let editor_role = create!(Role { name: "editor" }).await?;
    editor_role.permissions().attach(&view_permission).await?;

    let editor = User::factory().create().await?;
    editor.roles().attach(&editor_role).await?;

    app.get("/roles")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("roles/Index")
        .equals("auth.permissions.roles.view", true)
        .equals("auth.permissions.roles.manage", false);

    app.get("/roles/create").acting_as(&editor).await.assert_forbidden();
    app.get(format!("/roles/{}/edit", editor_role.id))
        .acting_as(&editor)
        .await
        .assert_forbidden();

    app.post("/roles")
        .acting_as(&editor)
        .json(json!({ "name": "blocked", "permission_ids": [] }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_create_permissions_and_manage_roles(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let initial_perm = create!(Permission { name: "posts.edit" }).await?;

    app.post("/permissions")
        .acting_as(&admin)
        .json(json!({ "name": "Posts.Publish" }))
        .await
        .assert_redirect();

    app.assert_database_has("permissions", json!({ "name": "posts.publish" }))
        .await;

    let publish_perm = Permission::first_where(Permission::name.eq("posts.publish"))
        .await?
        .expect("created permission exists");

    app.get("/roles/create")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("roles/Form")
        .equals("role", serde_json::Value::Null)
        .has_count("permissions", 2);

    let created_role = app
        .post("/roles")
        .acting_as(&admin)
        .json(json!({
            "name": "Moderator",
            "description": "Can edit and publish posts",
            "permission_ids": [initial_perm.id, publish_perm.id],
        }))
        .await;
    created_role.assert_redirect_to("/roles");

    app.get("/roles")
        .acting_as(&admin)
        .with_cookies_from(&created_role)
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "Role created.");

    let moderator = Role::first_where(Role::name.eq("moderator"))
        .await?
        .expect("moderator role exists");
    assert_eq!(moderator.permissions().count().await?, 2);

    app.get("/roles/999999/edit").acting_as(&admin).await.assert_not_found();

    app.get(format!("/roles/{}/edit", moderator.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("roles/Form")
        .equals("role.id", moderator.id)
        .equals("role.name", "moderator")
        .has_count("role.permission_ids", 2);

    app.patch(format!("/roles/{}", moderator.id))
        .acting_as(&admin)
        .json(json!({
            "name": "reviewer",
            "description": "Can publish posts",
            "permission_ids": [publish_perm.id],
        }))
        .await
        .assert_redirect_to("/roles");

    let reviewer = Role::find_or_fail(moderator.id).await?;
    assert_eq!(reviewer.name, "reviewer");
    assert_eq!(reviewer.permissions().count().await?, 1);

    let deleted_role = app.delete(format!("/roles/{}", reviewer.id)).acting_as(&admin).await;
    deleted_role.assert_redirect();

    app.get("/roles")
        .acting_as(&admin)
        .with_cookies_from(&deleted_role)
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast.type", "deleted")
        .flash("toast.message", "Role deleted.");

    app.assert_model_missing(&reviewer).await;

    Ok(())
}

#[laravel::test]
async fn the_admin_role_cannot_be_renamed_or_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let admin_role = Role::first_where(Role::name.eq("admin"))
        .await?
        .expect("admin role exists");

    app.patch(format!("/roles/{}", admin_role.id))
        .acting_as(&admin)
        .json(json!({ "name": "superadmin", "permission_ids": [] }))
        .await
        .assert_invalid(&["name"]);

    app.delete(format!("/roles/{}", admin_role.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.assert_model_exists(&admin_role).await;

    Ok(())
}

#[laravel::test]
async fn admins_can_assign_and_sync_user_roles(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let target = User::factory().create().await?;

    let view_perm = create!(Permission { name: "roles.view" }).await?;
    let editor_role = create!(Role { name: "editor" }).await?;
    editor_role.permissions().attach(&view_perm).await?;

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Index")
        .equals("can.manage_roles", true)
        .has_count("users.data", 2)
        .equals("users.total", 2);

    app.get(format!("/users?search={}", target.email))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 1)
        .equals("users.data.0.id", target.id);

    app.post("/roles")
        .acting_as(&admin)
        .header("referer", "/users")
        .json(json!({ "name": "support", "inline": true }))
        .await
        .assert_redirect_to("/users");

    app.put(format!("/users/{}/roles", target.id))
        .acting_as(&admin)
        .json(json!({ "role_ids": [editor_role.id] }))
        .await
        .assert_redirect();

    assert_eq!(role_names(&target).await?, ["editor"]);

    app.get("/roles").acting_as(&target).await.assert_ok();

    app.put(format!("/users/{}/roles", target.id))
        .acting_as(&admin)
        .json(json!({ "role_ids": [] }))
        .await
        .assert_redirect();

    assert!(role_names(&target).await?.is_empty());
    app.get("/roles").acting_as(&target).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn delegated_role_managers_cannot_escalate_their_own_privileges(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;
    let admin_role = Role::first_where(Role::name.eq("admin"))
        .await?
        .expect("admin role exists");

    let manage_roles = create!(Permission { name: "roles.manage" }).await?;
    let manage_users = create!(Permission {
        name: "users.manage_roles"
    })
    .await?;
    let force_delete = create!(Permission {
        name: "posts.force_delete"
    })
    .await?;

    let manager_role = create!(Role { name: "manager" }).await?;
    manager_role
        .permissions()
        .sync(&[manage_roles.id, manage_users.id])
        .await?;
    let purger_role = create!(Role { name: "purger" }).await?;
    purger_role.permissions().attach(&force_delete).await?;

    let manager = User::factory().create().await?;
    manager.roles().attach(&manager_role).await?;

    app.put(format!("/users/{}/roles", manager.id))
        .acting_as(&manager)
        .json(json!({ "role_ids": [manager_role.id, admin_role.id] }))
        .await
        .assert_invalid(&["role_ids"]);

    app.put(format!("/users/{}/roles", manager.id))
        .acting_as(&manager)
        .json(json!({ "role_ids": [manager_role.id, purger_role.id] }))
        .await
        .assert_invalid(&["role_ids"]);

    app.patch(format!("/roles/{}", manager_role.id))
        .acting_as(&manager)
        .json(json!({
            "name": "manager",
            "permission_ids": [manage_roles.id, manage_users.id, force_delete.id],
        }))
        .await
        .assert_invalid(&["permission_ids"]);

    app.post("/roles")
        .acting_as(&manager)
        .json(json!({ "name": "sneaky", "permission_ids": [force_delete.id] }))
        .await
        .assert_invalid(&["permission_ids"]);

    app.get(format!("/roles/{}/edit", admin_role.id))
        .acting_as(&manager)
        .await
        .assert_forbidden();
    app.patch(format!("/roles/{}", admin_role.id))
        .acting_as(&manager)
        .json(json!({ "name": "admin", "permission_ids": [] }))
        .await
        .assert_forbidden();

    assert_eq!(role_names(&manager).await?, ["manager"]);

    app.post("/roles")
        .acting_as(&manager)
        .json(json!({ "name": "deputy", "permission_ids": [manage_roles.id] }))
        .await
        .assert_redirect_to("/roles");

    let deputy_role = Role::first_where(Role::name.eq("deputy"))
        .await?
        .expect("deputy role exists");
    let colleague = User::factory().create().await?;

    app.put(format!("/users/{}/roles", colleague.id))
        .acting_as(&manager)
        .json(json!({ "role_ids": [deputy_role.id] }))
        .await
        .assert_redirect();

    assert_eq!(role_names(&colleague).await?, ["deputy"]);

    Ok(())
}

#[laravel::test]
async fn the_last_admin_cannot_lose_the_admin_role_or_delete_their_account(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put(format!("/users/{}/roles", admin.id))
        .acting_as(&admin)
        .json(json!({ "role_ids": [] }))
        .await
        .assert_invalid(&["role_ids"]);

    app.delete("/settings/profile")
        .acting_as(&admin)
        .form([("password", "password")])
        .await
        .assert_invalid(&["password"]);

    assert_eq!(role_names(&admin).await?, [Role::ADMIN]);

    let other_admin = User::factory().admin().create().await?;

    app.put(format!("/users/{}/roles", admin.id))
        .acting_as(&other_admin)
        .json(json!({ "role_ids": [] }))
        .await
        .assert_redirect();

    assert!(role_names(&admin).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn roles_index_paginates_and_searches_on_the_server(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    for index in 1..=12 {
        create!(Role {
            name: format!("role-{index:02}")
        })
        .await?;
    }
    let publishing = create!(Permission { name: "posts.publish" }).await?;
    let publisher = create!(Role { name: "publisher" }).await?;
    publisher.permissions().attach(&publishing).await?;

    app.get("/roles")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("roles.data", 10)
        .equals("roles.total", 14);

    app.get("/roles?page=2")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("roles.data", 4);

    app.get("/roles?search=publish")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("roles.data", 1)
        .equals("roles.data.0.name", "publisher")
        .equals("roles.data.0.permissions.0.name", "posts.publish");

    app.get("/roles?sort=name&direction=desc")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("roles.data.0.name", "role-12");

    Ok(())
}

#[laravel::test]
async fn role_assigners_see_users_but_cannot_manage_accounts(app: Application) -> laravel::Result<()> {
    let assign = create!(Permission {
        name: "users.manage_roles"
    })
    .await?;
    let assigner_role = create!(Role { name: "assigner" }).await?;
    assigner_role.permissions().attach(&assign).await?;
    let assigner = User::factory().create().await?;
    assigner.roles().attach(&assigner_role).await?;

    app.get("/users")
        .acting_as(&assigner)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Index")
        .equals("auth.permissions.users.view", true)
        .equals("can.create", false)
        .equals("can.manage_roles", true)
        .equals("users.data.0.can.update", false);

    app.get("/users/create").acting_as(&assigner).await.assert_forbidden();

    Ok(())
}
