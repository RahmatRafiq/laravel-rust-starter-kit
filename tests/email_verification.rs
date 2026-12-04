use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn new_users_receive_a_verification_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Taylor Otwell"),
            ("email", "taylor@laravel.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await
        .assert_redirect_to("/dashboard");

    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn unverified_users_are_sent_to_the_notice_but_keep_their_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/VerifyEmail")
        .equals("email", user.email.as_str());

    app.get("/settings/profile").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn verified_users_skip_the_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn users_can_verify_their_email_from_the_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    let link = &emails[0].mailable().url;

    app.get(link).acting_as(&user).await.assert_redirect_to("/dashboard");

    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn tampered_links_send_users_back_to_the_notice(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    let tampered = format!("{}0", emails[0].mailable().url);

    app.get(tampered)
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_none());

    Ok(())
}

#[laravel::test]
async fn changing_your_email_sends_a_new_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", user.name.as_str()), ("email", user.email.as_str())])
        .await
        .assert_redirect();
    assert!(mail.queued::<VerificationEmail>().is_empty());

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", user.name.as_str()), ("email", "moved@example.com")])
        .await
        .assert_redirect();
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);

    Ok(())
}
