use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_access_settings_pages(app: Application) {
    app.get("/settings/profile").await.assert_redirect_to("/login");

    app.get("/settings/password").await.assert_redirect_to("/login");

    app.get("/settings/appearance").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_view_appearance_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Appearance");

    Ok(())
}

#[laravel::test]
async fn users_can_view_and_update_their_profile(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Profile")
        .equals("auth.user.email", user.email.as_str());

    let updated_response = app
        .patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Updated Name"), ("email", user.email.as_str())])
        .await;
    updated_response.assert_redirect();

    app.get("/settings/profile")
        .acting_as(&user)
        .with_cookies_from(&updated_response)
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "Profile updated.");

    let updated = User::find_or_fail(user.id).await?;
    assert_eq!(updated.name, "Updated Name");
    assert_eq!(updated.email, user.email);
    assert!(updated.email_verified_at.is_some());

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Updated Name"), ("email", "NewEmail@example.com")])
        .await
        .assert_redirect();

    let changed = User::find_or_fail(user.id).await?;
    assert_eq!(changed.email, "newemail@example.com");
    assert!(changed.email_verified_at.is_none());

    Ok(())
}

#[laravel::test]
async fn users_cannot_update_profile_to_another_users_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Updated Name"), ("email", other.email.as_str())])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "old-password" }).await?;

    app.get("/settings/password")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Password");

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    let password_response = app
        .put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "old-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await;
    password_response.assert_redirect();

    app.get("/settings/password")
        .acting_as(&user)
        .with_cookies_from(&password_response)
        .await
        .assert_ok()
        .assert_inertia()
        .flash("toast", "Password updated.");

    app.post("/logout").acting_as(&user).await.assert_redirect();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_account_with_valid_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret-password" }).await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    app.assert_model_exists(&user).await;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "secret-password")])
        .await
        .assert_redirect_to("/")
        .assert_guest();

    app.assert_model_missing(&user).await;

    Ok(())
}
