use app::models::{Permission, Role, SecurityEvent, SecurityEventKind, User, UserPolicy};
use laravel::model::create;
use laravel::testing::prelude::*;

fn app_in_env(env: &'static str) -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("APP_ENV", env)
        .create()
}

fn production_app() -> Application {
    app_in_env("production")
}

fn staging_app() -> Application {
    app_in_env("staging")
}

fn local_app() -> Application {
    app_in_env("local")
}

#[laravel::test]
async fn admins_can_impersonate_regular_users_and_stop_impersonating(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    let started = app
        .post(format!("/users/{}/impersonate", member.id))
        .acting_as(&admin)
        .await;
    started
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&member);

    app.get("/dashboard")
        .with_cookies_from(&started)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.user.id", member.id)
        .equals("auth.impersonating.id", admin.id)
        .equals("auth.impersonating.email", admin.email.as_str());

    let started_event =
        SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::ImpersonationStarted.as_str()))
            .await?
            .expect("impersonation.started recorded");
    assert_eq!(started_event.user_id, Some(admin.id));
    assert_eq!(started_event.target_user_id, Some(member.id));
    assert_eq!(started_event.subject.as_deref(), Some(member.email.as_str()));

    let stopped = app.delete("/impersonation").with_cookies_from(&started).await;
    stopped.assert_redirect_to("/users").assert_authenticated_as(&admin);

    app.get("/users")
        .with_cookies_from(&stopped)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.user.id", admin.id)
        .equals("auth.impersonating", json!(null));

    let stopped_event =
        SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::ImpersonationStopped.as_str()))
            .await?
            .expect("impersonation.stopped recorded");
    assert_eq!(stopped_event.user_id, Some(admin.id));
    assert_eq!(stopped_event.target_user_id, Some(member.id));
    assert_eq!(stopped_event.subject.as_deref(), Some(member.email.as_str()));

    Ok(())
}

#[laravel::test]
async fn admins_can_stop_impersonating_an_unverified_user(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let unverified = User::factory().unverified().create().await?;

    let started = app
        .post(format!("/users/{}/impersonate", unverified.id))
        .acting_as(&admin)
        .await;
    started.assert_redirect_to("/dashboard");

    app.get("/dashboard")
        .with_cookies_from(&started)
        .await
        .assert_redirect_to("/verify-email");

    app.get("/verify-email")
        .with_cookies_from(&started)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("auth.impersonating.id", admin.id);

    app.delete("/impersonation")
        .with_cookies_from(&started)
        .await
        .assert_redirect_to("/users")
        .assert_authenticated_as(&admin);

    Ok(())
}

#[laravel::test]
async fn admins_cannot_impersonate_themselves_or_other_admins(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let other_admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    app.post(format!("/users/{}/impersonate", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.post(format!("/users/{}/impersonate", other_admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    let denials = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEventKind::AuthzDenied.as_str()))
        .get()
        .await?;
    assert_eq!(denials.len(), 2);

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("users.data", |users: Vec<serde_json::Value>| {
            let can_impersonate = |id: u64| {
                users
                    .iter()
                    .find(|row| row["id"].as_u64() == Some(id))
                    .and_then(|row| row["can"]["impersonate"].as_bool())
            };
            can_impersonate(admin.id) == Some(false)
                && can_impersonate(other_admin.id) == Some(false)
                && can_impersonate(member.id) == Some(true)
        });

    Ok(())
}

#[laravel::test]
async fn non_admins_cannot_impersonate_users(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let target = User::factory().create().await?;

    let manage = create!(Permission {
        name: Permission::USERS_MANAGE,
    })
    .await?;
    let manager_role = create!(Role { name: "manager" }).await?;
    manager_role.permissions().attach(&manage).await?;
    let manager = User::factory().create().await?;
    manager.roles().attach(&manager_role).await?;

    app.post(format!("/users/{}/impersonate", target.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    app.post(format!("/users/{}/impersonate", target.id))
        .acting_as(&manager)
        .await
        .assert_forbidden();

    let denials = SecurityEvent::query()
        .filter(SecurityEvent::event.eq(SecurityEventKind::AuthzDenied.as_str()))
        .get()
        .await?;
    assert_eq!(denials.len(), 2);

    Ok(())
}

#[laravel::test(app = production_app)]
async fn impersonation_is_disabled_in_production() {
    assert!(!UserPolicy::impersonation_enabled());
}

#[laravel::test(app = staging_app)]
async fn impersonation_is_disabled_in_staging() {
    assert!(!UserPolicy::impersonation_enabled());
}

#[laravel::test(app = local_app)]
async fn impersonation_is_enabled_in_local() {
    assert!(UserPolicy::impersonation_enabled());
}

#[laravel::test]
async fn logging_out_while_impersonating_records_impersonation_stopped(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    let started = app
        .post(format!("/users/{}/impersonate", member.id))
        .acting_as(&admin)
        .await;
    started.assert_redirect_to("/dashboard");

    app.post("/logout")
        .with_cookies_from(&started)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    let stopped = SecurityEvent::first_where(SecurityEvent::event.eq(SecurityEventKind::ImpersonationStopped.as_str()))
        .await?
        .expect("impersonation.stopped recorded on logout");
    assert_eq!(stopped.user_id, Some(admin.id));
    assert_eq!(stopped.target_user_id, Some(member.id));
    assert_eq!(stopped.metadata["reason"], json!("logout"));

    Ok(())
}

#[laravel::test]
async fn stopping_impersonation_when_not_impersonating_is_forbidden(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.delete("/impersonation").acting_as(&admin).await.assert_forbidden();

    Ok(())
}
