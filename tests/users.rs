use app::models::{Permission, Role, User};
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user_manager() -> laravel::Result<User> {
    let manage_users = create!(Permission { name: "users.manage" }).await?;
    let role = create!(Role { name: "user-manager" }).await?;
    role.permissions().attach(&manage_users).await?;

    let manager = User::factory().create().await?;
    manager.roles().attach(&role).await?;

    Ok(manager)
}

#[laravel::test]
async fn guests_and_regular_users_cannot_manage_users(app: Application) -> laravel::Result<()> {
    app.get("/users").await.assert_redirect_to("/login");

    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.get("/users").acting_as(&user).await.assert_forbidden();
    app.get("/users/create").acting_as(&user).await.assert_forbidden();
    app.post("/users")
        .acting_as(&user)
        .json(json!({ "name": "Eve", "email": "eve@example.com" }))
        .await
        .assert_forbidden();
    app.patch(format!("/users/{}", other.id))
        .acting_as(&user)
        .json(json!({ "name": "Hacked", "email": other.email }))
        .await
        .assert_forbidden();
    app.delete(format!("/users/{}", other.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_create_users_who_receive_a_password_setup_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("users/Index")
        .equals("users.total", 1)
        .equals("auth.permissions.users.view", true)
        .equals("can.create", true);

    app.post("/users")
        .acting_as(&admin)
        .json(json!({ "name": "New Member", "email": "New.Member@Example.com" }))
        .await
        .assert_redirect_to("/users");

    let created = User::first_where(User::email.eq("new.member@example.com"))
        .await?
        .expect("user created");
    assert!(created.email_verified_at.is_none());
    assert_eq!(mail.queued::<ResetPasswordEmail>().len(), 1);
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);

    app.post("/users")
        .acting_as(&admin)
        .json(json!({ "name": "Duplicate", "email": "new.member@example.com" }))
        .await
        .assert_invalid(&["email"]);

    app.patch(format!("/users/{}", created.id))
        .acting_as(&admin)
        .json(json!({ "name": "Renamed Member", "email": "renamed@example.com" }))
        .await
        .assert_redirect_to("/users");
    app.assert_database_has(
        "users",
        json!({ "id": created.id, "name": "Renamed Member", "email": "renamed@example.com" }),
    )
    .await;
    assert_eq!(mail.queued::<VerificationEmail>().len(), 2);

    app.delete(format!("/users/{}", created.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.assert_model_missing(&created).await;

    Ok(())
}

#[laravel::test]
async fn admins_can_vouch_for_a_new_users_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().admin().create().await?;

    app.post("/users")
        .acting_as(&admin)
        .json(json!({ "name": "Trusted", "email": "trusted@example.com", "verified": true }))
        .await
        .assert_redirect_to("/users");

    let created = User::first_where(User::email.eq("trusted@example.com"))
        .await?
        .expect("user created");
    assert!(created.email_verified_at.is_some());
    assert_eq!(mail.queued::<ResetPasswordEmail>().len(), 1);
    assert!(mail.queued::<VerificationEmail>().is_empty());

    app.patch(format!("/users/{}", created.id))
        .acting_as(&admin)
        .json(json!({ "name": "Trusted", "email": "trusted@example.com", "verified": false }))
        .await
        .assert_redirect_to("/users");
    assert!(User::find_or_fail(created.id).await?.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn user_managers_cannot_touch_admins_or_delete_themselves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let manager = user_manager().await?;
    let member = User::factory().create().await?;

    app.get(format!("/users/{}/edit", admin.id))
        .acting_as(&manager)
        .await
        .assert_forbidden();
    app.patch(format!("/users/{}", admin.id))
        .acting_as(&manager)
        .json(json!({ "name": "Taken Over", "email": admin.email }))
        .await
        .assert_forbidden();
    app.delete(format!("/users/{}", admin.id))
        .acting_as(&manager)
        .await
        .assert_forbidden();
    app.delete(format!("/users/{}", manager.id))
        .acting_as(&manager)
        .await
        .assert_forbidden();

    app.patch(format!("/users/{}", member.id))
        .acting_as(&manager)
        .json(json!({ "name": "Member Renamed", "email": member.email }))
        .await
        .assert_redirect_to("/users");

    app.get("/users")
        .acting_as(&manager)
        .await
        .assert_inertia()
        .equals("users.data.0.id", admin.id)
        .equals("users.data.0.can.update", false)
        .equals("users.data.0.can.delete", false)
        .equals("users.data.1.id", manager.id)
        .equals("users.data.1.can.delete", false)
        .equals("users.data.2.id", member.id)
        .equals("users.data.2.can.delete", true);

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_other_admins_but_never_themselves(app: Application) -> laravel::Result<()> {
    let first = User::factory().admin().create().await?;
    let second = User::factory().admin().create().await?;

    app.delete(format!("/users/{}", second.id))
        .acting_as(&first)
        .await
        .assert_redirect();

    app.delete(format!("/users/{}", first.id))
        .acting_as(&first)
        .await
        .assert_forbidden();

    app.assert_model_exists(&first).await;

    Ok(())
}

#[laravel::test]
async fn changing_a_users_email_clears_its_verification(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    app.patch(format!("/users/{}", member.id))
        .acting_as(&admin)
        .json(json!({ "name": "Renamed", "email": member.email }))
        .await
        .assert_redirect_to("/users");
    let renamed = User::find_or_fail(member.id).await?;
    assert!(renamed.email_verified_at.is_some());

    app.patch(format!("/users/{}", member.id))
        .acting_as(&admin)
        .json(json!({ "name": "Renamed", "email": "moved@example.com" }))
        .await
        .assert_redirect_to("/users");
    let moved = User::find_or_fail(member.id).await?;
    assert!(moved.email_verified_at.is_none());

    Ok(())
}
